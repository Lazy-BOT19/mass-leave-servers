//! Guild list fetching (Discord API + local SQLite cache), filtering, sorting,
//! and rate-limit parsing.

use std::collections::{
   HashMap,
   HashSet,
};

use crate::sunbird::plugin::{
   discord,
   host::current_user,
   json::Value,
   stores::{
      Cell,
      Rows,
      sql,
   },
};

const MAX_PAGES: usize = 5;
const PAGE_LIMIT: usize = 200;

#[derive(Clone, Debug)]
pub struct GuildInfo {
   pub id:           u64,
   pub name:         String,
   pub owner:        bool,
   pub joined_at_ms: Option<u64>,
   pub member_count: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SortMode {
   #[default]
   NameAsc,
   NameDesc,
   JoinedOldest,
   JoinedNewest,
}

impl SortMode {
   pub const fn as_key(self) -> &'static str {
      match self {
         Self::NameAsc => "name_asc",
         Self::NameDesc => "name_desc",
         Self::JoinedOldest => "joined_oldest",
         Self::JoinedNewest => "joined_newest",
      }
   }

   pub fn from_key(key: &str) -> Self {
      match key {
         "name_desc" => Self::NameDesc,
         "joined_oldest" => Self::JoinedOldest,
         "joined_newest" => Self::JoinedNewest,
         _ => Self::NameAsc,
      }
   }
}

#[derive(Clone)]
struct CachedGuild {
   name:         Option<String>,
   owner_id:     Option<u64>,
   joined_at_ms: Option<u64>,
   member_count: Option<u64>,
}

fn plain_id(raw: &str) -> Option<u64> {
   let tail = raw.rsplit(':').next().unwrap_or(raw);
   let trimmed = tail.trim().trim_matches('"').trim_start_matches('0');
   if trimmed.is_empty() {
      return None;
   }
   trimmed.parse::<u64>().ok()
}

fn cell_text(cell: &Cell) -> Option<String> {
   match cell {
      Cell::Text(s) => Some(s.clone()),
      Cell::Blob(b) => String::from_utf8(b.clone()).ok(),
      Cell::Integer(n) => Some(n.to_string()),
      Cell::Real(n) => Some(n.to_string()),
      Cell::Null => None,
   }
}

fn cell_u64(cell: &Cell) -> Option<u64> {
   match cell {
      Cell::Integer(n) => u64::try_from(*n).ok(),
      Cell::Real(n) => (*n >= 0.0 && n.is_finite()).then_some(*n as u64),
      Cell::Text(s) => plain_id(s),
      Cell::Blob(b) => String::from_utf8(b.clone()).ok().and_then(|s| plain_id(&s)),
      Cell::Null => None,
   }
}

fn id_of(value: &Value) -> Option<u64> {
   value.unsigned().or_else(|| value.text().and_then(|s| plain_id(&s)))
}

/// Reads the signed-in account's Discord locale from the local cache.
pub async fn detect_discord_locale() -> Option<String> {
   let rows = sql(sunbird_sdk::USER_SETTINGS.to_owned(), Vec::new())
      .await
      .ok()?;
   let cell = rows.rows.first()?.first()?;
   let Cell::Blob(bytes) = cell else {
      return None;
   };
   sunbird_sdk::UserSettings::new(bytes)
      .locale()
      .map(str::to_owned)
}

async fn current_user_id() -> Option<u64> {
   if let Some(id) = current_user() {
      return Some(id);
   }
   let rows = sql(
      "SELECT CAST(v AS TEXT) FROM meta WHERE k = 'me' LIMIT 1".to_owned(),
      Vec::new(),
   )
   .await
   .ok()?;
   let text = rows.rows.first()?.first().and_then(cell_text)?;
   Value::parse(&text)
      .and_then(|v| v.get("id"))
      .and_then(|id| id_of(&id))
      .or_else(|| plain_id(&text))
}

async fn read_cached_guilds() -> HashMap<u64, CachedGuild> {
   let query = "SELECT k, \
                json_extract(CAST(v AS TEXT), '$.properties.name'), \
                json_extract(CAST(v AS TEXT), '$.properties.owner_id'), \
                json_extract(CAST(v AS TEXT), '$.joined_at_ms'), \
                json_extract(CAST(v AS TEXT), '$.member_count') \
                FROM guilds";
   let Ok(Rows { rows, .. }) = sql(query.to_owned(), Vec::new()).await else {
      return HashMap::new();
   };
   let mut map = HashMap::with_capacity(rows.len());
   for row in rows {
      let Some(id) = row.first().and_then(cell_text).and_then(|s| plain_id(&s)) else {
         continue;
      };
      let name = row.get(1).and_then(cell_text).filter(|s| !s.is_empty());
      let owner_id = row.get(2).and_then(cell_u64);
      let joined_at_ms = row.get(3).and_then(cell_u64).filter(|ms| *ms > 0);
      let member_count = row.get(4).and_then(cell_u64);
      map.insert(id, CachedGuild {
         name,
         owner_id,
         joined_at_ms,
         member_count,
      });
   }
   map
}

