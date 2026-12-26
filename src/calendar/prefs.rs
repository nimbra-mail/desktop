//! What the calendar remembers on this computer, in `calendar.json` in the data folder: the
//! accounts connected, which calendars each view shows, the names the user gave them, and the
//! last span looked at. Nothing
//! in it is secret: the sign-ins are in the keychain (`nimbra_core::calendar::signin`).

use std::collections::{BTreeMap, BTreeSet};

use nimbra_core::calendar::{Account, Calendar, Service};
use serde::{Deserialize, Serialize};

/// How much of the calendar the page shows at once.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Span {
    Day,
    #[default]
    Week,
    Month,
}

impl Span {
    pub const ALL: [Span; 3] = [Span::Day, Span::Week, Span::Month];
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CalendarPrefs {
    #[serde(deserialize_with = "understood")]
    pub accounts: Vec<Account>,
    /// The Space each account's calendars are in, by account id, where the user picked one.
    /// Otherwise they are where the mail account with the same address is.
    pub spaces: BTreeMap<String, String>,
    /// The calendars turned on or off in each view (`ALL_SPACES` or a Space's id), by
    /// `key_of`. One that is not here is shown as it is at its provider.
    pub shown: BTreeMap<String, BTreeMap<String, bool>>,
    /// The names given in Nimbra alone: an account's by its id, a calendar's by `key_of`.
    pub names: BTreeMap<String, String>,
    /// The colours given to calendars in Nimbra alone, by `key_of`.
    pub colors: BTreeMap<String, u32>,
    /// Those given to events whose provider keeps none, by event or by series (`colors`).
    /// `None` for a time that has its calendar's while its series has another.
    pub event_colors: BTreeMap<String, Option<u32>>,
    /// The events added from the files of emails: what each file's event is known by
    /// (`from_file::key_of`), and the `uid` of the one made for it.
    pub added: BTreeMap<String, String>,
    /// The accounts whose calendars are folded away in the sidebar, by id.
    pub folded: BTreeSet<String>,
    pub span: Span,
    /// A notification before each meeting (`reminders`).
    pub notifies: bool,
    /// The time zone shown beside the hours, by its name (`zones`).
    pub second_zone: Option<String>,
}

impl Default for CalendarPrefs {
    fn default() -> Self {
        CalendarPrefs {
            accounts: Vec::new(),
            spaces: BTreeMap::new(),
            shown: BTreeMap::new(),
            names: BTreeMap::new(),
            colors: BTreeMap::new(),
            event_colors: BTreeMap::new(),
            added: BTreeMap::new(),
            folded: BTreeSet::new(),
            span: Span::default(),
            notifies: true,
            second_zone: None,
        }
    }
}

/// The accounts this version understands: one it does not is left out, and the others stay.
fn understood<'de, D: serde::Deserializer<'de>>(from: D) -> Result<Vec<Account>, D::Error> {
    let accounts = Vec::<serde_json::Value>::deserialize(from)?;
    let read = |account| serde_json::from_value(account).ok();
    Ok(accounts.into_iter().filter_map(read).collect())
}

/// The view of every Space at once, in `CalendarPrefs::shown`.
pub const ALL_SPACES: &str = "all";

/// A calendar's name in the preferences: two accounts can have a calendar of the same id.
pub fn key_of(account: &str, calendar: &str) -> String {
    format!("{account}/{calendar}")
}

impl CalendarPrefs {
    pub fn shows(&self, view: &str, calendar: &Calendar) -> bool {
        self.shown
            .get(view)
            .and_then(|chosen| chosen.get(&key_of(&calendar.account, &calendar.id)))
            .copied()
            .unwrap_or(calendar.shown)
    }

    pub fn show(&mut self, view: &str, calendar: &Calendar, on: bool) {
        self.shown
            .entry(view.to_string())
            .or_default()
            .insert(key_of(&calendar.account, &calendar.id), on);
    }

