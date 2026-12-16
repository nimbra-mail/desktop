//! Menus, as a user does it: a right-click opens one (in a window of its own, or on Linux
//! drawn in the window that opened it), and the arrow keys and Return pick from it
//! (`MenuPopup::key_down`).

use super::*;
use crate::app::app_tests::{asked_of, launched_with, rows, server_with};
use gpui::VisualTestContext;

/// A right-click on the list's row `index` (`list.rs` calls this from the row's mouse down).
fn right_click(
    nimbra: &Entity<Nimbra>,
    cx: &mut VisualTestContext,
    index: usize,
) -> gpui::AnyWindowHandle {
    cx.update(|window, cx| {
        nimbra.update(cx, |nimbra, cx| {
            nimbra.open_row_menu(index, gpui::point(px(40.), px(80.)), window, cx)
        })
    });
    cx.run_until_parked();
    shown(nimbra, cx)
}

/// The window the open menu takes keys in: its own, or the one it is drawn in
/// (`menu_inline`, `NOTICES_IN_WINDOW`).
fn shown(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) -> gpui::AnyWindowHandle {
    nimbra
        .read_with(cx, |nimbra, _| {
            (nimbra.menu_window.map(Into::into)).or(nimbra.menu_inline.as_ref().map(|m| m.2))
        })
        .expect("the menu opens")
}

/// Keys pressed in the menu's window.
fn keys(menu: gpui::AnyWindowHandle, cx: &mut VisualTestContext, keys: &str) {
    cx.cx.simulate_keystrokes(menu, keys);
    cx.run_until_parked();
}

/// The reading toolbar's ⋯ menu, as a click on its button opens it (`app.rs`).
fn open_more(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) -> gpui::AnyWindowHandle {
    cx.update(|window, cx| {
        nimbra.update(cx, |nimbra, cx| nimbra.toggle_menu(Menu::More, window, cx))
    });
    cx.run_until_parked();
    shown(nimbra, cx)
}

fn menu_open(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) -> bool {
    nimbra.read_with(cx, |nimbra, _| nimbra.menu_open())
}

#[test]
fn a_rows_menu_stars_it_with_the_arrow_keys_and_return() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    let menu = right_click(&nimbra, cx, 0);
    // Mark as unread, then Star.
    keys(menu, cx, "down down enter");
    assert!(!menu_open(&nimbra, cx));
    assert_eq!(asked_of(&work, "w1"), ["Star"]);
    assert_eq!(rows(&nimbra, cx), ["w1+"]);
}

#[test]
fn escape_closes_a_menu_and_nothing_is_done() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    let menu = right_click(&nimbra, cx, 0);
    keys(menu, cx, "down escape");
    assert!(!menu_open(&nimbra, cx));
    assert!(asked_of(&work, "w1").is_empty());
}

#[test]
fn a_rows_menu_finds_the_mail_with_its_subject() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let menu = right_click(&nimbra, cx, 0);
    // The last item: Mail with this subject.
    keys(menu, cx, "up enter");
    let (mailbox, query) = nimbra.read_with(cx, |n, _| (n.mailbox.base(), n.query.clone()));
    assert!(mailbox == View::Search);
    assert_eq!(query, "subject:Subject subject:w1");
}

#[test]
fn the_toolbars_more_menu_marks_the_open_thread_unread() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    let menu = open_more(&nimbra, cx);
    // Its first item, for a thread already read.
    keys(menu, cx, "down enter");
    assert_eq!(asked_of(&work, "w1"), ["MarkUnread"]);
    assert_eq!(rows(&nimbra, cx), ["w1*"]);
}

#[test]
fn a_mailboxs_menu_hides_it_from_the_sidebar() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let hidden = |cx: &mut VisualTestContext| {
        nimbra.read_with(cx, |n, _| n.sidebar_now().is_hidden(View::Starred))
    };
    assert!(!hidden(cx));
    // Right-click on Starred in the sidebar (`sidebar.rs`), then Hide from sidebar.
    cx.update(|window, cx| {
        nimbra.update(cx, |nimbra, cx| {
            nimbra.toggle_menu(Menu::Mailbox(View::Starred), window, cx)
        })
    });
    cx.run_until_parked();
    let menu = shown(&nimbra, cx);
    keys(menu, cx, "down enter");
    assert!(hidden(cx));
}
