//! The settings as JSON for an assistant (`mcp::settings_json`): the parts of the settings
//! file (`settings_file`) it may read, and those it asks to change, each checked before the
//! user is asked about them all at once (`assistant_setup`).
//!
//! Only what is named here, so a new setting is not theirs until someone says so. Left out on
//! purpose, as for `mcp::setup::Knob`: what guards the user (remote pictures, where senders'
//! pictures come from, the undo delay, the attachment reminder, notifications, updates, AI,
//! where files are saved), and what names accounts, folders or labels.

use super::*;
use crate::mcp::settings_json::{SettingChange, SettingsAsked, SettingsNow};
use nimbra_core::backup::Backup;
use serde_json::{Map, Value};
use std::collections::BTreeMap;

const PREFERENCES: &str = "preferences";
const APP: &str = "app";
const SHORTCUTS: &str = "shortcuts";

const OFFERED: [(&str, &[&str]); 2] = [
    (
        PREFERENCES,
        &[
            "attachments_above",
            "badge_count",
            "check_every",
            "compose_in_window",
            "custom_colors",
            "dark_emails",
            "dock_badge",
            "done_after_answer",
            "language",
            "mark_read",
            "newest_first",
            "original_view",
            "quote_replies",
            "reader_text",
            "sidebar_auto_hide",
            "sidebar_hidden",
            "space_next_unread",
            "subject_own_line",
            "theme",
            "theme_colors",
        ],
    ),
    (
        APP,
        &[
            "app_icon",
            "display",
            "list",
            "scrollbars",
            SHORTCUTS,
            "sidebar",
            "swipes",
            "tray",
        ],
    ),
];

/// What Settings calls each setting, and the start of what it calls its values where they are
/// a choice. One missing here is told by its name in the file.
const TITLES: &[(&str, &str, &str)] = &[
    ("preferences.attachments_above", "settings-attachments", ""),
    ("preferences.badge_count", "settings-badge-counts", ""),
    ("preferences.check_every", "settings-check-every", ""),
    (
        "preferences.compose_in_window",
        "settings-compose-in-window",
        "",
    ),
    ("preferences.dark_emails", "settings-dark-emails", ""),
    ("preferences.dock_badge", "settings-badge", ""),
    (
        "preferences.done_after_answer",
        "settings-done-after-answer",
        "",
    ),
    ("preferences.language", "settings-language", ""),
    ("preferences.mark_read", "settings-mark-read", ""),
    ("preferences.newest_first", "settings-newest-first", ""),
    ("preferences.original_view", "settings-original", ""),
    ("preferences.quote_replies", "settings-quote", ""),
    ("preferences.reader_text", "settings-text-size", ""),
    (
        "preferences.space_next_unread",
        "settings-space-next-unread",
        "",
    ),
    (
        "preferences.subject_own_line",
        "settings-subject-own-line",
        "",
    ),
    ("preferences.theme", "settings-theme", "settings-theme-"),
    (
        "preferences.theme_colors",
        "settings-colors",
        "settings-colors-",
    ),
    ("app.app_icon", "settings-app-icon", ""),
    (
        "app.display.contrast",
        "settings-contrast",
        "settings-contrast-",
    ),
    (
        "app.display.follow_text_size",
        "settings-follow-text-size",
        "",
    ),
    ("app.display.interface_size", "settings-interface-size", ""),
    ("app.list.account_colors", "settings-account-colors", ""),
    ("app.list.deduplicate_mail", "settings-deduplicate-mail", ""),
    ("app.list.density", "settings-density", "settings-density-"),
    ("app.list.group_by_sender", "settings-group-by-sender", ""),
    ("app.list.hide_row_notes", "settings-row-notes", ""),
    ("app.list.keep_read", "settings-keep-read", ""),
    ("app.list.landing", "settings-landing", "settings-landing-"),
    ("app.list.no_split", "settings-pane-no-split", ""),
    (
        "app.list.separation",
        "settings-separation",
        "settings-separation-",
    ),
    ("app.list.starred_first", "settings-inbox-starred-first", ""),
    ("app.list.two_line_preview", "settings-two-line-preview", ""),
    ("app.list.unread_stand_out", "settings-unread-stand-out", ""),
    (
        "app.list.zero",
        "settings-inbox-zero",
        "settings-inbox-zero-",
    ),
    ("app.scrollbars.shown", "settings-scrollbars", ""),
    ("app.sidebar.hidden_row", "settings-sidebar-hidden-row", ""),
    (
        "app.sidebar.show_space_switcher",
        "settings-spaces-switcher",
        "",
    ),
    ("app.sidebar.titles_in_view", "settings-sidebar-titles", ""),
    ("app.swipes.left", "settings-swipe-left", "actions-swipe-"),
    (
        "app.swipes.left_full",
        "settings-swipe-left-full",
        "actions-swipe-",
    ),
    ("app.swipes.mouse", "settings-swipe-mouse", ""),
    ("app.swipes.right", "settings-swipe-right", "actions-swipe-"),
];

