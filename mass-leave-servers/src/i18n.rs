//! Bilingual (English / French) localization strings for Mass Leave Servers.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Lang {
   #[default]
   En,
   Fr,
}

impl Lang {
   pub fn detect_from_locale(locale: Option<&str>) -> Self {
      if locale.is_some_and(|l| l.to_ascii_lowercase().starts_with("fr")) {
         Self::Fr
      } else {
         Self::En
      }
   }

   pub fn resolve(setting: &str, discord_locale: Option<&str>) -> Self {
      match setting {
         "fr" => Self::Fr,
         "en" => Self::En,
         _ => Self::detect_from_locale(discord_locale),
      }
   }

   // --- Entry points ---

   pub const fn server_list_button(self) -> &'static str {
      match self {
         Self::En => "Leave\nServers",
         Self::Fr => "Quitter\nserveurs",
      }
   }

   pub const fn guild_menu_label(self) -> &'static str {
      match self {
         Self::En => "Mass Leave Servers...",
         Self::Fr => "Quitter plusieurs serveurs...",
      }
   }

   pub const fn command_description(self) -> &'static str {
      match self {
         Self::En => "Open the multi-select server leave dialog",
         Self::Fr => "Ouvrir la fenêtre pour quitter plusieurs serveurs",
      }
   }

   // --- Settings ---

   pub const fn setting_language_title(self) -> &'static str {
      match self {
         Self::En => "Language / Langue",
         Self::Fr => "Langue / Language",
      }
   }

   pub const fn setting_language_desc(self) -> &'static str {
      match self {
         Self::En => "Choose the plugin interface language (Auto follows Discord)",
         Self::Fr => "Choisir la langue de l'interface (Auto suit celle de Discord)",
      }
   }

   pub const fn setting_lang_auto(self) -> &'static str {
      match self {
         Self::En => "Auto (Discord)",
         Self::Fr => "Auto (Discord)",
      }
   }

   pub const fn setting_open_title(self) -> &'static str {
      match self {
         Self::En => "Open Mass Leave Servers",
         Self::Fr => "Ouvrir la gestion des serveurs",
      }
   }

   pub const fn setting_open_desc(self) -> &'static str {
      match self {
         Self::En => "Display your server list and select multiple servers to leave at once",
         Self::Fr => "Afficher vos serveurs et en sélectionner plusieurs à quitter d'un coup",
      }
   }

   pub const fn setting_show_button_title(self) -> &'static str {
      match self {
         Self::En => "Show button in server list",
         Self::Fr => "Afficher le bouton dans la liste des serveurs",
      }
   }

   pub const fn setting_show_button_desc(self) -> &'static str {
      match self {
         Self::En => "Adds a quick button below Home in the server rail (Desktop)",
         Self::Fr => "Ajoute un bouton rapide sous Accueil dans la barre des serveurs (Desktop)",
      }
   }

   pub const fn setting_text_only_title(self) -> &'static str {
      match self {
         Self::En => "Text-only server list button",
         Self::Fr => "Bouton texte uniquement",
      }
   }

   pub const fn setting_text_only_desc(self) -> &'static str {
      match self {
         Self::En => "Show the server list button without a background",
         Self::Fr => "Affiche le bouton dans la barre des serveurs sans arrière-plan",
      }
   }

   pub const fn setting_confirm_title(self) -> &'static str {
      match self {
         Self::En => "Ask for confirmation before leaving",
         Self::Fr => "Demander confirmation avant de quitter",
      }
   }

   pub const fn setting_confirm_desc(self) -> &'static str {
      match self {
         Self::En => "Shows a confirmation dialog listing the servers you are about to leave",
         Self::Fr => "Affiche une boîte de confirmation listant les serveurs à quitter",
      }
   }

   pub const fn setting_delay_title(self) -> &'static str {
      match self {
         Self::En => "Delay between requests (ms)",
         Self::Fr => "Délai entre les requêtes (ms)",
      }
   }

   pub const fn setting_delay_desc(self) -> &'static str {
      match self {
         Self::En => "Wait time between each server leave to avoid rate limits (300–10000 ms)",
         Self::Fr => {
            "Temps d'attente entre chaque départ pour éviter les limites de débit (300–10000 ms)"
         },
      }
   }

   // --- Dialog UI ---

   pub const fn dialog_title(self) -> &'static str {
      match self {
         Self::En => "Mass Leave Servers",
         Self::Fr => "Quitter plusieurs serveurs",
      }
   }

   pub const fn dialog_subtitle(self) -> &'static str {
      match self {
         Self::En => "Select the servers you want to leave. Owned servers cannot be left.",
         Self::Fr => {
            "Sélectionnez les serveurs à quitter. Les serveurs dont vous êtes propriétaire ne \
             peuvent pas être quittés."
         },
      }
   }

   pub const fn search_placeholder(self) -> &'static str {
      match self {
         Self::En => "Search by name or ID...",
         Self::Fr => "Rechercher par nom ou ID...",
      }
   }

   pub const fn sort_name_asc(self) -> &'static str {
      match self {
         Self::En => "Name (A–Z)",
         Self::Fr => "Nom (A–Z)",
      }
   }

   pub const fn sort_name_desc(self) -> &'static str {
      match self {
         Self::En => "Name (Z–A)",
         Self::Fr => "Nom (Z–A)",
      }
   }

   pub const fn sort_joined_oldest(self) -> &'static str {
      match self {
         Self::En => "Oldest joined",
         Self::Fr => "Rejoint il y a longtemps",
      }
   }

   pub const fn sort_joined_newest(self) -> &'static str {
      match self {
         Self::En => "Newest joined",
         Self::Fr => "Rejoint récemment",
      }
   }

   pub const fn select_all_visible(self) -> &'static str {
      match self {
         Self::En => "Select all",
         Self::Fr => "Tout sélectionner",
      }
   }

   pub const fn clear_selection(self) -> &'static str {
      match self {
         Self::En => "Clear",
         Self::Fr => "Effacer",
      }
   }

   pub const fn refresh(self) -> &'static str {
      match self {
         Self::En => "Refresh",
         Self::Fr => "Actualiser",
      }
   }

   pub const fn owner_badge(self) -> &'static str {
      match self {
         Self::En => "Owner",
         Self::Fr => "Propriétaire",
      }
   }

   pub const fn loading(self) -> &'static str {
      match self {
         Self::En => "Loading servers...",
         Self::Fr => "Chargement des serveurs...",
      }
   }

   pub const fn no_servers(self) -> &'static str {
      match self {
         Self::En => "No servers found.",
         Self::Fr => "Aucun serveur trouvé.",
      }
   }

   pub const fn no_matches(self) -> &'static str {
      match self {
         Self::En => "No servers match your search.",
         Self::Fr => "Aucun serveur ne correspond à votre recherche.",
      }
   }

   pub const fn close(self) -> &'static str {
      match self {
         Self::En => "Close",
         Self::Fr => "Fermer",
      }
   }

   pub const fn stop(self) -> &'static str {
      match self {
         Self::En => "Stop",
         Self::Fr => "Arrêter",
      }
   }

   pub const fn stopping(self) -> &'static str {
      match self {
         Self::En => "Stopping after current request...",
         Self::Fr => "Arrêt après la requête en cours...",
      }
   }

   pub const fn cancel(self) -> &'static str {
      match self {
         Self::En => "Cancel",
         Self::Fr => "Annuler",
      }
   }

   pub const fn no_selection(self) -> &'static str {
      match self {
         Self::En => "Select at least one server first.",
         Self::Fr => "Sélectionnez d'abord au moins un serveur.",
      }
   }

   pub const fn already_leaving(self) -> &'static str {
      match self {
         Self::En => "Already leaving servers.",
         Self::Fr => "Départ en cours.",
      }
   }

   pub fn load_failed(self, err: &str) -> String {
      match self {
         Self::En => format!("Could not load servers: {err}"),
         Self::Fr => format!("Impossible de charger les serveurs : {err}"),
      }
   }

   pub fn open_failed(self, err: &str) -> String {
      match self {
         Self::En => format!("Could not open Mass Leave dialog ({err})"),
         Self::Fr => format!("Impossible d'ouvrir la fenêtre ({err})"),
      }
   }

   pub fn summary(self, selected: usize, total: usize, owned: usize) -> String {
      match self {
         Self::En => {
            if owned > 0 {
               format!("{selected} selected / {total} servers ({owned} owned)")
            } else {
               format!("{selected} selected / {total} servers")
            }
         },
         Self::Fr => {
            if owned > 0 {
               let srv = if total <= 1 { "serveur" } else { "serveurs" };
               let own = if owned <= 1 { "propriétaire" } else { "propriétaires" };
               format!("{selected} sélectionné(s) / {total} {srv} ({owned} {own})")
            } else {
               let srv = if total <= 1 { "serveur" } else { "serveurs" };
               format!("{selected} sélectionné(s) / {total} {srv}")
            }
         },
      }
   }

   pub fn leave_button(self, count: usize) -> String {
      match self {
         Self::En => {
            if count == 0 {
               "Leave Selected".to_owned()
            } else {
               format!("Leave Selected ({count})")
            }
         },
         Self::Fr => {
            if count == 0 {
               "Quitter la sélection".to_owned()
            } else {
               format!("Quitter la sélection ({count})")
            }
         },
      }
   }

   // --- Confirmation dialog ---

   pub fn confirm_title(self, count: usize) -> String {
      match self {
         Self::En => {
            let word = if count == 1 { "server" } else { "servers" };
            format!("Leave {count} {word}?")
         },
         Self::Fr => {
            let word = if count == 1 { "serveur" } else { "serveurs" };
            format!("Quitter {count} {word} ?")
         },
      }
   }

   pub fn confirm_message(self, names: &[&str]) -> String {
      const PREVIEW: usize = 8;
      let mut list = String::new();
      for name in names.iter().take(PREVIEW) {
         list.push_str("\n• ");
         list.push_str(name);
      }
      if names.len() > PREVIEW {
         let rest = names.len() - PREVIEW;
         match self {
            Self::En => list.push_str(&format!("\n… and {rest} more")),
            Self::Fr => list.push_str(&format!("\n… et {rest} autre(s)")),
         }
      }
      match self {
         Self::En => {
            format!(
               "You are about to permanently leave the following servers:{list}\n\nThis cannot \
                be undone without a new invite."
            )
         },
         Self::Fr => {
            format!(
               "Vous allez quitter définitivement les serveurs suivants :{list}\n\nCette action \
                est irréversible sans une nouvelle invitation."
            )
         },
      }
   }

   pub fn confirm_action(self, count: usize) -> String {
      match self {
         Self::En => format!("Leave ({count})"),
         Self::Fr => format!("Quitter ({count})"),
      }
   }

   // --- Progress & Results ---

   pub fn leaving_progress(self, done: usize, total: usize, name: &str) -> String {
      match self {
         Self::En => format!("Leaving {done}/{total}: {name}"),
         Self::Fr => format!("Départ {done}/{total} : {name}"),
      }
   }

   pub fn rate_limited(self, secs: f32) -> String {
      match self {
         Self::En => format!("Rate limited, waiting {secs:.1}s..."),
         Self::Fr => format!("Limite de débit atteinte, attente de {secs:.1}s..."),
      }
   }

   pub fn finished_summary(self, left: usize, failed: usize, cancelled: bool) -> String {
      match self {
         Self::En => {
            let word = if left == 1 { "server" } else { "servers" };
            let mut msg = format!("Left {left} {word}");
            if failed > 0 {
               msg.push_str(&format!(", {failed} failed"));
            }
            if cancelled {
               msg.push_str(" (stopped)");
            }
            msg
         },
         Self::Fr => {
            let word = if left == 1 { "serveur" } else { "serveurs" };
            let mut msg = format!("{left} {word} quitté(s)");
            if failed > 0 {
               msg.push_str(&format!(", {failed} échec(s)"));
            }
            if cancelled {
               msg.push_str(" (arrêté)");
            }
            msg
         },
      }
   }

   pub const fn notify_title(self) -> &'static str {
      match self {
         Self::En => "Mass Leave Servers",
         Self::Fr => "Quitter plusieurs serveurs",
      }
   }
}
