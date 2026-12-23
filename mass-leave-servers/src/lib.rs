//! Mass Leave Servers — a bilingual (English / French) Sunbird plugin for
//! Discord Phoenix that lists your servers with search, sort, owner protection,
//! multi-select checkboxes, confirmation dialog, rate-limit handling, and live
//! progress tracking.

mod guilds;
mod i18n;

use std::{
   cell::{
      Cell,
      RefCell,
   },
   collections::HashSet,
};

use exports::sunbird::plugin::{
   commands_handler::Outcome,
   ui_handler::Event,
};
use guilds::{
   GuildInfo,
   SortMode,
   detect_discord_locale,
   filter_and_sort,
   load_guilds,
   parse_retry_after_ms,
};
use i18n::Lang;
use sunbird::plugin::{
   commands::{
      self,
      Command,
   },
   discord_write::{
      Write,
      WriteMethod,
      send,
   },
   host::sleep,
   log::{
      Level,
      write as log_write,
   },
   settings::{
      self,
      Choice as SettingChoice,
      Kind,
      Select as SettingSelect,
      Spec,
      SwitchSpec,
      Value as SettingValue,
   },
   types::{
      Icon,
      Place,
   },
   ui::{
      Action,
      Align,
      Badge,
      Button,
      ButtonStyle,
      Checkbox,
      Choice,
      Component,
      Dialog,
      DialogSize,
      Input,
      InputStyle,
      MenuAction,
      MenuTarget,
      Mounted,
      Node,
      Progress,
      Scroll,
      Select,
      SelectEntry,
      Space,
      Stack,
      Text,
      TextStyle,
      Toggle,
      UiError,
      add_menu_action,
      choose,
      mount,
      notify,
      open_dialog,
      toast,
   },
};
use sunbird_sdk::Slot;

// Setting keys
const KEY_LANGUAGE: &str = "language";
const KEY_OPEN_MANAGER: &str = "openManager";
const KEY_SHOW_BUTTON: &str = "showServerListButton";
const KEY_TEXT_ONLY: &str = "textOnlyButton";
const KEY_CONFIRM: &str = "confirmBeforeLeave";
const KEY_DELAY_MS: &str = "delayMs";

// UI / handler tags
const TAG_NONE: u32 = 0;
const TAG_SERVER_LIST_BTN: u32 = 1;
const TAG_MENU_GUILD: u32 = 2;
const TAG_COMMAND: u32 = 3;
const TAG_DIALOG_ROOT: u32 = 10;
const TAG_SEARCH_INPUT: u32 = 11;
const TAG_SORT_SELECT: u32 = 12;
const TAG_SELECT_ALL: u32 = 13;
const TAG_CLEAR_ALL: u32 = 14;
const TAG_REFRESH: u32 = 15;
const TAG_LEAVE_BTN: u32 = 16;
const TAG_CLOSE_BTN: u32 = 17;
const TAG_CANCEL_LEAVE_BTN: u32 = 18;
const TAG_SERVER_BASE: u32 = 1000;

const MAX_RETRIES_429: u32 = 3;
const DEFAULT_DELAY_MS: f64 = 1200.0;
const OWNER_BADGE_COLOR: u32 = 0xF0_B232;
const DOOR_EXIT_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#f23f43" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4"/><polyline points="16 17 21 12 16 7"/><line x1="21" y1="12" x2="9" y2="12"/></svg>"##;

struct ListButton {
   node:     Node,
   _mounted: Mounted,
}

struct DialogUi {
   _mounted:       Mounted,
   _root:          Node,
   _search_input:  Node,
   _sort_select:   Node,
   summary_text:   Node,
   scroll:         Node,
   row_nodes:      Vec<Node>,
   progress_bar:   Option<Node>,
   progress_text:  Node,
   stop_btn:       Node,
   select_all_btn: Node,
   clear_btn:      Node,
   refresh_btn:    Node,
   leave_btn:      Node,
   _close_btn:     Node,
   guilds:         Vec<GuildInfo>,
   selected:       HashSet<u64>,
   query:          String,
   sort:           SortMode,
   lang:           Lang,
}