/// Those whose switch in Settings says the opposite.
const OPPOSITE: [&str; 1] = ["app.list.hide_row_notes"];

/// What Settings offers, so mail servers are asked no more often.
const CHECK_EVERY: [Option<u64>; 4] = [Some(10), Some(30), Some(60), Some(300)];

/// The most changes at once, and characters in a value: the user is shown all of it.
const MOST_CHANGES: usize = 40;
const MOST_CHARS: usize = 300;

/// The parts of the settings file `all` that assistants may read and ask to change.
fn offered(all: &Value) -> Value {
    let part = |(part, names): (&str, &[&str])| {
        let settings: Map<String, Value> = names
            .iter()
            .filter_map(|name| Some((name.to_string(), all.get(part)?.get(name)?.clone())))
            .collect();
        (part.to_string(), Value::Object(settings))
    };
    Value::Object(OFFERED.into_iter().map(part).collect())
}

/// What in `change` is not for an assistant to change, or not there.
fn out_of_reach(change: &Value) -> Option<String> {
    let Some(parts) = change.as_object() else {
        return Some("give an object, like read_settings_json's".into());
    };
    for (part, settings) in parts {
        let Some((_, names)) = OFFERED.iter().find(|(offered, _)| offered == part) else {
            return Some(format!("{part} is not one of: {PREFERENCES}, {APP}"));
        };
        let Some(settings) = settings.as_object() else {
            return Some(format!("{part} is an object of settings"));
        };
        if let Some(name) = settings.keys().find(|name| !names.contains(&name.as_str())) {
            return Some(format!(
                "{part}.{name} is not a setting assistants may change (read_settings_json has them)"
            ));
        }
    }
    None
}

/// Puts `change` in `into`, an object setting by setting.
fn merge(into: &mut Value, change: &Value) {
    let Some(change) = change.as_object() else {
        into.clone_from(change);
        return;
    };
    if !into.is_object() {
        *into = Value::Object(Map::new());
    }
    let Some(into) = into.as_object_mut() else {
        return;
    };
    for (name, value) in change {
        merge(into.entry(name).or_insert(Value::Null), value);
    }
}

/// The shortcuts with those `asked` for in them: null has Nimbra's own keys again.
fn with_shortcuts(asked: Value) -> Result<Value, String> {
    let asked: BTreeMap<String, Option<Vec<String>>> = serde_json::from_value(asked)
        .map_err(|_| "app.shortcuts gives each action a list of keys, or null")?;
    let mut next = crate::shortcuts::current();
    for (id, keys) in &asked {
        next = crate::shortcuts::asked(&next, id, keys.as_deref(), &crate::fixed_keys())?;
    }
    Ok(serde_json::json!(next))
}

/// What differs from `before` to `after`, one setting at a time.
fn differences(before: &Value, after: &Value, at: &mut Vec<String>, into: &mut Vec<SettingChange>) {
    if before == after {
        return;
    }
    let (Some(was), Some(is)) = (before.as_object(), after.as_object()) else {
        into.push(SettingChange {
            at: at.clone(),
            from: before.clone(),
            to: after.clone(),
        });
        return;
    };
    let gone = was.keys().filter(|name| !is.contains_key(*name));
    for name in is.keys().chain(gone) {
        at.push(name.clone());
        let side = |of: &Map<String, Value>| of.get(name).cloned().unwrap_or_default();
        differences(&side(was), &side(is), at, into);
        at.pop();
    }
}

/// The setting at `at`: null with none.
fn found<'a>(settings: &'a Value, at: &[String]) -> &'a Value {
    at.iter()
        .try_fold(settings, |here, name| here.get(name))
        .unwrap_or(&Value::Null)
}

