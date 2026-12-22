//! The Settings window as a screen reader is handed it (`a11y_tests`): its sections as
//! tabs, each page's title and groups as headings, and every control named by its row with
//! its state (a switch on or off, the option picked, a list's value, the text size).

use super::*;
use crate::app::a11y_tests::{A11yTree, out_of_view, press, redraw, screen_reader_on};
use crate::app::app_tests::{launched_with, server_with};
use gpui::{VisualTestContext, WindowHandle};

/// ⌘, in the app's window: the Settings window, a screen reader connected to it.
fn open_settings(
    nimbra: &Entity<Nimbra>,
    cx: &mut VisualTestContext,
) -> (WindowHandle<SettingsWindow>, VisualTestContext) {
    cx.simulate_keystrokes("secondary-,");
    cx.run_until_parked();
    let settings = nimbra
        .read_with(cx, |nimbra, _| nimbra.settings_window)
        .expect("the Settings window opens");
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    screen_reader_on(&mut scx);
    (settings, scx)
}

/// The section `tab` shown, and drawn again.
fn show(settings: WindowHandle<SettingsWindow>, scx: &mut VisualTestContext, tab: Tab) {
    settings
        .update(scx, |s, _, cx| s.show(tab, None, cx))
        .expect("the Settings window is open");
    redraw(scx);
}

#[test]
fn the_sections_are_tabs_and_each_page_has_its_title_as_a_heading() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let (settings, mut scx) = open_settings(&nimbra, cx);
    let tree = A11yTree::of(&mut scx);
    let list = tree.expect("TabList", &t!("settings-sections-a11y"));
    let tabs = tree.children(&list);
    assert_eq!(tabs.len(), Tab::DRAWN.len(), "{}", tree.dump());
    assert!(tabs.iter().all(|tab| tab.role() == "Tab"));
    let general = tree.expect("Tab", &Tab::General.label());
    assert_eq!(general.selected(), Some(true));
    assert_eq!(general.position_in_set(), Some(1));
    assert_eq!(general.size_of_set(), Some(Tab::DRAWN.len() as u64));
    assert_eq!(
        tree.expect("Tab", &Tab::Appearance.label()).selected(),
        Some(false)
    );
    // A tab is pressed as a click is.
    assert!(
        general.actions().contains(&"Click"),
        "{:?}",
        general.actions()
    );
    let title = tree.expect("Heading", &Tab::General.label());
    assert_eq!(title.level(), Some(1));
    tree.expect("TabPanel", &Tab::General.label());

    show(settings, &mut scx, Tab::Appearance);
    let tree = A11yTree::of(&mut scx);
    assert_eq!(
        tree.expect("Tab", &Tab::Appearance.label()).selected(),
        Some(true)
    );
    assert_eq!(
        tree.expect("Heading", &Tab::Appearance.label()).level(),
        Some(1)
    );
    // A group's title is a heading under it.
    assert_eq!(
        tree.expect("Heading", &t!("settings-theme")).level(),
        Some(2)
    );

    // About: the version is a status, said politely as it changes.
    show(settings, &mut scx, Tab::About);
    let tree = A11yTree::of(&mut scx);
    let version = tree
        .with_role("Status")
        .into_iter()
        .find(|n| n.element_id().as_deref() == Some("about-version"))
        .unwrap_or_else(|| panic!("no version status:\n{}", tree.dump()));
    assert_eq!(version.live(), Some("Polite"));
}

#[test]
fn a_switch_is_named_by_its_row_and_says_when_it_flips() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let (settings, mut scx) = open_settings(&nimbra, cx);
    show(settings, &mut scx, Tab::Appearance);
    let on = nimbra.read_with(cx, |n, _| n.settings.conversations);
    let state = |on: bool| if on { "True" } else { "False" };
    let tree = A11yTree::of(&mut scx);
    let switch = tree.expect("Switch", &t!("settings-conversations"));
    assert_eq!(switch.toggled(), Some(state(on)));
    assert_eq!(
        switch.description(),
        Some(t!("settings-conversations-detail").as_ref())
    );
    assert!(
        switch.actions().contains(&"Click"),
        "{:?}",
        switch.actions()
    );

    // A screen reader's press flips it, and says so.
    press(&mut scx, &switch);
    redraw(&mut scx);
    assert_eq!(nimbra.read_with(cx, |n, _| n.settings.conversations), !on);
    let tree = A11yTree::of(&mut scx);
    assert_eq!(
        tree.expect("Switch", &t!("settings-conversations"))
            .toggled(),
        Some(state(!on))
    );
}