thread_local! {
   static DISCORD_LOCALE: RefCell<Option<String>> = const { RefCell::new(None) };
   static LIST_BUTTON: RefCell<Option<ListButton>> = const { RefCell::new(None) };
   static MENU_ACTION: RefCell<Option<Action>> = const { RefCell::new(None) };
   static COMMAND: RefCell<Option<Command>> = const { RefCell::new(None) };
   static DIALOG: RefCell<Option<DialogUi>> = const { RefCell::new(None) };
   static LEAVING: Cell<bool> = const { Cell::new(false) };
   static CANCEL_REQUESTED: Cell<bool> = const { Cell::new(false) };
}

// --- Settings helpers ---

fn current_lang() -> Lang {
   let setting = match settings::get(KEY_LANGUAGE) {
      SettingValue::Text(s) => s,
      _ => "auto".to_owned(),
   };
   DISCORD_LOCALE.with_borrow(|locale| Lang::resolve(&setting, locale.as_deref()))
}

fn show_server_list_button() -> bool {
   !matches!(settings::get(KEY_SHOW_BUTTON), SettingValue::Switch(false))
}

fn text_only_button() -> bool {
   matches!(settings::get(KEY_TEXT_ONLY), SettingValue::Switch(true))
}

fn confirm_before_leave() -> bool {
   !matches!(settings::get(KEY_CONFIRM), SettingValue::Switch(false))
}

fn delay_ms() -> u32 {
   let raw = match settings::get(KEY_DELAY_MS) {
      SettingValue::Number(n) if n.is_finite() => n,
      _ => DEFAULT_DELAY_MS,
   };
   raw.clamp(300.0, 10_000.0) as u32
}

fn define_settings(lang: Lang) {
   let specs = vec![
      Spec {
         key:         KEY_LANGUAGE.to_owned(),
         title:       lang.setting_language_title().to_owned(),
         description: Some(lang.setting_language_desc().to_owned()),
         kind:        Kind::Select(SettingSelect {
            options: vec![
               SettingChoice {
                  value: "auto".to_owned(),
                  label: lang.setting_lang_auto().to_owned(),
               },
               SettingChoice {
                  value: "en".to_owned(),
                  label: "English".to_owned(),
               },
               SettingChoice {
                  value: "fr".to_owned(),
                  label: "Français".to_owned(),
               },
            ],
            default: "auto".to_owned(),
         }),
      },
      Spec {
         key:         KEY_OPEN_MANAGER.to_owned(),
         title:       lang.setting_open_title().to_owned(),
         description: Some(lang.setting_open_desc().to_owned()),
         kind:        Kind::Button(None),
      },
      Spec {
         key:         KEY_SHOW_BUTTON.to_owned(),
         title:       lang.setting_show_button_title().to_owned(),
         description: Some(lang.setting_show_button_desc().to_owned()),
         kind:        Kind::Switch(SwitchSpec {
            default: true,
            holds:   None,
         }),
      },
      Spec {
         key:         KEY_TEXT_ONLY.to_owned(),
         title:       lang.setting_text_only_title().to_owned(),
         description: Some(lang.setting_text_only_desc().to_owned()),
         kind:        Kind::Switch(SwitchSpec {
            default: false,
            holds:   None,
         }),
      },
      Spec {
         key:         KEY_CONFIRM.to_owned(),
         title:       lang.setting_confirm_title().to_owned(),
         description: Some(lang.setting_confirm_desc().to_owned()),
         kind:        Kind::Switch(SwitchSpec {
            default: true,
            holds:   None,
         }),
      },
      Spec {
         key:         KEY_DELAY_MS.to_owned(),
         title:       lang.setting_delay_title().to_owned(),
         description: Some(lang.setting_delay_desc().to_owned()),
         kind:        Kind::Number(DEFAULT_DELAY_MS),
      },
   ];
   settings::define(&specs);
}

// --- UI helpers ---

