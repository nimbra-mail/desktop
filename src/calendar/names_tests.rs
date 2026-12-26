//! The calendars' list in the sidebar: accounts folded away and back, and the names given to
//! them, by mouse, by keyboard and for a screen reader (`side`, `names`).

use super::tests::{Cx, on_the_calendar};
use super::*;

fn account(id: &str) -> SidebarRow {
    SidebarRow::CalendarAccount(id.into())
}

fn studio() -> SidebarRow {
    SidebarRow::OneCalendar {
        account: sample::HELLO.into(),
        id: "studio".into(),
    }
}

fn rows(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> Vec<SidebarRow> {
    nimbra.read_with(cx, |n, _| n.calendar_side_rows())
}

fn at_cursor(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> SidebarRow {
    nimbra.read_with(cx, |n, _| n.sidebar_now().rows()[n.sidebar_cursor].clone())
}

/// The keys in the sidebar, on `row`.
fn walk_to(nimbra: &Entity<Nimbra>, cx: &mut Cx, row: &SidebarRow) {
    cx.simulate_keystrokes("tab");
    for _ in 0..30 {
        if at_cursor(nimbra, cx) == *row {
            return;
        }
        cx.simulate_keystrokes("down");
    }
    panic!("{row:?} is not in the sidebar");
}

fn studio_name(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> String {
    nimbra.read_with(cx, |n, _| {
        let mut calendars = n.calendar.book.calendars.iter();
        let studio = calendars.find(|c| c.id == "studio").expect("in the sample");
        n.calendar.prefs.calendar_name(studio).to_string()
    })
}

fn is_renaming(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> bool {
    nimbra.read_with(cx, |n, _| n.calendar.renaming.is_some())
}

/// Types over what the field has.
fn write(cx: &mut Cx, name: &str) {
    cx.run_until_parked();
    cx.simulate_input(name);
    cx.run_until_parked();
}

#[test]
fn the_arrows_fold_an_account_and_go_up_to_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let all = rows(&nimbra, cx);
    walk_to(&nimbra, cx, &studio());
    // From a calendar up to its account, which the next one folds.
    cx.simulate_keystrokes("left");
    assert_eq!(at_cursor(&nimbra, cx), account(sample::HELLO));
    assert_eq!(rows(&nimbra, cx), all);
    cx.simulate_keystrokes("left");
    assert!(!rows(&nimbra, cx).contains(&studio()));
    assert_eq!(rows(&nimbra, cx).len(), all.len() - 1);
    assert_eq!(at_cursor(&nimbra, cx), account(sample::HELLO));
    // Folded, its events still show.
    let hidden = nimbra.read_with(cx, |n, _| {
        let calendars = n.calendar.book.calendars.iter();
        calendars
            .filter(|c| !n.calendar.prefs.shows(ALL_SPACES, c))
            .count()
    });
    assert_eq!(hidden, 0);
    cx.simulate_keystrokes("right");
    assert_eq!(rows(&nimbra, cx), all);
    for open in [false, true] {
        cx.simulate_keystrokes("enter");
        assert_eq!(rows(&nimbra, cx).contains(&studio()), open);
        assert_eq!(at_cursor(&nimbra, cx), account(sample::HELLO));
    }
    // With nothing to unfold, back to the page.
    cx.simulate_keystrokes("right");
    assert!(nimbra.read_with(cx, |n, _| n.pane != Pane::Sidebar));
}

#[test]
fn the_keys_stay_on_their_row_as_an_account_above_folds() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    walk_to(&nimbra, cx, &studio());
    let fold = |id: &'static str, cx: &mut Cx| {
        nimbra.update(cx, |n, cx| n.fold_calendar_account(id, None, cx));
    };
    fold(sample::WORK, cx);
    assert_eq!(at_cursor(&nimbra, cx), studio());
    // Their own folds: on its account.
    fold(sample::HELLO, cx);
    assert_eq!(at_cursor(&nimbra, cx), account(sample::HELLO));
}

#[test]
fn a_calendar_is_renamed_by_keyboard_and_given_its_name_back() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let own = studio_name(&nimbra, cx);
    walk_to(&nimbra, cx, &studio());
    cx.simulate_keystrokes("e");
    write(cx, "Ateliers");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(studio_name(&nimbra, cx), "Ateliers");
    // The keys are where they were, and the page did not close.
    assert_eq!(at_cursor(&nimbra, cx), studio());
    cx.simulate_keystrokes("e");
    write(cx, "Not this");
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(studio_name(&nimbra, cx), "Ateliers");
    assert!(!is_renaming(&nimbra, cx));
    assert!(nimbra.read_with(cx, |n, _| n.on_calendar()));
    cx.simulate_keystrokes("e");
    cx.run_until_parked();
    cx.simulate_keystrokes("backspace enter");
    cx.run_until_parked();
    assert_eq!(studio_name(&nimbra, cx), own);
    assert!(nimbra.read_with(cx, |n, _| n.calendar.prefs.names.is_empty()));
}

