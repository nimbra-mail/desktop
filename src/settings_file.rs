//! The settings as a file someone edits (Settings › General › Backup): `preferences.json`,
//! beside the app's own files, once they ask for it. It holds what a backup does
//! (`settings_backup`) but for what is an account's or says who writes to them: no account,
//! Space, template, note or colour rule. Someone who keeps their configuration files
//! together can put a link in its place.
//!
//! What it says is put in effect as a backup is, with the same checks: when Nimbra opens,
//! and when a window of its comes to the front, back from the editor. What changes in
//! Settings is written to it when that window is left, and on quitting. A file that can't be
//! read as JSON is said, and left as it is until it can.

use super::*;
use nimbra_core::backup::{self, Backup};
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

/// The file as this app last knew it.
#[derive(Default)]
pub(super) struct SettingsFile {
    /// `None` with no file, or one that can't be read, which nothing is written to.
    known: Option<Known>,
    /// The last bytes that could not be read, said once.
    broken: Option<Vec<u8>>,
}

struct Known {
    /// What it holds, as it is and as read.
    bytes: Vec<u8>,
    said: Value,
    /// The settings once it was in effect: what differs from them since goes in the file.
    settings: Value,
}

/// The parts of a backup that are an account's, which the file never holds.
const LEFT_OUT: [&str; 3] = ["accounts", "spaces", "templates"];

pub(super) fn path() -> Option<PathBuf> {
    crate::window_frame::kept()
        .then(|| crate::folders::data_file("preferences.json"))
        .flatten()
}

/// Blocking: call it off the main thread, but to quit. Through a link, to what it is of.
fn write(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let real = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    crate::folders::write_whole(&real, bytes)
}

fn text(settings: &Value) -> Vec<u8> {
    let mut bytes = serde_json::to_vec_pretty(settings).unwrap_or_default();
    bytes.push(b'\n');
    bytes
}

/// The settings that are a list of names each with its own: the file's in place of all.
const WHOLE: [&str; 1] = ["shortcuts"];

/// Puts in `mine` what `file` says, one setting at a time: one it does not have stays.
fn take_in(mine: &mut Value, file: &Value) {
    let (Some(into), Some(from)) = (mine.as_object_mut(), file.as_object()) else {
        mine.clone_from(file);
        return;
    };
    for (name, value) in from {
        match into.get_mut(name) {
            Some(setting) if value.is_object() && !WHOLE.contains(&name.as_str()) => {
                take_in(setting, value);
            }
            _ => drop(into.insert(name.clone(), value.clone())),
        }
    }
}

/// Puts in `file` what changed from `before` to `now`, and leaves the rest as written.
fn put_changes(file: &mut Value, before: &Value, now: &Value) {
    let (Some(before), Some(now)) = (before.as_object(), now.as_object()) else {
        file.clone_from(now);
        return;
    };
    if !file.is_object() {
        *file = Value::Object(Map::new());
    }
    let Some(file) = file.as_object_mut() else {
        return;
    };
    for (name, value) in now {
        match before.get(name) {
            Some(was) if was == value => {}
            Some(was) => put_changes(file.entry(name).or_insert(Value::Null), was, value),
            None => drop(file.insert(name.clone(), value.clone())),
        }
    }
    for name in before.keys().filter(|name| !now.contains_key(*name)) {
        file.remove(name);
    }
}

fn without_accounts(bytes: &[u8]) -> Option<Value> {
    let mut all: Map<String, Value> = serde_json::from_slice(bytes).ok()?;
    for part in LEFT_OUT {
        all.remove(part);
    }
    Some(Value::Object(all))
}

impl Nimbra {
    /// The settings as the file has them.
    pub(super) fn settings_as_file(&self) -> Option<Value> {
        without_accounts(&self.preferences_file().ok()?)
    }

    /// The settings as the file would have them with `backup` in place.
    pub(super) fn settings_file_with(&self, backup: &Backup) -> Option<Value> {
        without_accounts(&self.preferences_file_with(backup).ok()?)
    }