fn stack(gap: Space, align: Align, wrap: bool) -> Stack {
   Stack { gap, align, wrap }
}

fn button_component(
   label: &str,
   style: ButtonStyle,
   disabled: bool,
) -> Component {
   Component::Button(Button {
      label: label.to_owned(),
      icon: None,
      style,
      active: false,
      disabled,
   })
}

fn text_component(value: &str, style: TextStyle) -> Component {
   Component::Text(Text {
      value: value.to_owned(),
      style,
      color: None,
   })
}

fn server_list_component(lang: Lang, text_only: bool) -> Component {
   button_component(
      lang.server_list_button(),
      if text_only { ButtonStyle::Ghost } else { ButtonStyle::Secondary },
      false,
   )
}

fn sync_server_list_button(lang: Lang) {
   if !show_server_list_button() {
      LIST_BUTTON.take();
      return;
   }
   let component = server_list_component(lang, text_only_button());
   let updated = LIST_BUTTON.with_borrow(|btn| {
      if let Some(btn) = btn {
         if let Err(err) = btn.node.update(&component) {
            log_write(
               Level::Warn,
               &format!("mass-leave-servers: button update: {}", err.name()),
            );
         }
         true
      } else {
         false
      }
   });
   if updated {
      return;
   }
   match Node::create(TAG_SERVER_LIST_BTN, &component) {
      Ok(node) => {
         match mount(Slot::ServerList.name(), &node) {
            Ok(mounted) => {
               LIST_BUTTON.set(Some(ListButton {
                  node,
                  _mounted: mounted,
               }));
            },
            Err(err) => {
               log_write(
                  Level::Info,
                  &format!("mass-leave-servers: no server list button: {}", err.name()),
               );
            },
         }
      },
      Err(err) => {
         log_write(
            Level::Warn,
            &format!("mass-leave-servers: create button: {}", err.name()),
         );
      },
   }
}

fn register_guild_menu(lang: Lang) {
   MENU_ACTION.take();
   let action = MenuAction {
      row:         Choice {
         label:  lang.guild_menu_label().to_owned(),
         icon:   Some(Icon::Svg(DOOR_EXIT_SVG.to_owned())),
         danger: true,
      },
      priority:    0,
      conditional: false,
      children:    Vec::new(),
   };
   match add_menu_action(TAG_MENU_GUILD, MenuTarget::Guild, &action) {
      Ok(handle) => MENU_ACTION.set(Some(handle)),
      Err(err) => {
         log_write(
            Level::Info,
            &format!("mass-leave-servers: no guild menu item: {}", err.name()),
         );
      },
   }
}

fn register_command(lang: Lang) {
   COMMAND.take();
   match commands::register(
      TAG_COMMAND,
      "massleave",
      lang.command_description(),
      Some(&Icon::Svg(DOOR_EXIT_SVG.to_owned())),
   ) {
      Ok(cmd) => COMMAND.set(Some(cmd)),
      Err(err) => {
         log_write(
            Level::Info,
            &format!("mass-leave-servers: command registration: {err:?}"),
         );
      },
   }
}

fn refresh_entry_points(lang: Lang) {
   define_settings(lang);
   sync_server_list_button(lang);
   register_guild_menu(lang);
   register_command(lang);
}

fn sort_select(lang: Lang, current: SortMode) -> Select {
   Select {
      entries:  vec![
         SelectEntry {
            value: SortMode::NameAsc.as_key().to_owned(),
            label: lang.sort_name_asc().to_owned(),
         },
         SelectEntry {
            value: SortMode::NameDesc.as_key().to_owned(),
            label: lang.sort_name_desc().to_owned(),
         },
         SelectEntry {
            value: SortMode::JoinedOldest.as_key().to_owned(),
            label: lang.sort_joined_oldest().to_owned(),
         },
         SelectEntry {
            value: SortMode::JoinedNewest.as_key().to_owned(),
            label: lang.sort_joined_newest().to_owned(),
         },
      ],
      selected: Some(current.as_key().to_owned()),
   }
}