    /// Forgets what was chosen about a calendar that is no more.
    pub fn forget_calendar(&mut self, calendar: &Calendar) {
        let key = key_of(&calendar.account, &calendar.id);
        for chosen in self.shown.values_mut() {
            chosen.remove(&key);
        }
        self.names.remove(&key);
        self.colors.remove(&key);
        let events = format!("{key}/");
        self.event_colors.retain(|key, _| !key.starts_with(&events));
    }

    /// Adds an account, or takes the place of the one with its id (signed in again).
    pub fn connect(&mut self, account: Account) {
        match self.accounts.iter_mut().find(|a| a.id == account.id) {
            Some(known) => *known = account,
            None => self.accounts.push(account),
        }
    }

    /// Forgets an account and everything chosen about its calendars.
    pub fn disconnect(&mut self, id: &str) {
        self.accounts.retain(|account| account.id != id);
        self.spaces.remove(id);
        let of_account = key_of(id, "");
        for chosen in self.shown.values_mut() {
            chosen.retain(|key, _| !key.starts_with(&of_account));
        }
        self.shown.retain(|_, chosen| !chosen.is_empty());
        self.names
            .retain(|key, _| key != id && !key.starts_with(&of_account));
        self.colors.retain(|key, _| !key.starts_with(&of_account));
        self.event_colors
            .retain(|key, _| !key.starts_with(&of_account));
        self.folded.remove(id);
    }

    /// What the account is called: the name given to it, else its address.
    pub fn account_name<'a>(&'a self, account: &'a Account) -> &'a str {
        self.names.get(&account.id).unwrap_or(&account.email)
    }

    /// The same where it is seen beside others: with its server when another one at the same
    /// kind of service has that name, and so the same logo.
    pub fn account_label(&self, account: &Account) -> String {
        let name = self.account_name(account);
        let is_alike = |other: &Account| {
            other.id != account.id
                && other.service == account.service
                && self.account_name(other) == name
        };
        match self.accounts.iter().any(is_alike) {
            true => format!("{name} · {}", super::names::kept_at(account)),
            false => name.to_string(),
        }
    }

    /// The same where nothing else says its provider: an iCloud and a Google account often have
    /// one address.
    pub fn account_label_anywhere(&self, account: &Account) -> String {
        let name = self.account_label(account);
        let mut others = self.accounts.iter().filter(|other| other.id != account.id);
        if !others.any(|other| self.account_label(other) == name) {
            return name;
        }
        let kept_at = match account.service {
            Service::CalDav => super::names::kept_at(account),
            service => super::repeat::service_name(service),
        };
        format!("{name} · {kept_at}")
    }

    /// What the calendar is called: the name given to it, else its provider's.
    pub fn calendar_name<'a>(&'a self, calendar: &'a Calendar) -> &'a str {
        self.names
            .get(&key_of(&calendar.account, &calendar.id))
            .unwrap_or(&calendar.name)
    }