    /// Reads the file if it is there, and puts what changed in it in effect.
    pub(super) fn read_settings_file(&mut self, cx: &mut Context<Self>) {
        // Most people have none: nothing is started for them.
        let Some(path) = path().filter(|path| path.exists()) else {
            self.settings_file = SettingsFile::default();
            return;
        };
        cx.spawn(async move |this, cx| {
            let read = cx
                .background_executor()
                .spawn(async move {
                    let size = std::fs::metadata(&path).ok()?.len();
                    (size <= backup::MAX_BYTES as u64)
                        .then(|| std::fs::read(&path).ok())
                        .flatten()
                })
                .await;
            this.update(cx, |this, cx| this.take_settings_file(read, cx))
                .ok();
        })
        .detach();
    }

    fn take_settings_file(&mut self, read: Option<Vec<u8>>, cx: &mut Context<Self>) {
        let Some(bytes) = read else {
            self.settings_file = SettingsFile::default();
            return;
        };
        let known = self.settings_file.known.as_ref().map(|known| &known.bytes);
        if known == Some(&bytes) || self.settings_file.broken.as_ref() == Some(&bytes) {
            return;
        }
        let file = match serde_json::from_slice::<Value>(&bytes) {
            Ok(file) if file.is_object() => file,
            other => {
                let why = other.err().map_or_else(
                    || t!("settings-file-not-an-object").to_string(),
                    |error| error.to_string(),
                );
                self.settings_file.known = None;
                self.settings_file.broken = Some(bytes);
                self.say_failure(t!("settings-file-not-read", error = why));
                cx.notify();
                return;
            }
        };
        let Some(mine) = self.settings_as_file() else {
            return;
        };
        let mut wanted = mine.clone();
        for part in ["preferences", "app"] {
            if let (Some(into), Some(from)) = (wanted.get_mut(part), file.get(part)) {
                take_in(into, from);
            }
        }
        if wanted != mine
            && let Ok(backup) = Backup::read(&text(&wanted))
        {
            self.import_backup(&backup, cx);
        }
        self.knows_settings_file(bytes, file);
    }

    /// The file holds `bytes`, which say `said`, and that is in effect.
    fn knows_settings_file(&mut self, bytes: Vec<u8>, said: Value) {
        self.settings_file = SettingsFile {
            known: self.settings_as_file().map(|settings| Known {
                bytes,
                said,
                settings,
            }),
            broken: None,
        };
    }

    /// The file as it is, and with what changed in Settings since: `None` with no file, or
    /// nothing new.
    fn settings_file_due(&mut self) -> Option<(Vec<u8>, Vec<u8>)> {
        let known = self.settings_file.known.as_ref()?;
        let mine = self.settings_as_file()?;
        if mine == known.settings {
            return None;
        }
        let mut said = known.said.clone();
        put_changes(&mut said, &known.settings, &mine);
        let (before, now) = (known.bytes.clone(), text(&said));
        self.knows_settings_file(now.clone(), said);
        Some((before, now))
    }

    /// Writes to the file what changed in Settings.
    pub(super) fn write_settings_file(&mut self, quitting: bool, cx: &mut Context<Self>) {
        let (Some(path), Some((before, now))) = (path(), self.settings_file_due()) else {
            return;
        };
        let write = move || {
            // Edited since it was read: that is read next, and wins.
            if std::fs::read(&path).is_ok_and(|there| there == before)
                && write(&path, &now).is_err()
            {
                eprintln!("nimbra: could not save the settings file");
            }
        };
        if quitting {
            write();
        } else {
            cx.background_spawn(async move { write() }).detach();
        }
    }