impl DialogUi {
   fn open(guilds: Vec<GuildInfo>, preselect: Option<u64>, lang: Lang) -> Result<Self, UiError> {
      let mut selected = HashSet::new();
      if let Some(id) = preselect
         && guilds.iter().any(|g| g.id == id && !g.owner)
      {
         selected.insert(id);
      }

      let root = Node::create(
         TAG_DIALOG_ROOT,
         &Component::Column(stack(Space::Sm, Align::Stretch, false)),
      )?;

      // Search & sort bar
      let controls = Node::create(
         TAG_NONE,
         &Component::Row(stack(Space::Sm, Align::Center, false)),
      )?;
      let search_input = Node::create(
         TAG_SEARCH_INPUT,
         &Component::Input(Input {
            initial:     String::new(),
            placeholder: lang.search_placeholder().to_owned(),
            style:       InputStyle::Search,
            multiline:   false,
         }),
      )?;
      let sort_select_node = Node::create_select(TAG_SORT_SELECT, &sort_select(lang, SortMode::NameAsc))?;
      controls.insert(&search_input, None);
      controls.insert(&sort_select_node, None);
      root.insert(&controls, None);

      // Toolbar: select all / clear / refresh + summary
      let toolbar = Node::create(
         TAG_NONE,
         &Component::Row(stack(Space::Sm, Align::Center, true)),
      )?;
      let select_all_btn = Node::create(
         TAG_SELECT_ALL,
         &button_component(lang.select_all_visible(), ButtonStyle::Secondary, false),
      )?;
      let clear_btn = Node::create(
         TAG_CLEAR_ALL,
         &button_component(lang.clear_selection(), ButtonStyle::Secondary, false),
      )?;
      let refresh_btn = Node::create(
         TAG_REFRESH,
         &button_component(lang.refresh(), ButtonStyle::Secondary, false),
      )?;
      let summary_text = Node::create(TAG_NONE, &text_component("", TextStyle::Muted))?;
      toolbar.insert(&select_all_btn, None);
      toolbar.insert(&clear_btn, None);
      toolbar.insert(&refresh_btn, None);
      root.insert(&toolbar, None);
      root.insert(&summary_text, None);

      root.insert(&Node::create(TAG_NONE, &Component::Divider)?, None);

      // Scrollable server list
      let scroll = Node::create(
         TAG_NONE,
         &Component::Scroll(Scroll {
            max_height: Some(380),
            columns:    1,
         }),
      )?;
      root.insert(&scroll, None);

      // Progress area (updated while leaving)
      let progress_text = Node::create(TAG_NONE, &text_component("", TextStyle::Muted))?;
      let progress_bar = Node::create_progress(TAG_NONE, &Progress {
         value: 0.0,
         label: lang.dialog_title().to_owned(),
      })
      .ok();
      let stop_btn = Node::create(
         TAG_CANCEL_LEAVE_BTN,
         &button_component(lang.stop(), ButtonStyle::Secondary, true),
      )?;
      let progress_row = Node::create(
         TAG_NONE,
         &Component::Row(stack(Space::Sm, Align::Center, false)),
      )?;
      progress_row.insert(&progress_text, None);
      progress_row.insert(&stop_btn, None);
      if let Some(bar) = &progress_bar {
         root.insert(bar, None);
      }
      root.insert(&progress_row, None);

      // Footer
      let footer = Node::create(
         TAG_NONE,
         &Component::Row(stack(Space::Sm, Align::Center, false)),
      )?;
      let close_btn = Node::create(
         TAG_CLOSE_BTN,
         &button_component(lang.close(), ButtonStyle::Secondary, false),
      )?;
      let leave_btn = Node::create(
         TAG_LEAVE_BTN,
         &button_component(&lang.leave_button(0), ButtonStyle::Danger, true),
      )?;
      footer.insert(&close_btn, None);
      footer.insert(&leave_btn, None);

      let mounted = open_dialog(
         &Dialog {
            title:    lang.dialog_title().to_owned(),
            subtitle: Some(lang.dialog_subtitle().to_owned()),
            size:     DialogSize::Large,
         },
         &root,
         Some(&footer),
      )?;

      let mut ui = Self {
         _mounted: mounted,
         _root: root,
         _search_input: search_input,
         _sort_select: sort_select_node,
         summary_text,
         scroll,
         row_nodes: Vec::new(),
         progress_bar,
         progress_text,
         stop_btn,
         select_all_btn,
         clear_btn,
         refresh_btn,
         leave_btn,
         _close_btn: close_btn,
         guilds,
         selected,
         query: String::new(),
         sort: SortMode::NameAsc,
         lang,
      };
      ui.rebuild_rows();
      ui.sync_status();
      Ok(ui)
   }

