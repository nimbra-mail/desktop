//! The Settings window, driven as a user does from the keyboard (`settings_keys`): opened
//! with ⌘, from the app, its sections stepped through, its controls focused and pressed.

use super::*;
use crate::app::app_tests::{launched_with, sent, server_with, undo_time, wait, write_new};
use gpui::{VisualTestContext, WindowHandle};

/// ⌘, in the app's window: the Settings window.
fn open_settings(
    nimbra: &Entity<Nimbra>,
    cx: &mut VisualTestContext,
) -> WindowHandle<SettingsWindow> {
    cx.simulate_keystrokes("cmd-,");
    cx.run_until_parked();
    nimbra
        .read_with(cx, |nimbra, _| nimbra.settings_window)
        .expect("the Settings window opens")
}

/// Keys pressed in the Settings window.
fn keys(settings: WindowHandle<SettingsWindow>, cx: &mut VisualTestContext, keys: &str) {
    cx.cx.simulate_keystrokes(settings.into(), keys);
    cx.run_until_parked();
}

/// The section shown.
fn section(settings: WindowHandle<SettingsWindow>, cx: &mut VisualTestContext) -> SharedString {
    settings
        .read_with(cx, |settings, _| settings.tab.label())
        .expect("the Settings window is open")
}

/// The control `id` focused, as Tab would leave it, then `key` pressed and let go. GPUI
/// presses a focused control as Return or Space comes back up, and test keystrokes only
/// go down.
fn press(
    settings: WindowHandle<SettingsWindow>,
    cx: &mut VisualTestContext,
    id: &'static str,
    key: &'static str,
) {
    settings
        .update(cx, |settings, window, cx| {
            let focus = settings.stops.handle(id, cx);
            window.focus(&focus, cx);
        })
        .expect("the Settings window is open");
    cx.run_until_parked();
    keys(settings, cx, key);
    let up = gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse(key).expect("a key"),
    };
    cx.cx
        .update_window(settings.into(), |_, window, cx| {
            window.dispatch_event(gpui::PlatformInput::KeyUp(up), cx);
        })
        .expect("the Settings window is open");
    cx.run_until_parked();
}

/// The settings saved on disk.
fn saved() -> crate::settings::Settings {
    crate::settings::flush();
    crate::settings::load()
}

#[test]
fn every_section_opens_in_turn() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    let mut seen = vec![section(settings, cx)];
    // The next page's key on each system (`settings_keys.rs`).
    let next = if cfg!(target_os = "macos") {
        "cmd-]"
    } else {
        "ctrl-tab"
    };
    for _ in 1..Tab::ALL.len() {
        keys(settings, cx, next);
        seen.push(section(settings, cx));
    }
    let all: Vec<SharedString> = Tab::ALL.iter().map(|tab| tab.label()).collect();
    assert_eq!(seen, all);
}

#[test]
fn a_choice_moved_with_the_arrow_keys_is_saved() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let every = |cx: &mut VisualTestContext| nimbra.read_with(cx, |n, _| n.settings.check_every);
    assert_eq!(every(cx), 30);
    let settings = open_settings(&nimbra, cx);
    // General › Check for new mail every: from 30 seconds to the next option, a minute.
    press(settings, cx, "every", "right");
    assert_eq!((every(cx), saved().check_every), (60, 60));
}

#[test]
fn with_the_attachment_reminder_off_a_message_that_mentions_one_is_sent() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    let settings = open_settings(&nimbra, cx);
    // Composing › Remind me of attachments: off, with Space.
    keys(settings, cx, "cmd-5");
    assert_eq!(section(settings, cx), Tab::Composing.label());
    press(settings, cx, "attachment-reminder", "space");
    let on = nimbra.read_with(cx, |nimbra, _| nimbra.settings.attachment_reminder);
    assert_eq!((on, saved().attachment_reminder), (false, false));
    // Back in the app's window, a message that says it has a file, without one.
    cx.update(|window, _| window.activate_window());
    write_new(cx, "mira@example.com", "Lunch", "The menu is attached");
    cx.simulate_keystrokes("cmd-enter");
    cx.run_until_parked();
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo);
    assert_eq!(
        sent(&work),
        [(
            "mira@example.com".to_string(),
            "Lunch".to_string(),
            "The menu is attached".to_string()
        )]
    );
}

/// What Settings › General › Backup says under its buttons.
fn backup_note(
    settings: WindowHandle<SettingsWindow>,
    cx: &mut VisualTestContext,
) -> Option<String> {
    settings
        .read_with(cx, |settings, _| {
            settings.backup_note.as_ref().map(|n| n.to_string())
        })
        .expect("the Settings window is open")
}

#[test]
fn a_backup_exported_and_imported_brings_the_settings_back() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let every = |cx: &mut VisualTestContext| nimbra.read_with(cx, |n, _| n.settings.check_every);
    let settings = open_settings(&nimbra, cx);
    let file = crate::folders::data()
        .expect("the tests' folder")
        .join(nimbra_core::backup::FILE_NAME);
    // Export…, saved where the Save dialog says.
    press(settings, cx, "backup-export", "space");
    let saved_to = file.clone();
    cx.simulate_new_path_selection(move |_| Some(saved_to));
    cx.run_until_parked();
    assert!(file.exists());
    assert_eq!(
        backup_note(settings, cx),
        Some(
            t!(
                "settings-backup-saved",
                name = nimbra_core::backup::FILE_NAME
            )
            .to_string()
        )
    );
    // A setting changed since.
    press(settings, cx, "every", "right");
    assert_eq!(every(cx), 60);
    // Import…, the file picked in the Open dialog, and Return in "Replace your settings?".
    press(settings, cx, "backup-import", "space");
    let picked = file.clone();
    cx.simulate_path_prompt_response(move |_| Some(vec![picked]));
    cx.run_until_parked();
    let asked = settings
        .read_with(cx, |settings, _| settings.confirm_import.is_some())
        .expect("the Settings window is open");
    assert!(asked, "the import asks first");
    keys(settings, cx, "enter");
    assert_eq!((every(cx), saved().check_every), (30, 30));
    assert!(
        backup_note(settings, cx).is_some(),
        "it says what was imported"
    );
}

#[test]
fn a_key_typed_for_a_shortcut_works_in_the_app() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    // Shortcuts › Mark done: its keys pressed, then Y typed, which waits a moment for a
    // second key (G then I is one key) before it is taken.
    keys(settings, cx, "cmd-9");
    assert_eq!(section(settings, cx), Tab::Shortcuts.label());
    press(settings, cx, "sc-keys-mark-done", "space");
    keys(settings, cx, "y");
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(1));
    cx.run_until_parked();
    assert_eq!(
        crate::shortcuts::current().get("mark-done").cloned(),
        Some(vec!["y".to_string()])
    );
    // In the app's window, Y marks the open thread done, and E no longer does.
    cx.update(|window, _| window.activate_window());
    crate::app::app_tests::open_the_top(cx);
    let rows = |cx: &mut VisualTestContext| nimbra.read_with(cx, |n, _| n.visible().len());
    cx.simulate_keystrokes("e");
    cx.run_until_parked();
    assert_eq!(rows(cx), 1);
    cx.simulate_keystrokes("y");
    cx.run_until_parked();
    assert_eq!(rows(cx), 0);
}
