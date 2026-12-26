//! The desktop app's own notification preferences, kept in `notifications.json` in the data
//! folder (the shared settings are the engine's, `settings`).

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct NotificationPrefs {
    /// Copy a verification or sign-in code from a new mail's notification to the clipboard
    /// as soon as it arrives. Off unless turned on.
    pub auto_copy_codes: bool,
}

fn path() -> Option<std::path::PathBuf> {
    crate::folders::data_file("notifications.json")
}

/// The saved preferences; the defaults where none are saved (or the file is not understood).
pub fn load() -> NotificationPrefs {
    crate::window_frame::kept()
        .then(path)
        .flatten()
        .and_then(|path| std::fs::read(path).ok())
        .map(|bytes| parse(&bytes))
        .unwrap_or_default()
}

fn parse(bytes: &[u8]) -> NotificationPrefs {
    serde_json::from_slice(bytes).unwrap_or_default()
}

/// The preferences to save: the last change wins, whichever save finishes last.
static SAVING: crate::folders::Latest<NotificationPrefs> = crate::folders::Latest::new();

/// Saves them off the main thread, written whole or not at all.
pub fn save(prefs: NotificationPrefs) {
    let Some(path) = path().filter(|_| crate::window_frame::kept()) else {
        return;
    };
    SAVING.set(prefs);
    std::thread::spawn(move || {
        if SAVING.write(&path, serde_json::to_vec).is_err() {
            eprintln!("nimbra: could not save the notification preferences");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_copy_is_off_unless_turned_on() {
        assert!(!NotificationPrefs::default().auto_copy_codes);
        assert!(!parse(b"{}").auto_copy_codes);
        assert!(parse(br#"{"auto_copy_codes":true}"#).auto_copy_codes);
        assert!(!parse(b"not json").auto_copy_codes);
    }
}