   fn clear_rows(&mut self) {
      for node in self.row_nodes.drain(..) {
         self.scroll.remove(&node);
      }
   }

   fn rebuild_rows(&mut self) {
      self.clear_rows();
      let lang = self.lang;
      let leaving = LEAVING.get();
      let visible = filter_and_sort(&self.guilds, &self.query, self.sort);

      if visible.is_empty() {
         let msg = if self.guilds.is_empty() {
            lang.no_servers()
         } else {
            lang.no_matches()
         };
         if let Ok(node) = Node::create(TAG_NONE, &text_component(msg, TextStyle::Muted)) {
            self.scroll.insert(&node, None);
            self.row_nodes.push(node);
         }
         return;
      }

      for idx in visible {
         let guild = &self.guilds[idx];
         let Ok(row) = Node::create(
            TAG_NONE,
            &Component::Row(stack(Space::Sm, Align::Center, false)),
         ) else {
            continue;
         };

         if let Ok(icon) = Node::create_server_icon(TAG_NONE, guild.id, 30) {
            row.insert(&icon, None);
         }

         if guild.owner {
            if let Ok(name) = Node::create(TAG_NONE, &text_component(&guild.name, TextStyle::Body)) {
               row.insert(&name, None);
            }
            let badge = Node::create_badge(TAG_NONE, &Badge {
               text:  lang.owner_badge().to_owned(),
               color: Some(OWNER_BADGE_COLOR),
            })
            .or_else(|_| {
               Node::create(
                  TAG_NONE,
                  &text_component(&format!("[{}]", lang.owner_badge()), TextStyle::Muted),
               )
            });
            if let Ok(badge) = badge {
               row.insert(&badge, None);
            }
         } else {
            let tag = TAG_SERVER_BASE.saturating_add(idx as u32);
            let checked = self.selected.contains(&guild.id);
            let label = match guild.member_count {
               Some(count) => format!("{} ({count})", guild.name),
               None => guild.name.clone(),
            };
            let control = Node::create_checkbox(tag, &Checkbox {
               label: label.clone(),
               checked,
            })
            .or_else(|_| {
               Node::create(
                  tag,
                  &Component::Toggle(Toggle {
                     label,
                     on: checked,
                  }),
               )
            });
            if let Ok(control) = control {
               row.insert(&control, None);
            }
         }

         // Disable actions implicitly during leaving via guard in ui_event.
         let _ = leaving;
         self.scroll.insert(&row, None);
         self.row_nodes.push(row);
      }
   }

   fn sync_status(&self) {
      let lang = self.lang;
      let total = self.guilds.len();
      let owned = self.guilds.iter().filter(|g| g.owner).count();
      let selected = self.selected.len();
      let leaving = LEAVING.get();

      let _ = self.summary_text.update(&text_component(
         &lang.summary(selected, total, owned),
         TextStyle::Muted,
      ));
      let _ = self.leave_btn.update(&button_component(
         &lang.leave_button(selected),
         ButtonStyle::Danger,
         leaving || selected == 0,
      ));
      let _ = self.select_all_btn.update(&button_component(
         lang.select_all_visible(),
         ButtonStyle::Secondary,
         leaving,
      ));
      let _ = self.clear_btn.update(&button_component(
         lang.clear_selection(),
         ButtonStyle::Secondary,
         leaving || selected == 0,
      ));
      let _ = self.refresh_btn.update(&button_component(
         lang.refresh(),
         ButtonStyle::Secondary,
         leaving,
      ));
      let _ = self.stop_btn.update(&button_component(
         lang.stop(),
         ButtonStyle::Secondary,
         !leaving || CANCEL_REQUESTED.get(),
      ));
   }