#[test]
fn what_is_done_elsewhere_keeps_the_name_being_written() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    nimbra.update(cx, |n, cx| n.start_renaming(studio(), cx));
    write(cx, "Ateliers");
    nimbra.update(cx, |n, cx| n.filter_calendar(None, cx));
    assert!(!is_renaming(&nimbra, cx));
    assert_eq!(studio_name(&nimbra, cx), "Ateliers");
    // An account that goes takes its names, and the field over it.
    nimbra.update(cx, |n, cx| {
        n.start_renaming(account(sample::HELLO), cx);
        n.disconnect_calendar(sample::HELLO, cx);
        assert!(n.calendar.renaming.is_none());
        assert!(n.calendar.prefs.names.is_empty());
    });
}

#[test]
fn the_sample_has_one_address_at_two_providers() {
    let accounts = sample::accounts();
    let twins = accounts.iter().any(|a| {
        let same = accounts.iter().filter(|b| a.email == b.email);
        same.map(|b| b.service.name())
            .collect::<BTreeSet<_>>()
            .len()
            == 2
    });
    assert!(twins);
}

#[test]
fn a_screen_reader_tells_the_accounts_apart_and_folds_them() {
    use super::super::a11y_tests::{A11yTree, a11y_action, press, redraw, screen_reader_on};
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    screen_reader_on(cx);
    redraw(cx);
    let named = |cx: &mut Cx, name: &str| {
        let buttons = A11yTree::of(cx).with_role("Button");
        let found = buttons.into_iter().filter(|b| b.label() == Some(name));
        found.collect::<Vec<_>>()
    };
    let twins = named(cx, "mira.kovac@gmail.com");
    let said: Vec<_> = twins.iter().filter_map(|b| b.description()).collect();
    assert_eq!(said.len(), 2);
    assert!(said[0].starts_with("Zoho") && said[1].starts_with("Microsoft"));
    assert_eq!(twins[1].expanded(), Some(true));
    a11y_action(cx, &twins[1], gpui::AccessibleAction::Collapse);
    redraw(cx);
    assert_eq!(named(cx, "mira.kovac@gmail.com")[1].expanded(), Some(false));
    press(cx, &twins[1]);
    redraw(cx);
    assert_eq!(named(cx, "mira.kovac@gmail.com")[1].expanded(), Some(true));
    // The pencil is there without a pointer. A name leaves the address said after it.
    let pencil = t!("calendar-rename", name = "mira.kovac@gmail.com");
    let pencil = named(cx, &pencil)[1].clone();
    press(cx, &pencil);
    redraw(cx);
    let note = t!("calendar-new-name");
    assert_eq!(
        A11yTree::of(cx).expect("TextInput", &note).label(),
        Some(&*note)
    );
    write(cx, "Private");
    cx.simulate_keystrokes("enter");
    redraw(cx);
    let said = named(cx, "Private")[0].description().map(str::to_string);
    assert!(said.is_some_and(|said| said.contains("Microsoft, mira.kovac@gmail.com")));
    assert!(nimbra.read_with(cx, |n, _| n.calendar.prefs.names.len() == 1));
}