#[test]
fn greyed_controls_say_they_are_unavailable() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let (settings, mut scx) = open_settings(&nimbra, cx);
    show(settings, &mut scx, Tab::Notifications);
    let tree = A11yTree::of(&mut scx);
    assert!(!tree.expect("Switch", &t!("settings-sound")).disabled());
    // Notifications off: the sound belongs to a notification, so it is greyed.
    press(&mut scx, &tree.expect("Switch", &t!("settings-notify")));
    redraw(&mut scx);
    assert!(!nimbra.read_with(cx, |n, _| n.settings.notifications));
    let tree = A11yTree::of(&mut scx);
    assert!(tree.expect("Switch", &t!("settings-sound")).disabled());
    let about = tree.expect("RadioGroup", &t!("settings-notify-about"));
    assert!(about.disabled(), "{}", tree.dump());
}

#[test]
fn choices_are_radio_groups_and_lists_say_what_is_picked() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let (settings, mut scx) = open_settings(&nimbra, cx);
    let tree = A11yTree::of(&mut scx);
    // General › Language: a pop-up list, the language picked its value.
    let language = tree.expect("ComboBox", &t!("settings-language"));
    assert_eq!(
        language.value(),
        Some(t!("settings-language-system").as_ref())
    );
    assert_eq!(language.expanded(), Some(false));
    assert_eq!(
        language.description(),
        Some(t!("settings-language-detail").as_ref())
    );
    // Pressed, its list opens under it: expanded. Pressed again, it closes.
    press(&mut scx, &language);
    redraw(&mut scx);
    assert!(
        settings
            .read_with(&scx, |s, _| s.sig_picker.is_some())
            .unwrap()
    );
    let tree = A11yTree::of(&mut scx);
    let language = tree.expect("ComboBox", &t!("settings-language"));
    assert_eq!(language.expanded(), Some(true));
    press(&mut scx, &language);
    redraw(&mut scx);
    assert!(
        settings
            .read_with(&scx, |s, _| s.sig_picker.is_none())
            .unwrap()
    );

    // Appearance › Theme: pictures to pick from, one of them picked.
    show(settings, &mut scx, Tab::Appearance);
    let tree = A11yTree::of(&mut scx);
    let group = tree.expect("RadioGroup", &t!("settings-theme"));
    let options = tree.children(&group);
    assert!(
        options.iter().all(|o| o.role() == "RadioButton"),
        "{}",
        tree.dump()
    );
    let picked: Vec<_> = options
        .iter()
        .filter(|o| o.toggled() == Some("True"))
        .collect();
    assert_eq!(picked.len(), 1, "{}", tree.dump());
    assert_eq!(picked[0].selected(), Some(true));
    assert_eq!(picked[0].size_of_set(), Some(options.len() as u64));

    // Mail text size: a slider, by name and by step.
    let slider = tree.expect("Slider", &t!("settings-text-size"));
    let size = nimbra.read_with(cx, |n, _| n.settings.reader_text);
    assert_eq!(slider.numeric_value(), Some(size.index() as f64));
    assert_eq!(
        slider.value(),
        Some(super::super::text_size::size_name(size).as_ref())
    );
    let actions = slider.actions();
    assert!(
        actions.contains(&"Increment") && actions.contains(&"Decrement"),
        "{actions:?}"
    );
}

/// A screen reader presses a control wherever the page is scrolled: a switch and a key
/// button far down their pages, below the window, act as a click on them would.
#[test]
fn controls_scrolled_out_of_view_are_pressed_where_they_are() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let (settings, mut scx) = open_settings(&nimbra, cx);

    // Appearance › Show conversations.
    show(settings, &mut scx, Tab::Appearance);
    let on = nimbra.read_with(cx, |n, _| n.settings.conversations);
    let tree = A11yTree::of(&mut scx);
    let switch = tree.expect("Switch", &t!("settings-conversations"));
    assert!(out_of_view(&mut scx, &switch), "{:?}", switch.bounds());
    press(&mut scx, &switch);
    assert_eq!(nimbra.read_with(cx, |n, _| n.settings.conversations), !on);

    // Shortcuts: the last action's keys, pressed, wait for new ones.
    show(settings, &mut scx, Tab::Shortcuts);
    let tree = A11yTree::of(&mut scx);
    let keys = tree
        .with_role("Button")
        .into_iter()
        .filter(|n| n.element_id().is_some_and(|id| id.contains("sc-keys")))
        .max_by(|a, b| a.bounds().unwrap()[1].total_cmp(&b.bounds().unwrap()[1]))
        .unwrap_or_else(|| panic!("no key buttons:\n{}", tree.dump()));
    assert!(out_of_view(&mut scx, &keys), "{:?}", keys.bounds());
    let name = keys.label().expect("named by its action").to_string();
    press(&mut scx, &keys);
    let recording = settings
        .read_with(&scx, |s, _| s.record.as_ref().map(|r| r.id))
        .unwrap()
        .expect("recording a key");
    let shortcut = crate::shortcuts::find(recording).expect("a shortcut");
    assert_eq!(shortcut.name().as_ref(), name);
}