/// Puts `change` in `settings`.
fn put(settings: &mut Value, change: &SettingChange) {
    let Some((name, parts)) = change.at.split_last() else {
        return;
    };
    let within = parts
        .iter()
        .try_fold(settings, |here, name| here.get_mut(name))
        .and_then(Value::as_object_mut);
    let Some(within) = within else {
        return;
    };
    if change.to.is_null() && change.shortcut().is_some() {
        within.remove(name);
    } else {
        within.insert(name.clone(), change.to.clone());
    }
}

/// Whether the user could not see all of a value they are asked about.
fn hides(value: &Value) -> bool {
    let words = value.to_string();
    words.chars().count() > MOST_CHARS || crate::mcp::text::clean(&words) != words
}

impl Nimbra {
    /// The settings as they are, and what `change` would change in them once read as the app
    /// reads them: `Err` says what can't be.
    fn settings_for_assistant(&self, change: Option<&Value>) -> Result<SettingsNow, String> {
        const BUSY: &str = "Nimbra can't read its settings right now: try again in a moment";
        let mine = self.settings_as_file().ok_or(BUSY)?;
        let settings = offered(&mine);
        let Some(change) = change else {
            return Ok(SettingsNow {
                settings,
                shortcuts: crate::shortcuts::all_keys(),
                changes: Vec::new(),
            });
        };
        if let Some(why) = out_of_reach(change) {
            return Err(why);
        }
        let (mut change, mut wanted) = (change.clone(), mine.clone());
        if let Some(asked) = change
            .get_mut(APP)
            .and_then(Value::as_object_mut)
            .and_then(|app| app.remove(SHORTCUTS))
        {
            wanted[APP][SHORTCUTS] = with_shortcuts(asked)?;
        }
        merge(&mut wanted, &change);
        let mut changes = Vec::new();
        differences(&mine, &wanted, &mut Vec::new(), &mut changes);
        if changes.len() > MOST_CHANGES {
            return Err(format!("change at most {MOST_CHANGES} settings at once"));
        }
        let every = &wanted[PREFERENCES]["check_every"];
        if every != &mine[PREFERENCES]["check_every"] && !CHECK_EVERY.contains(&every.as_u64()) {
            return Err("preferences.check_every is 10, 30, 60 or 300 seconds".into());
        }
        let kept = Backup::read(wanted.to_string().as_bytes())
            .ok()
            .and_then(|backup| self.settings_file_with(&backup))
            .ok_or(BUSY)?;
        for change in &changes {
            let at = change.at.join(".");
            if hides(&change.to) || crate::mcp::text::clean(&at) != at {
                return Err(format!(
                    "{at} is too long to show the user, or has hidden characters"
                ));
            }
            if found(&kept, &change.at) != &change.to {
                return Err(format!(
                    "{at} can't be {}: it is {} now",
                    change.to, change.from
                ));
            }
        }
        Ok(SettingsNow {
            settings,
            shortcuts: crate::shortcuts::all_keys(),
            changes,
        })
    }

    /// Tells an assistant the settings, or what a change of them comes to: nothing is changed
    /// before the user is asked (`Setup::Settings`).
    pub(super) fn tell_settings_to_assistant(&self, asked: SettingsAsked) {
        let told = self.settings_for_assistant(asked.change.as_ref());
        let _ = asked.answer.send(told);
    }

    /// The user's yes: in effect as an edited settings file is, and in that file if there is
    /// one.
    pub(super) fn change_settings_for_assistant(
        &mut self,
        changes: &[SettingChange],
        cx: &mut Context<Self>,
    ) {
        let Some(mut wanted) = self.settings_as_file() else {
            return;
        };
        for change in changes {
            put(&mut wanted, change);
        }
        if let Ok(backup) = Backup::read(wanted.to_string().as_bytes()) {
            self.import_backup(&backup, cx);
            self.write_settings_file(false, cx);
        }
    }
}