    /// Names an account or a calendar, by its key in `names`. Nothing, or the name it has at
    /// its provider, gives it that one back.
    pub fn rename(&mut self, key: String, name: &str, own: &str) {
        match name.trim() {
            "" => self.names.remove(&key),
            name if name == own => self.names.remove(&key),
            name => self.names.insert(key, name.to_string()),
        };
    }
}

impl CalendarPrefs {
    /// These, from a backup, over the ones `here`: what they chose wins, and an account
    /// connected here stays, with what the backup chose for it under another id.
    pub fn restored_over(self, here: &CalendarPrefs) -> CalendarPrefs {
        let mut restored = CalendarPrefs {
            span: self.span,
            notifies: self.notifies,
            second_zone: self.second_zone.or_else(|| here.second_zone.clone()),
            ..here.clone()
        };
        let mut ids = BTreeMap::new();
        for account in self.accounts {
            let known = here
                .accounts
                .iter()
                .find(|known| known.id == account.id || known.is_same_as(&account));
            match known {
                Some(known) => ids.insert(account.id, known.id.clone()),
                None => {
                    let id = account.id.clone();
                    restored.accounts.push(account);
                    ids.insert(id.clone(), id)
                }
            };
        }
        for (account, space) in self.spaces {
            if let Some(id) = ids.get(&account) {
                restored.spaces.insert(id.clone(), space);
            }
        }
        for (view, chosen) in self.shown {
            let here = restored.shown.entry(view).or_default();
            for (key, on) in chosen {
                if let Some((account, calendar)) = key.split_once('/')
                    && let Some(id) = ids.get(account)
                {
                    here.insert(key_of(id, calendar), on);
                }
            }
        }
        for (key, name) in self.names {
            let (account, calendar) = match key.split_once('/') {
                Some((account, calendar)) => (account, Some(calendar)),
                None => (key.as_str(), None),
            };
            if let Some(id) = ids.get(account) {
                let key = calendar.map_or_else(|| id.clone(), |calendar| key_of(id, calendar));
                restored.names.insert(key, name);
            }
        }
        // The rest of a key, a calendar's or an event's, is the provider's own.
        let here = |key: &str| {
            let (account, rest) = key.split_once('/')?;
            Some(key_of(ids.get(account)?, rest))
        };
        let colors = self.colors.into_iter();
        restored
            .colors
            .extend(colors.filter_map(|(key, color)| Some((here(&key)?, color))));
        let colors = self.event_colors.into_iter();
        restored
            .event_colors
            .extend(colors.filter_map(|(key, color)| Some((here(&key)?, color))));
        for (file, made) in self.added {
            restored.added.entry(file).or_insert(made);
        }
        let folded = self.folded.iter().filter_map(|id| ids.get(id).cloned());
        restored.folded.extend(folded);
        restored
    }
}

fn path() -> Option<std::path::PathBuf> {
    crate::folders::data_file("calendar.json")
}

/// The saved preferences; the defaults where none are saved (or the file isn't understood).
pub fn load() -> CalendarPrefs {
    crate::window_frame::kept()
        .then(path)
        .flatten()
        .and_then(|path| std::fs::read(path).ok())
        .map(|bytes| parse(&bytes))
        .unwrap_or_default()
}

fn parse(bytes: &[u8]) -> CalendarPrefs {
    serde_json::from_slice(bytes).unwrap_or_default()
}

/// The preferences to save: the last change wins, whichever save finishes last.
static SAVING: crate::folders::Latest<CalendarPrefs> = crate::folders::Latest::new();

/// Saves them off the main thread, written whole or not at all.
pub fn save(prefs: CalendarPrefs) {
    let Some(path) = path().filter(|_| crate::window_frame::kept()) else {
        return;
    };
    SAVING.set(prefs);
    std::thread::spawn(move || {
        if SAVING.write(&path, serde_json::to_vec).is_err() {
            eprintln!("nimbra: could not save the calendar's preferences");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use nimbra_core::calendar::Service;

    fn account(id: &str, email: &str) -> Account {
        Account {
            id: id.into(),
            service: Service::Google,
            email: email.into(),
            identity: None,
            region: None,
            server: None,
        }
    }

    fn calendar(account: &str, id: &str, shown: bool) -> Calendar {
        Calendar {
            id: id.into(),
            account: account.into(),
            name: id.into(),
            color: None,
            writable: true,
            primary: false,
            shown,
            video: false,
            own: true,
            answers: true,
            reminds: Default::default(),
            own_reminders: true,
            deletable: true,
            keeps_private: true,
            keeps_free: true,
            invites: true,
        }
    }

    #[test]
    fn a_calendar_shows_as_at_its_provider_until_told_otherwise_in_that_view_alone() {
        let mut prefs = CalendarPrefs::default();
        let (team, birthdays) = (
            calendar("a", "team", true),
            calendar("a", "birthdays", false),
        );
        assert!(prefs.shows(ALL_SPACES, &team));
        assert!(!prefs.shows(ALL_SPACES, &birthdays));
        prefs.show("work", &team, false);
        assert!(!prefs.shows("work", &team));
        assert!(prefs.shows(ALL_SPACES, &team));
        // The same id in another account is another calendar.
        assert!(prefs.shows("work", &calendar("b", "team", true)));
    }

    #[test]
    fn an_account_that_goes_takes_what_was_chosen_about_it() {
        let mut prefs = CalendarPrefs::default();
        prefs.connect(account("a", "old@example.com"));
        prefs.connect(account("ab", "other@example.com"));
        prefs.connect(account("a", "mira@example.com"));
        assert_eq!(prefs.accounts.len(), 2);
        assert_eq!(prefs.accounts[0].email, "mira@example.com");
        prefs.spaces.insert("a".into(), "work".into());
        prefs.show(ALL_SPACES, &calendar("a", "team", true), false);
        prefs.show("work", &calendar("ab", "team", true), false);
        prefs.disconnect("a");
        assert_eq!(prefs.accounts.len(), 1);
        assert!(prefs.spaces.is_empty());
        assert!(!prefs.shown.contains_key(ALL_SPACES));
        assert!(!prefs.shows("work", &calendar("ab", "team", true)));
    }

    #[test]
    fn a_backup_brings_its_second_time_zone_and_keeps_the_one_here_without_one() {
        let zone = |name: &str| CalendarPrefs {
            second_zone: Some(name.into()),
            ..CalendarPrefs::default()
        };
        let here = zone("Asia/Kolkata");
        let of = |backup: CalendarPrefs| backup.restored_over(&here).second_zone;
        assert_eq!(of(zone("Asia/Tokyo")).as_deref(), Some("Asia/Tokyo"));
        let none = of(CalendarPrefs::default());
        assert_eq!(none.as_deref(), Some("Asia/Kolkata"));
    }

    #[test]
    fn a_backup_adds_its_accounts_to_those_connected_here() {
        let mut here = CalendarPrefs::default();
        here.connect(account("a", "work@example.com"));
        here.show(ALL_SPACES, &calendar("a", "team", true), false);
        let mut kept = CalendarPrefs::default();
        kept.connect(account("a", "old@example.com"));
        kept.connect(account("b", "home@example.com"));
        kept.show(ALL_SPACES, &calendar("a", "team", true), true);
        kept.spaces.insert("b".into(), "home".into());
        let both = kept.restored_over(&here);
        let emails: Vec<_> = both.accounts.iter().map(|a| a.email.as_str()).collect();
        assert_eq!(emails, ["work@example.com", "home@example.com"]);
        assert!(both.shows(ALL_SPACES, &calendar("a", "team", true)));
        assert_eq!(both.spaces["b"], "home");
    }

    #[test]
    fn an_account_connected_again_since_its_backup_is_not_there_twice() {
        let mut here = CalendarPrefs::default();
        here.connect(account("new", "Mira@example.com"));
        let mut kept = CalendarPrefs::default();
        kept.connect(account("old", "mira@example.com"));
        kept.show(ALL_SPACES, &calendar("old", "team/one", true), false);
        kept.spaces.insert("old".into(), "work".into());
        let both = kept.restored_over(&here);
        assert_eq!(both.accounts, here.accounts);
        assert!(!both.shows(ALL_SPACES, &calendar("new", "team/one", true)));
        assert_eq!(both.spaces.keys().collect::<Vec<_>>(), ["new"]);
        // The same address at another provider is another account.
        let mut zoho = account("z", "mira@example.com");
        zoho.service = Service::Zoho;
        let mut kept = CalendarPrefs::default();
        kept.connect(zoho);
        assert_eq!(kept.restored_over(&here).accounts.len(), 2);
    }

    #[test]
    fn a_name_is_given_taken_back_and_goes_with_its_account() {
        let mut prefs = CalendarPrefs::default();
        let (mira, team) = (
            account("a", "mira@example.com"),
            calendar("a", "team", true),
        );
        prefs.connect(mira.clone());
        prefs.connect(account("ab", "other@example.com"));
        assert_eq!(prefs.account_name(&mira), "mira@example.com");
        prefs.rename("a".into(), "  Northwind ", &mira.email);
        prefs.rename(key_of("a", "team"), "Studio", &team.name);
        prefs.rename("ab".into(), "Other", "other@example.com");
        assert_eq!(prefs.account_name(&mira), "Northwind");
        assert_eq!(prefs.calendar_name(&team), "Studio");
        // The same id in another account is another calendar.
        assert_eq!(prefs.calendar_name(&calendar("ab", "team", true)), "team");
        // An empty name, or the one it had, is its own again.
        for own in [" ", "team"] {
            prefs.rename(key_of("a", "team"), "Studio", &team.name);
            prefs.rename(key_of("a", "team"), own, &team.name);
            assert_eq!(prefs.calendar_name(&team), "team");
        }
        prefs.rename(key_of("a", "team"), "Studio", &team.name);
        prefs.folded.insert("a".into());
        assert_eq!(parse(&serde_json::to_vec(&prefs).unwrap()), prefs);
        prefs.disconnect("a");
        assert_eq!(prefs.names.keys().collect::<Vec<_>>(), ["ab"]);
        assert!(prefs.folded.is_empty());
    }

    #[test]
    fn a_backup_gives_its_names_to_the_accounts_connected_here() {
        let mut here = CalendarPrefs::default();
        here.connect(account("new", "mira@example.com"));
        here.rename("new".into(), "Here", "");
        let mut kept = CalendarPrefs::default();
        kept.connect(account("old", "mira@example.com"));
        kept.rename("old".into(), "Mira", "");
        kept.rename(key_of("old", "team/one"), "Studio", "");
        kept.folded.insert("old".into());
        let both = kept.restored_over(&here);
        assert_eq!(both.account_name(&here.accounts[0]), "Mira");
        assert_eq!(
            both.calendar_name(&calendar("new", "team/one", true)),
            "Studio"
        );
        assert_eq!(both.names.len(), 2);
        assert!(both.folded.contains("new"));
    }

    #[test]
    fn colors_come_back_from_a_backup_and_go_with_their_calendar_or_account() {
        let mut here = CalendarPrefs::default();
        here.connect(account("new", "mira@example.com"));
        let mut kept = CalendarPrefs::default();
        kept.connect(account("old", "mira@example.com"));
        kept.colors.insert(key_of("old", "team"), 0x123456);
        kept.event_colors.insert("old/team/lunch".into(), Some(1));
        kept.event_colors.insert("old/teams/lunch".into(), None);
        assert_eq!(parse(&serde_json::to_vec(&kept).unwrap()), kept);
        let mut both = kept.restored_over(&here);
        assert_eq!(both.colors["new/team"], 0x123456);
        assert_eq!(both.event_colors["new/team/lunch"], Some(1));
        both.forget_calendar(&calendar("new", "team", true));
        assert!(both.colors.is_empty());
        assert_eq!(
            both.event_colors.keys().collect::<Vec<_>>(),
            ["new/teams/lunch"]
        );
        both.disconnect("new");
        assert!(both.event_colors.is_empty());
    }

    #[test]
    fn a_file_that_is_not_understood_is_no_preferences() {
        assert_eq!(parse(b"not json"), CalendarPrefs::default());
        assert_eq!(parse(br#"{"span":"month"}"#).span, Span::Month);
        // Saved before there were notifications: they are on.
        assert!(parse(br#"{"span":"month"}"#).notifies);
        assert!(!parse(br#"{"notifies":false}"#).notifies);
        let mut prefs = CalendarPrefs::default();
        prefs.connect(account("a", "mira@example.com"));
        assert_eq!(parse(&serde_json::to_vec(&prefs).unwrap()), prefs);
        // One account not understood does not lose the others.
        let mut json = serde_json::to_value(&prefs).unwrap();
        let mut unknown = json["accounts"][0].clone();
        unknown["region"] = "mars".into();
        json["accounts"].as_array_mut().unwrap().insert(0, unknown);
        assert_eq!(parse(json.to_string().as_bytes()), prefs);
    }
}
