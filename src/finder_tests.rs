//! Search, as a user does it in the app's window: `/`, words typed, the arrow keys and
//! Return in the search panel, Escape to leave the results.

use super::*;
use crate::app::app_tests::{launched_with, rows, wait};
use gpui::VisualTestContext;
use nimbra_core::testing::Fake;

/// An account whose inbox has `w1`, and whose older mail, out of the inbox, has `old`.
fn server() -> Arc<Fake> {
    let fake = Fake::new("me@work.example");
    fake.add(Fake::thread("w1", &["INBOX"], 2_000));
    fake.add(Fake::thread("old", &[], 1_000));
    fake
}

/// `/` and `words` typed, and long enough for the accounts' own search to answer.
fn search(cx: &mut VisualTestContext, words: &str) {
    cx.simulate_keystrokes("/");
    cx.simulate_input(words);
    wait(cx, Duration::from_secs(2));
}

/// The search panel's results, by thread.
fn hits(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) -> Vec<String> {
    nimbra.read_with(cx, |nimbra, _| {
        nimbra
            .finder_hits
            .iter()
            .filter_map(|hit| hit.mail.id.clone())
            .collect()
    })
}

/// The thread open in the reading pane, if any.
fn open_thread(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) -> Option<String> {
    nimbra.read_with(cx, |nimbra, _| {
        nimbra.opened.as_ref()?;
        nimbra.mails.get(nimbra.selected)?.id.clone()
    })
}

#[test]
fn the_panel_offers_mail_found_on_the_server_and_return_lists_all_of_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server()]);
    search(cx, "Subject old");
    // Out of the inbox, so found by the account's search, not in the list.
    assert_eq!(hits(&nimbra, cx), ["old"]);
    assert_eq!(rows(&nimbra, cx), ["w1"]);
    // Return on the first row, "See all results": the results are the list.
    cx.simulate_keystrokes("enter");
    wait(cx, Duration::from_secs(1));
    let (open, mailbox) = nimbra.read_with(cx, |n, _| (n.finder_open, n.mailbox.base()));
    assert!(!open, "the panel closes");
    assert!(mailbox == View::Search);
    assert_eq!(rows(&nimbra, cx), ["old"]);
    let recent = nimbra.read_with(cx, |n, _| n.settings.recent_searches.clone());
    assert_eq!(recent, ["Subject old"]);
}

#[test]
fn a_result_picked_with_the_arrow_keys_opens_though_it_is_not_the_first() {
    let fake = server();
    fake.add(Fake::thread("older", &[], 500));
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[fake]);
    search(cx, "Subject old");
    assert_eq!(hits(&nimbra, cx), ["old", "older"]);
    // Past "See all results" and the first result, to the second.
    cx.simulate_keystrokes("down down enter");
    wait(cx, Duration::from_secs(1));
    assert_eq!(open_thread(&nimbra, cx).as_deref(), Some("older"));
}

#[test]
fn escape_leaves_the_results_for_the_inbox() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server()]);
    search(cx, "Subject old");
    cx.simulate_keystrokes("enter");
    wait(cx, Duration::from_secs(1));
    assert_eq!(rows(&nimbra, cx), ["old"]);
    cx.simulate_keystrokes("escape");
    wait(cx, Duration::from_secs(1));
    let mailbox = nimbra.read_with(cx, |n, _| n.mailbox.base());
    assert!(mailbox == View::Inbox);
    assert_eq!(rows(&nimbra, cx), ["w1"]);
}