impl SettingChange {
    /// The action it is the shortcut of.
    fn shortcut(&self) -> Option<&'static crate::shortcuts::Shortcut> {
        match &self.at[..] {
            [_, part, id] if part == SHORTCUTS => crate::shortcuts::find(id),
            _ => None,
        }
    }

    /// The setting as the user is told of it: a shortcut by what it does, another as Settings
    /// calls it.
    pub(super) fn name(&self) -> SharedString {
        if let Some(shortcut) = self.shortcut() {
            return t!("app-assistant-settings-shortcut", action = shortcut.name());
        }
        match self.titles() {
            // One of two choices in Settings, a switch in the file.
            Some((_, title @ "settings-pane-no-split", _)) => format!(
                "{} › {}",
                t!("settings-reading-pane"),
                crate::i18n::lookup(title, None)
            )
            .into(),
            Some((_, title, _)) => crate::i18n::lookup(title, None),
            None => self.at[1..].join(" › ").replace('_', " ").into(),
        }
    }

    fn titles(&self) -> Option<&'static (&'static str, &'static str, &'static str)> {
        let at = self.at.join(".");
        TITLES.iter().find(|(path, ..)| *path == at)
    }

    /// One of its values, as Settings says it.
    fn value(&self, value: &Value) -> String {
        if let Some(shortcut) = self.shortcut() {
            let own = serde_json::from_value(value.clone()).unwrap_or_default();
            return or_none(crate::shortcuts::shown_keys(shortcut, own));
        }
        let Some((path, _, choices)) = self.titles() else {
            return value_words(value);
        };
        let said = match (*path, value) {
            ("preferences.attachments_above", Value::Bool(true)) => {
                t!("settings-attachments-above")
            }
            ("preferences.attachments_above", Value::Bool(false)) => {
                t!("settings-attachments-below")
            }
            ("preferences.badge_count", Value::String(which)) => match which.as_str() {
                "inbox" => t!("settings-notify-inbox"),
                _ => t!("settings-notify-all-folders"),
            },
            ("preferences.check_every", every) => match every.as_u64().unwrap_or_default() {
                seconds @ 0..60 => t!("settings-seconds", n = seconds),
                seconds => t!("settings-minutes", n = seconds / 60),
            },
            ("preferences.language", Value::Null) => t!("settings-language-system"),
            ("preferences.mark_read", Value::String(when)) => match when.as_str() {
                "open" => t!("settings-mark-read-opened"),
                "delay" => t!("settings-mark-read-after", n = 2),
                _ => t!("settings-mark-read-manually"),
            },
            ("preferences.reader_text", size) => serde_json::from_value(size.clone())
                .map(text_size::size_name)
                .unwrap_or_default(),
            (path, Value::Bool(on)) if OPPOSITE.contains(&path) => {
                return value_words(&Value::Bool(!on));
            }
            (_, Value::String(choice)) if !choices.is_empty() => {
                crate::i18n::lookup(&format!("{choices}{choice}"), None)
            }
            _ => return value_words(value),
        };
        said.to_string()
    }

    /// Its value now, then the one it would have.
    pub(super) fn values(&self) -> SharedString {
        t!(
            "app-assistant-settings-change",
            from = self.value(&self.from),
            to = self.value(&self.to)
        )
    }
}

fn or_none(words: String) -> String {
    if words.is_empty() {
        t!("app-assistant-settings-none").to_string()
    } else {
        words
    }
}

