//! Menus, as a user does it: a right-click opens one (in a window of its own, or on Linux
//! drawn in the window that opened it), and the arrow keys and Return pick from it
//! (`MenuPopup::key_down`).

use super::*;
use crate::app::app_tests::{
    asked_of, inbox, launched_after, launched_with, left_on_all_inboxes, open_the_top, rows,
    server_with, signed_in,
};
use gpui::VisualTestContext;
use nimbra_core::testing::Fake;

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

/// A reading toolbar's menu (⋯, Labels, Move to), as a click on its button opens it
/// (`app.rs`).
fn toolbar(
    nimbra: &Entity<Nimbra>,
    cx: &mut VisualTestContext,
    menu: Menu,
) -> gpui::AnyWindowHandle {
    cx.update(|window, cx| nimbra.update(cx, |nimbra, cx| nimbra.toggle_menu(menu, window, cx)));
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
    let menu = toolbar(&nimbra, cx, Menu::More);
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

/// Rows picked, as their checkboxes pick them (`toggle_pick`).
fn pick(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, picked: &[usize]) {
    nimbra.update(cx, |nimbra, cx| {
        for &row in picked {
            nimbra.toggle_pick(row, cx);
        }
    });
    cx.run_until_parked();
}

#[test]
fn a_picked_rows_menu_trashes_every_picked_thread() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    pick(&nimbra, cx, &[0, 2]);
    let menu = right_click(&nimbra, cx, 2);
    // Mark as unread, Star, Done, then Move to trash.
    keys(menu, cx, "down down down down enter");
    assert_eq!(asked_of(&fake, "t1"), ["Trash"]);
    assert_eq!(asked_of(&fake, "t3"), ["Trash"]);
    // Nothing was open, so the one left is neither opened nor read.
    assert!(asked_of(&fake, "t2").is_empty());
    assert_eq!(rows(&nimbra, cx), ["t2*"]);
}

#[test]
fn the_more_menu_reports_every_picked_thread_as_spam() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    pick(&nimbra, cx, &[0, 2]);
    let menu = toolbar(&nimbra, cx, Menu::More);
    // Its last item, with several picked.
    keys(menu, cx, "up enter");
    assert_eq!(asked_of(&fake, "t1"), ["Spam"]);
    assert_eq!(asked_of(&fake, "t3"), ["Spam"]);
    assert_eq!(fake.labels_of("t3"), ["SPAM"]);
    // Nothing was open, so t2 is left unread.
    assert_eq!(rows(&nimbra, cx), ["t2*"]);
}

#[test]
fn the_labels_menu_labels_every_picked_thread_and_leaves_them_where_they_are() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    pick(&nimbra, cx, &[0, 2]);
    let menu = toolbar(&nimbra, cx, Menu::Labels);
    // Work, the account's one label.
    keys(menu, cx, "down enter");
    let labelled = ["relabel +[\"Label_9\"] -[]"];
    assert_eq!(asked_of(&fake, "t1"), labelled);
    assert_eq!(asked_of(&fake, "t3"), labelled);
    assert!(asked_of(&fake, "t2").is_empty());
    assert_eq!(fake.labels_of("t3"), ["INBOX", "Label_9"]);
    assert_eq!(rows(&nimbra, cx), ["t1", "t2*", "t3"]);
}

#[test]
fn move_to_a_label_takes_every_picked_thread_there_and_out_of_the_inbox() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    pick(&nimbra, cx, &[0, 2]);
    let menu = toolbar(&nimbra, cx, Menu::MoveTo);
    // Work, then Spam and New label.
    keys(menu, cx, "down enter");
    // In the label before it leaves the inbox, so none is archived unlabelled.
    let moved = ["relabel +[\"Label_9\"] -[]", "Archive"];
    assert_eq!(asked_of(&fake, "t1"), moved);
    assert_eq!(asked_of(&fake, "t3"), moved);
    assert_eq!(fake.labels_of("t1"), ["Label_9"]);
    // Nothing was open, so t2 is left unread.
    assert_eq!(rows(&nimbra, cx), ["t2*"]);
}

