//! The list as a table (`list_table.rs`): its columns, their widths and their menu.

use super::a11y_tests::{redraw, screen_reader_on};
use super::app_tests::{OneApp, launched_with, server_with, signed_in};
use super::list_table::{ColumnChoice, Columns};
use super::*;
use crate::list_look::{Density, ListLook};
use crate::shortcuts::Preset;
use nimbra_core::testing::Fake;

fn look(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> ListLook {
    nimbra.read_with(cx, |n, _| n.look)
}

fn set(
    nimbra: &Entity<Nimbra>,
    cx: &mut gpui::VisualTestContext,
    change: impl FnOnce(&mut ListLook),
) {
    nimbra.update(cx, |n, cx| {
        let mut look = n.look;
        change(&mut look);
        n.set_look(look, cx);
    });
    redraw(cx);
}

fn columns(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> Columns {
    nimbra.read_with(cx, |n, _| n.columns(&n.row_text()))
}

/// One account whose inbox has a conversation with a label, one starred and one plain.
fn table(app: &mut gpui::TestAppContext) -> (OneApp, Entity<Nimbra>, &mut gpui::VisualTestContext) {
    let fake = Fake::new("me@example.com");
    *fake.labels.lock().unwrap() = vec![nimbra_core::mail::Label::new("L1", "Invoices")];
    for (id, labels, at) in [
        ("t1", &["INBOX", "L1"][..], 3_000),
        ("t2", &["INBOX", "STARRED"][..], 2_000),
        ("t3", &["INBOX"][..], 1_000),
    ] {
        fake.add(Fake::thread(id, labels, at));
    }
    let (one, nimbra, cx) = signed_in(app, fake);
    screen_reader_on(cx);
    set(&nimbra, cx, |look| look.set_table(true));
    (one, nimbra, cx)
}

#[test]
fn a_table_takes_rows_of_one_line_and_gives_back_what_was_there() {
    let plain = ListLook::default();
    let mut look = plain;
    look.set_table(true);
    assert!(look.is_table() && look.below);
    assert_eq!(look.density, Density::Compact);
    look.set_table(false);
    assert_eq!(look, plain);

    // No split stays no split, and a density of one line stays as it is.
    let wide = ListLook {
        no_split: true,
        density: Density::Comfortable,
        ..plain
    };
    look = wide;
    look.set_table(true);
    assert!(look.no_split && !look.below);
    assert_eq!(look.density, Density::Comfortable);
    look.set_table(false);
    assert_eq!(look, wide);

    // The reading pane put back beside since: it stays there.
    look = plain;
    look.set_table(true);
    look.below = false;
    look.set_table(false);
    assert!(!look.below);
    assert_eq!(look.density, Density::Compact);
}

#[test]
fn labels_and_the_preview_are_shown_as_chosen() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = table(&mut app);
    let plain = columns(&nimbra, cx);
    assert!(plain.table && plain.preview && plain.labels.is_none());
    assert!(cx.debug_bounds("row-labels").is_none());

    set(&nimbra, cx, |look| {
        look.labels_column = true;
        look.hide_preview = true;
        // Of one account: nothing to tell apart.
        look.account_column = true;
    });
    let shown = columns(&nimbra, cx);
    assert!(!shown.preview && shown.account.is_none());
    assert!(shown.before_subject() > plain.before_subject());
    // The rows' column ends where its title does.
    let cell = cx.debug_bounds("row-labels").expect("the labels' column");
    let edge = cx.debug_bounds("column-edge-labels").expect("its border");
    assert!((cell.right() - edge.left()).abs() < gpui::px(0.5));

    // Stacked rows have no columns, whatever was chosen.
    set(&nimbra, cx, |look| look.density = Density::Default);
    assert!(!columns(&nimbra, cx).table);
    assert!(cx.debug_bounds("row-labels").is_none());
}

#[test]
fn a_border_is_dragged_to_size_its_column_and_double_clicked_to_reset_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = table(&mut app);
    let first = columns(&nimbra, cx).sender;
    let none = gpui::Modifiers::none();
    let edge = |cx: &mut gpui::VisualTestContext| {
        cx.debug_bounds("column-edge-from")
            .expect("its border")
            .center()
    };
    let at = edge(cx);
    let to = |by: f32| gpui::point(at.x + crate::ui::to_screen(by), at.y);
    cx.simulate_mouse_down(at, MouseButton::Left, none);
    cx.simulate_mouse_move(to(60.), MouseButton::Left, none);
    redraw(cx);
    assert!((columns(&nimbra, cx).sender - first - 60.).abs() < 0.5);
    // Past its narrowest and back: it moves at once.
    cx.simulate_mouse_move(to(-200.), MouseButton::Left, none);
    redraw(cx);
    assert_eq!(look(&nimbra, cx).sender_width, Some(90.));
    cx.simulate_mouse_move(to(40.), MouseButton::Left, none);
    cx.simulate_mouse_up(to(40.), MouseButton::Left, none);
    redraw(cx);
    assert!((columns(&nimbra, cx).sender - first - 40.).abs() < 0.5);
    // Let go: the pointer moves nothing any more.
    cx.simulate_mouse_move(to(90.), None, none);
    redraw(cx);
    assert!((columns(&nimbra, cx).sender - first - 40.).abs() < 0.5);

    let at = edge(cx);
    cx.simulate_event(gpui::MouseDownEvent {
        position: at,
        button: MouseButton::Left,
        modifiers: none,
        click_count: 2,
        first_mouse: false,
    });
    redraw(cx);
    assert_eq!(look(&nimbra, cx).sender_width, None);
}