fn value_words(value: &Value) -> String {
    match value {
        Value::Null => or_none(String::new()),
        Value::Bool(true) => t!("app-assistant-setting-on").to_string(),
        Value::Bool(false) => t!("app-assistant-setting-off").to_string(),
        Value::String(words) => or_none(words.replace('_', " ")),
        Value::Array(list) => {
            let words: Vec<String> = list.iter().map(value_words).collect();
            or_none(words.join(", "))
        }
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::super::app_tests::{OneApp, launched_with};
    use super::*;
    use crate::list_look::Density;
    use nimbra_core::settings::ThemeChoice;
    use serde_json::json;

    fn launched(
        app: &mut gpui::TestAppContext,
    ) -> (OneApp, Entity<Nimbra>, &mut gpui::VisualTestContext) {
        let fake = nimbra_core::testing::Fake::new("me@example.com");
        let (one, _ids, nimbra, cx) = launched_with(app, &[fake]);
        (one, nimbra, cx)
    }

    #[test]
    fn it_is_told_what_it_may_change_and_no_more() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched(&mut app);
        let told = nimbra
            .read_with(cx, |n, _| n.settings_for_assistant(None))
            .unwrap();
        for (part, names) in OFFERED {
            for name in names {
                assert!(told.settings[part].get(name).is_some(), "{part}.{name}");
            }
        }
        for guard in [
            "load_images",
            "images_from",
            "undo_send",
            "attachment_reminder",
            "notifications",
            "auto_update",
        ] {
            assert!(told.settings[PREFERENCES].get(guard).is_none(), "{guard}");
        }
        for own in ["ai", "saving", "quick_actions", "smart_mailboxes"] {
            assert!(told.settings[APP].get(own).is_none(), "{own}");
        }
    }

    #[test]
    fn what_it_changes_is_in_effect_and_the_rest_stays() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched(&mut app);
        nimbra.update(cx, |n, cx| {
            n.set_theme(ThemeChoice::Light, cx);
            let (undo, notes) = (n.settings.undo_send, n.look.hide_row_notes);
            let change = json!({
                "preferences": {"theme": "dark", "newest_first": n.settings.newest_first},
                "app": {"list": {"density": "compact"}, "shortcuts": {"mark-done": ["shift-o", "y"]}},
            });
            let told = n.settings_for_assistant(Some(&change)).unwrap();
            let at: Vec<String> = told.changes.iter().map(|c| c.at.join(".")).collect();
            let expected = [
                "preferences.theme",
                "app.list.density",
                "app.shortcuts.mark-done",
            ];
            assert_eq!(at, expected, "what is so already is no change");
            assert_eq!(n.settings.theme, ThemeChoice::Light, "only told so far");
            assert_eq!(told.changes[1].name(), "Density");
            assert_eq!(told.changes[1].values(), "Default → Compact");
            assert!(told.changes[2].name().starts_with("Shortcut: "));
            // ⇧O on a Mac, Shift+O elsewhere.
            assert!(told.changes[2].values().ends_with("O Y"));
            n.change_settings_for_assistant(&told.changes, cx);
            assert_eq!(n.settings.theme, ThemeChoice::Dark);
            assert_eq!(n.look.density, Density::Compact);
            assert_eq!(crate::shortcuts::current()["mark-done"], ["shift-o", "y"]);
            assert_eq!(n.settings.undo_send, undo);
            assert_eq!(n.look.hide_row_notes, notes);
            assert_eq!(n.settings.accounts.len(), 1);
            // And a shortcut goes back to Nimbra's own.
            let back = json!({"app": {"shortcuts": {"mark-done": null}}});
            let told = n.settings_for_assistant(Some(&back)).unwrap();
            n.change_settings_for_assistant(&told.changes, cx);
            assert!(!crate::shortcuts::current().contains_key("mark-done"));
        });
    }

    #[test]
    fn a_setting_is_told_as_settings_says_it() {
        use crate::i18n::{Language, lookup_in};
        let told = |at: &str, from: Value, to: Value| {
            let at = at.split('.').map(str::to_string).collect();
            let change = SettingChange { at, from, to };
            format!("{}: {}", change.name(), change.values())
        };
        let mark = told("preferences.mark_read", json!("open"), json!("never"));
        assert_eq!(mark, "Mark as read: When opened → Manually");
        let notes = told("app.list.hide_row_notes", json!(false), json!(true));
        assert_eq!(notes, "Show notes in list view: On → Off");
        let pane = told("app.list.no_split", json!(false), json!(true));
        assert_eq!(pane, "Reading Pane › No split: Off → On");
        let badge = told(
            "preferences.badge_count",
            json!("inbox"),
            json!("allfolders"),
        );
        assert_eq!(badge, "Badge counts: Inbox → All folders");
        let check = told("preferences.check_every", json!(30), json!(300));
        assert_eq!(check, "Check for new mail: 30 s → 5 min");
        // Each is a setting it may change, with words for its values now.
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched(&mut app);
        let now = nimbra
            .read_with(cx, |n, _| n.settings_for_assistant(None))
            .unwrap();
        for (path, title, choices) in TITLES {
            assert!(lookup_in(Language::English, title).is_some(), "{title}");
            let at: Vec<String> = path.split('.').map(str::to_string).collect();
            let value = found(&now.settings, &at);
            if !choices.is_empty() {
                let said = format!("{choices}{}", value.as_str().unwrap());
                assert!(lookup_in(Language::English, &said).is_some(), "{said}");
            } else if *path != "preferences.language" {
                assert!(!value.is_null(), "{path}");
            }
        }
    }

    #[test]
    fn a_key_taken_from_another_action_is_shown_too() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched(&mut app);
        nimbra.read_with(cx, |n, _| {
            let change = json!({"app": {"shortcuts": {"mark-done": ["r"]}}});
            let told = n.settings_for_assistant(Some(&change)).unwrap();
            let names: Vec<_> = told.changes.iter().map(|c| c.at[2].as_str()).collect();
            assert_eq!(names, ["mark-done", "reply"]);
            assert!(told.changes[1].values().starts_with('R'));
        });
    }

    #[test]
    fn what_it_may_not_or_cannot_change_is_refused_before_the_user_is_asked() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched(&mut app);
        let refused = |change: Value, cx: &mut gpui::VisualTestContext| {
            nimbra
                .read_with(cx, |n, _| n.settings_for_assistant(Some(&change)))
                .err()
                .unwrap_or_else(|| panic!("{change} was taken"))
        };
        for (change, named) in [
            (json!([]), "object"),
            (json!({"accounts": []}), "accounts"),
            (
                json!({"preferences": {"load_images": true}}),
                "preferences.load_images",
            ),
            (
                json!({"preferences": {"undo_send": 0}}),
                "preferences.undo_send",
            ),
            (json!({"app": {"ai": {}}}), "app.ai"),
            (json!({"preferences": {"theme": "pink"}}), "pink"),
            (json!({"preferences": {"theme": null}}), "null"),
            (
                json!({"preferences": {"check_every": 1}}),
                "preferences.check_every",
            ),
            (
                json!({"app": {"list": {"density": "tiny"}}}),
                "app.list.density",
            ),
            (json!({"app": {"list": {"nothing": 1}}}), "app.list.nothing"),
            (
                json!({"app": {"shortcuts": {"nothing": ["y"]}}}),
                "no action nothing",
            ),
            // Always for quitting.
            (
                json!({"app": {"shortcuts": {"mark-done": ["cmd-q"]}}}),
                "-q is always",
            ),
            (json!({"app": {"shortcuts": {"mark-done": "y"}}}), "list"),
            (json!({"preferences": {"check_every": 1}}), "10, 30, 60"),
            (
                json!({"preferences": {"sidebar_hidden": ["a\u{200B}b"]}}),
                "hidden characters",
            ),
        ] {
            let why = refused(change, cx);
            assert!(why.contains(named), "{why}");
        }
    }

    #[test]
    fn it_is_asked_about_all_together_and_written_in_the_settings_file() {
        use crate::integration::Event;
        use crate::mcp::{Setup, SetupAsked};
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched(&mut app);
        nimbra.update(cx, |n, cx| n.set_theme(ThemeChoice::Light, cx));
        let change = json!({
            "preferences": {"theme": "dark"},
            "app": {"list": {"density": "compact"}},
        });
        let changes = nimbra
            .read_with(cx, |n, _| n.settings_for_assistant(Some(&change)))
            .unwrap()
            .changes;
        let ask = || {
            let (answer, answered) = futures::channel::oneshot::channel();
            let asked = SetupAsked {
                client: "claude".into(),
                what: Setup::Settings(changes.clone()),
                until: std::time::Instant::now() + crate::mcp::SEND_WAIT,
                answer,
            };
            (Event::McpSetup(Box::new(asked)), answered)
        };
        let (asked, mut answered) = ask();
        nimbra.update(cx, |n, cx| n.on_system_event(asked, cx));
        crate::app::a11y_tests::screen_reader_on(cx);
        crate::app::a11y_tests::redraw(cx);
        let tree = crate::app::a11y_tests::A11yTree::of(cx);
        tree.expect("AlertDialog", "Let Claude change 2 settings?");
        nimbra.update(cx, |n, _| n.confirm = None);
        assert!(answered.try_recv().is_err());
        nimbra.read_with(cx, |n, _| assert_eq!(n.settings.theme, ThemeChoice::Light));

        let (asked, mut answered) = ask();
        nimbra.update(cx, |n, cx| {
            n.on_system_event(asked, cx);
            n.confirm_yes(cx);
            assert_eq!(n.settings.theme, ThemeChoice::Dark);
            assert_eq!(n.look.density, Density::Compact);
        });
        assert_eq!(answered.try_recv(), Ok(Some(true)));
    }
}