#[test]
fn move_to_inbox_out_of_a_label_takes_the_label_off_and_undo_puts_it_back() {
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("t1", &["Label_9"], 1_000));
    fake.labels
        .lock()
        .unwrap()
        .push(mail::Label::new("Label_9", "Work"));
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    let work = nimbra
        .read_with(cx, |n, _| n.labels.iter().position(|l| l.id == "Label_9"))
        .expect("Work in the sidebar");
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Label(work), cx));
    cx.run_until_parked();
    open_the_top(cx);
    assert_eq!(rows(&nimbra, cx), ["t1"]);
    let menu = toolbar(&nimbra, cx, Menu::MoveTo);
    // Work, then Inbox.
    keys(menu, cx, "down down enter");
    assert!(rows(&nimbra, cx).is_empty());
    // One change: kept in Work, it would be in the inbox and in the label at once.
    assert_eq!(
        asked_of(&fake, "t1"),
        ["relabel +[\"INBOX\"] -[\"Label_9\"]"]
    );
    assert_eq!(fake.labels_of("t1"), ["INBOX"]);
    cx.simulate_keystrokes("z");
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx), ["t1"]);
    assert_eq!(
        asked_of(&fake, "t1")[1..],
        ["relabel +[\"Label_9\"] -[\"INBOX\"]"]
    );
    assert_eq!(fake.labels_of("t1"), ["Label_9"]);
}

/// Two accounts, `w1` at work and `h1` at home, both in All inboxes and both picked.
fn both_inboxes_picked(
    app: &mut gpui::TestAppContext,
) -> (
    crate::app::app_tests::OneApp,
    [Arc<Fake>; 2],
    Entity<Nimbra>,
    &mut VisualTestContext,
) {
    let servers = [
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    ];
    let (one, _, nimbra, cx) = launched_after(app, &servers, |ids| left_on_all_inboxes(&ids[0]));
    assert_eq!(nimbra.read_with(cx, |n, _| n.mailbox), View::ALL_INBOXES);
    pick(&nimbra, cx, &[0, 1]);
    (one, servers, nimbra, cx)
}

#[test]
fn in_all_inboxes_each_picked_thread_is_changed_on_its_own_accounts_server() {
    let mut app = gpui::TestAppContext::single();
    let (_one, [work, home], nimbra, cx) = both_inboxes_picked(&mut app);
    let menu = right_click(&nimbra, cx, 0);
    // Mark as unread, Star, then Done.
    keys(menu, cx, "down down down enter");
    assert_eq!(work.asked(), [("w1".to_string(), "Archive".to_string())]);
    assert_eq!(home.asked(), [("h1".to_string(), "Archive".to_string())]);
    assert!(rows(&nimbra, cx).is_empty());
}

#[test]
fn threads_of_two_accounts_get_no_label_from_the_labels_menu() {
    let mut app = gpui::TestAppContext::single();
    let (_one, [work, home], nimbra, cx) = both_inboxes_picked(&mut app);
    let menu = toolbar(&nimbra, cx, Menu::Labels);
    // Its one row only says to pick threads of one account.
    keys(menu, cx, "down enter");
    assert!(work.asked().is_empty());
    assert!(home.asked().is_empty());
    let sheet = nimbra.read_with(cx, |n, _| n.new_label.is_some());
    assert!(!sheet, "no new label sheet for no account");
}

#[test]
fn h_with_several_picked_snoozes_each_of_them() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    pick(&nimbra, cx, &[0, 2]);
    cx.simulate_keystrokes("h");
    let menu = nimbra
        .read_with(cx, |nimbra, _| nimbra.snooze_window)
        .expect("the snooze menu opens");
    // Its first time.
    cx.cx.simulate_keystrokes(menu.into(), "enter");
    cx.run_until_parked();
    let mut snoozed: Vec<String> = nimbra.read_with(cx, |nimbra, _| {
        nimbra.snoozed.iter().map(|s| s.thread_id.clone()).collect()
    });
    snoozed.sort();
    assert_eq!(snoozed, ["t1", "t3"]);
    // Nothing was open, so t2 is left unread.
    assert_eq!(rows(&nimbra, cx), ["t2*"]);
}

#[test]
fn a_labels_x_in_the_reader_takes_it_off_the_thread_and_on_the_server() {
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("t1", &["INBOX", "Label_9"], 1_000));
    fake.labels
        .lock()
        .unwrap()
        .push(mail::Label::new("Label_9", "Work"));
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    // What a click on the × of Work's chip in the open thread does (`reading.rs`).
    nimbra.update(cx, |nimbra, cx| {
        nimbra.remove_label(0, "Label_9".into(), cx)
    });
    cx.run_until_parked();
    let shown = nimbra.read_with(cx, |n, _| n.mails[0].labels.clone());
    assert_eq!(shown, ["INBOX"]);
    assert_eq!(asked_of(&fake, "t1"), ["relabel +[] -[\"Label_9\"]"]);
    assert_eq!(fake.labels_of("t1"), ["INBOX"]);
    assert_eq!(rows(&nimbra, cx), ["t1"]);
}