   fn set_progress(&self, value: f32, message: &str) {
      if let Some(bar) = &self.progress_bar {
         let _ = bar.update_progress(&Progress {
            value: value.clamp(0.0, 1.0),
            label: message.to_owned(),
         });
      }
      let _ = self.progress_text.update(&text_component(message, TextStyle::Muted));
   }
}

async fn open_manager(preselect: Option<u64>) {
   let lang = current_lang();
   toast(lang.loading());
   let guilds = match load_guilds().await {
      Ok(list) => list,
      Err(err) => {
         log_write(
            Level::Warn,
            &format!("mass-leave-servers: load guilds failed: {err}"),
         );
         toast(&lang.load_failed(&err));
         return;
      },
   };
   DIALOG.take();
   match DialogUi::open(guilds, preselect, lang) {
      Ok(ui) => DIALOG.set(Some(ui)),
      Err(err) => {
         log_write(
            Level::Warn,
            &format!("mass-leave-servers: open dialog failed: {}", err.name()),
         );
         toast(&lang.open_failed(err.name()));
      },
   }
}

async fn refresh_dialog() {
   if LEAVING.get() {
      return;
   }
   let lang = current_lang();
   let guilds = match load_guilds().await {
      Ok(list) => list,
      Err(err) => {
         toast(&lang.load_failed(&err));
         return;
      },
   };
   DIALOG.with_borrow_mut(|dialog| {
      if let Some(ui) = dialog {
         let valid_ids: HashSet<u64> = guilds
            .iter()
            .filter(|g| !g.owner)
            .map(|g| g.id)
            .collect();
         ui.guilds = guilds;
         ui.selected.retain(|id| valid_ids.contains(id));
         ui.rebuild_rows();
         ui.sync_status();
      }
   });
}

enum LeaveOutcome {
   Left,
   Failed(String),
}

async fn leave_single_guild(guild_id: u64, lang: Lang) -> LeaveOutcome {
   let path = format!("/users/@me/guilds/{guild_id}");
   let body = Some("{\"lurking\":false}".to_owned());

   for attempt in 0..=MAX_RETRIES_429 {
      if CANCEL_REQUESTED.get() {
         return LeaveOutcome::Failed("cancelled".to_owned());
      }
      let req = Write {
         method: WriteMethod::Delete,
         path:   path.clone(),
         body:   body.clone(),
      };
      match send(req).await {
         Ok(res) if (200..300).contains(&res.status) || res.status == 404 => {
            return LeaveOutcome::Left;
         },
         Ok(res) if res.status == 429 && attempt < MAX_RETRIES_429 => {
            let wait_ms = parse_retry_after_ms(&res.body);
            let msg = lang.rate_limited(wait_ms as f32 / 1000.0);
            DIALOG.with_borrow(|dialog| {
               if let Some(ui) = dialog {
                  let _ = ui.progress_text.update(&text_component(&msg, TextStyle::Muted));
               }
            });
            sleep(wait_ms).await;
         },
         Ok(res) => {
            return LeaveOutcome::Failed(format!("HTTP {}", res.status));
         },
         Err(err) => {
            return LeaveOutcome::Failed(err.name().to_owned());
         },
      }
   }

   LeaveOutcome::Failed("rate limited".to_owned())
}