async fn fetch_api_guilds(cache: &HashMap<u64, CachedGuild>) -> Result<Vec<GuildInfo>, String> {
   let mut result = Vec::new();
   let mut seen = HashSet::new();
   let mut after: Option<u64> = None;

   for _ in 0..MAX_PAGES {
      let path = match after {
         Some(last) => format!("/users/@me/guilds?limit={PAGE_LIMIT}&after={last}"),
         None => format!("/users/@me/guilds?limit={PAGE_LIMIT}"),
      };
      let res = discord::get(path)
         .await
         .map_err(|err| err.name().to_owned())?;
      if res.status != 200 {
         return Err(format!("HTTP {}", res.status));
      }
      let body = Value::parse(&res.body).ok_or_else(|| "Invalid JSON response".to_owned())?;
      let items = body.items();
      let count = items.len();
      let mut last_id = None;

      for item in items {
         let Some(id) = item.get("id").and_then(|v| id_of(&v)) else {
            continue;
         };
         last_id = Some(id);
         if !seen.insert(id) {
            continue;
         }
         let cached = cache.get(&id);
         let name = item
            .get("name")
            .and_then(|v| v.text())
            .filter(|s| !s.is_empty())
            .or_else(|| cached.and_then(|c| c.name.clone()))
            .unwrap_or_else(|| format!("Server {id}"));
         let owner = item
            .get("owner")
            .and_then(|v| v.boolean())
            .unwrap_or(false);
         result.push(GuildInfo {
            id,
            name,
            owner,
            joined_at_ms: cached.and_then(|c| c.joined_at_ms),
            member_count: cached.and_then(|c| c.member_count),
         });
      }

      if count < PAGE_LIMIT {
         break;
      }
      after = last_id;
      if after.is_none() {
         break;
      }
   }

   Ok(result)
}

/// Fetches the live guild list from Discord's API enriched with local cache
/// metadata, falling back to the local cache if the API is unavailable.
pub async fn load_guilds() -> Result<Vec<GuildInfo>, String> {
   let cache = read_cached_guilds().await;
   match fetch_api_guilds(&cache).await {
      Ok(guilds) => Ok(guilds),
      Err(api_err) => {
         if cache.is_empty() {
            return Err(api_err);
         }
         let me = current_user_id().await;
         let mut guilds: Vec<GuildInfo> = cache
            .into_iter()
            .map(|(id, cached)| {
               GuildInfo {
                  id,
                  name: cached.name.unwrap_or_else(|| format!("Server {id}")),
                  owner: me.is_some() && cached.owner_id == me,
                  joined_at_ms: cached.joined_at_ms,
                  member_count: cached.member_count,
               }
            })
            .collect();
         guilds.sort_by(|a, b| a.id.cmp(&b.id));
         Ok(guilds)
      },
   }
}

/// Returns indices into `guilds` filtered by `query` (name or ID) and sorted
/// according to `sort`.
pub fn filter_and_sort(guilds: &[GuildInfo], query: &str, sort: SortMode) -> Vec<usize> {
   let q = query.trim().to_lowercase();
   let mut indices: Vec<usize> = guilds
      .iter()
      .enumerate()
      .filter(|(_, g)| {
         if q.is_empty() {
            return true;
         }
         g.name.to_lowercase().contains(&q) || g.id.to_string().contains(&q)
      })
      .map(|(idx, _)| idx)
      .collect();

   indices.sort_by(|&a, &b| {
      let ga = &guilds[a];
      let gb = &guilds[b];
      let ord = match sort {
         SortMode::NameAsc => ga.name.to_lowercase().cmp(&gb.name.to_lowercase()),
         SortMode::NameDesc => gb.name.to_lowercase().cmp(&ga.name.to_lowercase()),
         SortMode::JoinedOldest => {
            match (ga.joined_at_ms, gb.joined_at_ms) {
               (Some(x), Some(y)) => x.cmp(&y),
               (Some(_), None) => std::cmp::Ordering::Less,
               (None, Some(_)) => std::cmp::Ordering::Greater,
               (None, None) => std::cmp::Ordering::Equal,
            }
         },
         SortMode::JoinedNewest => {
            match (ga.joined_at_ms, gb.joined_at_ms) {
               (Some(x), Some(y)) => y.cmp(&x),
               (Some(_), None) => std::cmp::Ordering::Less,
               (None, Some(_)) => std::cmp::Ordering::Greater,
               (None, None) => std::cmp::Ordering::Equal,
            }
         },
      };
      ord.then_with(|| ga.name.to_lowercase().cmp(&gb.name.to_lowercase()))
         .then_with(|| ga.id.cmp(&gb.id))
   });

   indices
}

/// Parses Discord's JSON `retry_after` field (in seconds) into milliseconds
/// with a small safety margin, clamped to `[500, 60_000]`.
pub fn parse_retry_after_ms(body: &str) -> u32 {
   let secs = Value::parse(body)
      .and_then(|v| v.get("retry_after"))
      .and_then(|v| v.number());
   match secs {
      Some(s) if s.is_finite() && s >= 0.0 => {
         let ms = (s * 1000.0) as u64 + 250;
         ms.clamp(500, 60_000) as u32
      },
      _ => 2_000,
   }
}