#[test]
fn a_right_click_on_the_titles_chooses_the_columns() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = table(&mut app);
    let mut pick = |choice: ColumnChoice| {
        let at = cx.debug_bounds("column-titles").expect("titles").center();
        cx.simulate_mouse_down(at, MouseButton::Right, gpui::Modifiers::none());
        cx.run_until_parked();
        let (menu, row) = nimbra.read_with(cx, |n, _| {
            let menu: gpui::AnyWindowHandle = (n.menu_window.map(Into::into))
                .or(n.menu_inline.as_ref().map(|m| m.2))
                .expect("the menu opens");
            let row = n.column_choices().iter().position(|c| *c == choice);
            (menu, row.expect("the menu offers it"))
        });
        let keys = format!("{}enter", "down ".repeat(row + 1));
        cx.cx.simulate_keystrokes(menu, &keys);
        cx.run_until_parked();
        redraw(cx);
        look(&nimbra, cx)
    };
    assert!(pick(ColumnChoice::Labels).labels_column);
    assert!(pick(ColumnChoice::Preview).hide_preview);
    assert!(!pick(ColumnChoice::Preview).hide_preview);
    assert!(!pick(ColumnChoice::Labels).labels_column);
    let off = pick(ColumnChoice::NoTable);
    assert!(!off.column_titles && !off.below);
    assert_eq!(off.density, Density::Default);
}

#[test]
fn the_account_has_its_column_in_all_inboxes() {
    let mut app = gpui::TestAppContext::single();
    let servers = [
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    ];
    let (_one, _, nimbra, cx) = launched_with(&mut app, &servers);
    nimbra.update(cx, |n, cx| n.select_mailbox(View::ALL_INBOXES, cx));
    cx.run_until_parked();
    set(&nimbra, cx, |look| {
        look.set_table(true);
        look.account_column = true;
    });
    assert!(columns(&nimbra, cx).account.is_some());
    assert!(cx.debug_bounds("row-account").is_some());
}

#[test]
fn a_narrow_list_keeps_room_for_the_subject() {
    let every = ListLook {
        column_titles: true,
        labels_column: true,
        account_column: true,
        sender_width: Some(400.),
        labels_width: Some(360.),
        ..ListLook::default()
    };
    for width in (300..2_000).step_by(50) {
        let width = width as f32;
        let columns = Columns::of(&every, width, true);
        let subject = width - 120. - columns.before_subject();
        assert!(
            subject >= 190. || columns.between().next().is_none(),
            "{width}: {columns:?}"
        );
    }
    let wide = Columns::of(&every, 2_000., true);
    assert_eq!((wide.sender, wide.labels), (400., Some(360.)));
    assert!(wide.account.is_some());
}

#[test]
fn a_preset_forgets_what_the_table_took_the_place_of() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = table(&mut app);
    nimbra.update(cx, |n, cx| n.use_layout(Preset::Outlook, cx));
    set(&nimbra, cx, |look| look.set_table(false));
    assert!(look(&nimbra, cx).below);
}