    /// Settings › General: opens the file in the editor the system has for it, made first
    /// when there is none.
    pub(super) fn open_settings_file(&mut self, cx: &mut Context<Self>) {
        let (Some(path), Some(mine)) = (path(), self.settings_as_file()) else {
            return;
        };
        let now = text(&mine);
        cx.spawn(async move |this, cx| {
            let made = cx
                .background_executor()
                .spawn({
                    let (path, now) = (path.clone(), now.clone());
                    async move {
                        match path.exists() {
                            true => Ok(false),
                            false => write(&path, &now).map(|()| true),
                        }
                    }
                })
                .await;
            this.update(cx, |this, cx| {
                match made {
                    Ok(made) => {
                        if made {
                            this.knows_settings_file(now, mine);
                        }
                        cx.open_with_system(&path);
                    }
                    Err(error) => {
                        this.say_failure(t!("settings-file-not-made", error = error.to_string()))
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::super::app_tests::{OneApp, launched_with};
    use super::*;

    fn launched(
        app: &mut gpui::TestAppContext,
    ) -> (OneApp, Entity<Nimbra>, &mut gpui::VisualTestContext) {
        let fake = nimbra_core::testing::Fake::new("me@example.com");
        let (one, _ids, nimbra, cx) = launched_with(app, &[fake]);
        (one, nimbra, cx)
    }

    #[test]
    fn it_holds_the_settings_and_nothing_of_the_accounts() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched(&mut app);
        let file = nimbra.read_with(cx, |n, _| n.settings_as_file()).unwrap();
        assert!(file["preferences"]["undo_send"].is_number());
        assert_eq!(file["app"]["list"]["density"], "default");
        for part in LEFT_OUT {
            assert!(file.get(part).is_none(), "{part}");
        }
        for part in ["notes", "color_rules"] {
            assert!(file["app"].get(part).is_none(), "{part}");
        }
        assert!(!file.to_string().contains("me@example.com"));
    }

    #[test]
    fn what_is_edited_is_put_in_effect_and_the_rest_stays() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched(&mut app);
        let (images, notes, accounts) = nimbra.update(cx, |n, _| {
            n.look.hide_row_notes = !n.look.hide_row_notes;
            let accounts = n.settings.accounts.len();
            (n.settings.load_images, n.look.hide_row_notes, accounts)
        });
        let edited = br#"{"preferences": {"undo_send": 20, "nothing": 1},
            "app": {"list": {"density": "compact"}}}"#;
        nimbra.update(cx, |n, cx| n.take_settings_file(Some(edited.to_vec()), cx));
        cx.run_until_parked();
        nimbra.update(cx, |n, _| {
            assert_eq!(n.settings.undo_send, 20);
            assert_eq!(n.look.density, crate::list_look::Density::Compact);
            assert_eq!(n.settings.load_images, images);
            assert_eq!(n.settings.accounts.len(), accounts);
            assert_eq!(
                n.look.hide_row_notes, notes,
                "in the same part, and not in the file"
            );
            // Not written over until something changes here.
            assert!(n.settings_file_due().is_none());
            n.settings.undo_send = 10;
            let (before, now) = n.settings_file_due().unwrap();
            assert_eq!(before, edited);
            let now: Value = serde_json::from_slice(&now).unwrap();
            assert_eq!(now["preferences"]["undo_send"], 10);
            // As it was written but for that: what it never held is not added.
            assert_eq!(now["preferences"]["nothing"], 1);
            assert_eq!(
                now["app"]["list"],
                serde_json::json!({"density": "compact"})
            );
            assert!(n.settings_file_due().is_none(), "written once");
        });
    }

    #[test]
    fn a_file_that_is_not_json_is_said_and_never_written_over() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched(&mut app);
        nimbra.update(cx, |n, cx| {
            let before = n.settings.undo_send;
            n.take_settings_file(Some(b"{\"preferences\": {".to_vec()), cx);
            assert!(n.notice.is_some());
            assert_eq!(n.settings.undo_send, before);
            n.settings.undo_send = 7;
            assert!(n.settings_file_due().is_none());
        });
    }

    #[cfg(unix)]
    #[test]
    fn a_link_in_its_place_stays_one() {
        let dir = std::env::temp_dir().join(format!("nsettings-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (real, link) = (dir.join("mine.json"), dir.join("preferences.json"));
        std::fs::write(&real, b"{}").unwrap();
        std::os::unix::fs::symlink(&real, &link).unwrap();
        write(&link, b"{\"a\":1}").unwrap();
        assert!(std::fs::symlink_metadata(&link).unwrap().is_symlink());
        assert_eq!(std::fs::read(&real).unwrap(), b"{\"a\":1}");
        std::fs::remove_dir_all(&dir).ok();
    }
}