async fn leave_selected() {
   let lang = current_lang();
   if LEAVING.get() {
      toast(lang.already_leaving());
      return;
   }

   let targets: Vec<(u64, String)> = DIALOG.with_borrow(|dialog| {
      let Some(ui) = dialog else {
         return Vec::new();
      };
      ui.guilds
         .iter()
         .filter(|g| !g.owner && ui.selected.contains(&g.id))
         .map(|g| (g.id, g.name.clone()))
         .collect()
   });

   if targets.is_empty() {
      toast(lang.no_selection());
      return;
   }

   if confirm_before_leave() {
      let names: Vec<&str> = targets.iter().map(|(_, n)| n.as_str()).collect();
      let picked = choose(
         Some(lang.confirm_title(targets.len())),
         Some(lang.confirm_message(&names)),
         vec![
            Choice {
               label:  lang.confirm_action(targets.len()),
               icon:   Some(Icon::Svg(DOOR_EXIT_SVG.to_owned())),
               danger: true,
            },
            Choice {
               label:  lang.cancel().to_owned(),
               icon:   None,
               danger: false,
            },
         ],
      )
      .await;
      if picked != Some(0) {
         return;
      }
   }

   LEAVING.set(true);
   CANCEL_REQUESTED.set(false);
   DIALOG.with_borrow(|dialog| {
      if let Some(ui) = dialog {
         ui.sync_status();
      }
   });

   let total = targets.len();
   let gap_ms = delay_ms();
   let mut succeeded = 0usize;
   let mut failed = 0usize;
   let mut cancelled = false;
   let mut left_ids = HashSet::new();

   for (index, (guild_id, guild_name)) in targets.into_iter().enumerate() {
      if CANCEL_REQUESTED.get() {
         cancelled = true;
         break;
      }

      let progress_msg = lang.leaving_progress(index + 1, total, &guild_name);
      DIALOG.with_borrow(|dialog| {
         if let Some(ui) = dialog {
            ui.set_progress(index as f32 / total as f32, &progress_msg);
         }
      });

      match leave_single_guild(guild_id, lang).await {
         LeaveOutcome::Left => {
            succeeded += 1;
            left_ids.insert(guild_id);
         },
         LeaveOutcome::Failed(reason) => {
            if CANCEL_REQUESTED.get() {
               cancelled = true;
               break;
            }
            failed += 1;
            log_write(
               Level::Warn,
               &format!("mass-leave-servers: failed to leave {guild_id} ({guild_name}): {reason}"),
            );
         },
      }

      if index + 1 < total && !CANCEL_REQUESTED.get() {
         sleep(gap_ms).await;
      }
   }

   if CANCEL_REQUESTED.get() {
      cancelled = true;
   }

   LEAVING.set(false);
   CANCEL_REQUESTED.set(false);

   let summary = lang.finished_summary(succeeded, failed, cancelled);
   let dialog_open = DIALOG.with_borrow_mut(|dialog| {
      let Some(ui) = dialog else {
         return false;
      };
      if !left_ids.is_empty() {
         ui.guilds.retain(|g| !left_ids.contains(&g.id));
         ui.selected.retain(|id| !left_ids.contains(id));
         ui.rebuild_rows();
      }
      ui.set_progress(
         if cancelled {
            (succeeded + failed) as f32 / total.max(1) as f32
         } else {
            1.0
         },
         &summary,
      );
      ui.sync_status();
      true
   });

   toast(&summary);
   if !dialog_open || failed > 0 {
      notify(lang.notify_title(), Some(&summary), failed > 0);
   }
}

struct MassLeaveServers;

#[sunbird_sdk::plugin(
   grants: [discord_write, gateway],
   description: "Select multiple Discord servers and leave them all at once (EN/FR)",
   version: "1.0.0",
   author: "Lazy-BOT19",
   min_sunbird: "2026.12.17.1452",
)]
impl Plugin for MassLeaveServers {
   async fn init() -> Result<(), String> {
      let locale = detect_discord_locale().await;
      DISCORD_LOCALE.set(locale);
      let lang = current_lang();
      refresh_entry_points(lang);
      Ok(())
   }

   async fn setting_changed(key: String, _value: SettingValue) {
      let lang = current_lang();
      match key.as_str() {
         KEY_LANGUAGE => refresh_entry_points(lang),
         KEY_SHOW_BUTTON | KEY_TEXT_ONLY => sync_server_list_button(lang),
         _ => {},
      }
   }