#[test]
fn a_name_is_said_wherever_its_calendar_is() {
    use super::super::a11y_tests::{A11yTree, redraw, screen_reader_on};
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    nimbra.update(cx, |n, cx| {
        let prefs = &mut n.calendar.prefs;
        prefs.rename(sample::HELLO.into(), "Northwind", "");
        prefs.rename(prefs::key_of(sample::HELLO, "studio"), "Ateliers", "");
        n.new_event(cx);
        n.choose_calendar(cx);
    });
    screen_reader_on(cx);
    redraw(cx);
    let tree = A11yTree::of(cx);
    let option = tree.expect("ListBoxOption", "Ateliers");
    let said = option.description().unwrap_or_default();
    assert!(said.starts_with("Northwind, Microsoft"), "{said}");
    tree.expect("CheckBox", "Ateliers");
    let lunch = tree.expect("Button", "Lunch with Ana");
    let said = lunch.description().unwrap_or_default();
    assert!(said.contains("Ateliers"), "{said}");
}

#[test]
fn hidden_shows_as_busy_is_said_only_while_one_is() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let hides = |cx: &mut Cx| nimbra.read_with(cx, |n, _| n.hides_a_calendar());
    assert!(!hides(cx));
    for hidden in [true, false] {
        nimbra.update(cx, |n, cx| {
            n.toggle_calendar_shown(sample::HELLO, "studio", cx)
        });
        assert_eq!(hides(cx), hidden);
    }
}

#[test]
fn the_pointer_finds_the_pencil_folds_and_ticks() {
    use super::super::a11y_tests::{A11yTree, redraw, screen_reader_on};
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    screen_reader_on(cx);
    redraw(cx);
    // Where the named control is drawn, and how wide.
    let place = |cx: &mut Cx, role: &str, name: &str| {
        let node = A11yTree::of(cx).expect(role, name);
        let [x0, y0, x1, y1] = node.bounds().expect("drawn");
        let scale = f64::from(cx.update(|window, _| window.scale_factor()));
        let middle = |a: f64, b: f64| px(((a + b) / 2. / scale) as f32);
        (gpui::point(middle(x0, x1), middle(y0, y1)), x1 - x0)
    };
    let click = |cx: &mut Cx, at| {
        cx.simulate_mouse_move(at, None, gpui::Modifiers::default());
        redraw(cx);
        cx.simulate_click(at, gpui::Modifiers::default());
        redraw(cx);
    };
    let address = "hello@northwind.studio";
    let pencil = t!("calendar-rename", name = address);
    assert_eq!(place(cx, "Button", &pencil).1, 0.);
    let (name, _) = place(cx, "Button", address);
    cx.simulate_mouse_move(name, None, gpui::Modifiers::default());
    redraw(cx);
    let (at, wide) = place(cx, "Button", &pencil);
    assert!(wide > 0.);
    click(cx, at);
    assert!(is_renaming(&nimbra, cx));
    assert!(
        rows(&nimbra, cx).contains(&studio()),
        "the row did not fold"
    );
    write(cx, "Northwind");
    // A click elsewhere keeps the name, and does what it is for.
    let own = studio_name(&nimbra, cx);
    let (tick, _) = place(cx, "CheckBox", &own);
    click(cx, tick);
    assert!(!is_renaming(&nimbra, cx));
    assert!(nimbra.read_with(cx, |n, _| n.hides_a_calendar()));
    let (name, _) = place(cx, "Button", "Northwind");
    click(cx, name);
    assert!(!rows(&nimbra, cx).contains(&studio()));
}