   async fn setting_pressed(key: String) {
      if key == KEY_OPEN_MANAGER {
         open_manager(None).await;
      }
   }

   async fn menu_action(tag: u32, _child: Option<u32>, _target: MenuTarget, id: u64) {
      if tag == TAG_MENU_GUILD {
         open_manager(Some(id)).await;
      }
   }

   async fn command(tag: u32, _args: String, _place: Place) -> Outcome {
      if tag == TAG_COMMAND {
         open_manager(None).await;
      }
      Outcome::None
   }

   async fn account_switched(_user: u64) {
      CANCEL_REQUESTED.set(true);
      DIALOG.take();
      let locale = detect_discord_locale().await;
      DISCORD_LOCALE.set(locale);
      let lang = current_lang();
      refresh_entry_points(lang);
   }

   async fn ui_event(tag: u32, event: Event, _place: Place) {
      match (tag, event) {
         (TAG_SERVER_LIST_BTN, Event::Press) => {
            open_manager(None).await;
         },
         (TAG_DIALOG_ROOT, Event::Dismissed) => {
            DIALOG.take();
         },
         (TAG_CLOSE_BTN, Event::Press) => {
            DIALOG.take();
         },
         (TAG_SEARCH_INPUT, Event::Input(text)) | (TAG_SEARCH_INPUT, Event::Submit(text)) => {
            DIALOG.with_borrow_mut(|dialog| {
               if let Some(ui) = dialog {
                  ui.query = text;
                  ui.rebuild_rows();
               }
            });
         },
         (TAG_SORT_SELECT, Event::Input(val)) => {
            DIALOG.with_borrow_mut(|dialog| {
               if let Some(ui) = dialog {
                  ui.sort = SortMode::from_key(&val);
                  ui.rebuild_rows();
               }
            });
         },
         (TAG_SELECT_ALL, Event::Press) => {
            if LEAVING.get() {
               return;
            }
            DIALOG.with_borrow_mut(|dialog| {
               if let Some(ui) = dialog {
                  let visible = filter_and_sort(&ui.guilds, &ui.query, ui.sort);
                  for idx in visible {
                     let guild = &ui.guilds[idx];
                     if !guild.owner {
                        ui.selected.insert(guild.id);
                     }
                  }
                  ui.rebuild_rows();
                  ui.sync_status();
               }
            });
         },
         (TAG_CLEAR_ALL, Event::Press) => {
            if LEAVING.get() {
               return;
            }
            DIALOG.with_borrow_mut(|dialog| {
               if let Some(ui) = dialog {
                  ui.selected.clear();
                  ui.rebuild_rows();
                  ui.sync_status();
               }
            });
         },
         (TAG_REFRESH, Event::Press) => {
            refresh_dialog().await;
         },
         (TAG_CANCEL_LEAVE_BTN, Event::Press) => {
            if LEAVING.get() {
               CANCEL_REQUESTED.set(true);
               let lang = current_lang();
               DIALOG.with_borrow(|dialog| {
                  if let Some(ui) = dialog {
                     let _ = ui
                        .progress_text
                        .update(&text_component(lang.stopping(), TextStyle::Muted));
                     ui.sync_status();
                  }
               });
            }
         },
         (TAG_LEAVE_BTN, Event::Press) => {
            leave_selected().await;
         },
         (t, Event::Toggled(on)) if t >= TAG_SERVER_BASE => {
            if LEAVING.get() {
               return;
            }
            let idx = (t - TAG_SERVER_BASE) as usize;
            DIALOG.with_borrow_mut(|dialog| {
               if let Some(ui) = dialog
                  && let Some(guild) = ui.guilds.get(idx)
                  && !guild.owner
               {
                  if on {
                     ui.selected.insert(guild.id);
                  } else {
                     ui.selected.remove(&guild.id);
                  }
                  ui.sync_status();
               }
            });
         },
         _ => {},
      }
   }
}
