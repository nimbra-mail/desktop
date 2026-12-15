//! The app itself in GPUI's test app: `Nimbra` in a window of its own, on the sample mail
//! or signed in to a mail server in memory (`nimbra_core::testing::Fake`), with its files in
//! the tests' folders and its secrets in the tests' keychain (`folders::sandbox`). Nothing
//! reaches the network, the keychain or the user's own settings.

use super::*;
use nimbra_core::testing::Fake;
use std::sync::{Mutex, MutexGuard};

/// Held by a test while its app is open: the app's files are the run's (its settings, its
/// stores), so one app at a time, each on folders as a new install has them.
pub(super) type OneApp = MutexGuard<'static, ()>;

/// The app's window, as `main` opens it, on the sample mail.
pub(super) fn open(
    app: &mut gpui::TestAppContext,
) -> (OneApp, Entity<Nimbra>, &mut gpui::VisualTestContext) {
    let one = one_app();
    app.update(crate::apply_shortcuts);
    let (nimbra, cx) = app.add_window_view(|window, cx| {
        let nimbra = Nimbra::new(cx);
        window.focus(&nimbra.focus_handle(), cx);
        nimbra
    });
    cx.run_until_parked();
    (one, nimbra, cx)
}

/// Waits for the app open before (`OneApp`), then empties the tests' folders, once what
/// it handed over to be written is on disk.
fn one_app() -> OneApp {
    static ONE: Mutex<()> = Mutex::new(());
    let one = ONE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let dir = crate::folders::sandbox();
    crate::settings::flush();
    crate::store::flush(std::time::Instant::now() + Duration::from_secs(3));
    for folder in ["data", "cache"] {
        let folder = dir.join(folder);
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("the tests' folders");
    }
    one
}

/// The app's window signed in to `fake`'s account, as it is at launch once the keychain
/// answered with its sign-in (`connected`).
pub(super) fn signed_in(
    app: &mut gpui::TestAppContext,
    fake: Arc<Fake>,
) -> (OneApp, Entity<Nimbra>, &mut gpui::VisualTestContext) {
    let (one, nimbra, cx) = open(app);
    nimbra.update(cx, |nimbra, cx| {
        let id = mail::new_account_id().expect("an account id");
        nimbra.settings.accounts.push(crate::settings::AccountRef {
            nickname: String::new(),
            color: None,
            id: id.clone(),
            email: fake.email.clone(),
            name: String::new(),
            servers: None,
            oauth: None,
            aliases: Vec::new(),
            jmap: None,
            own: Default::default(),
        });
        nimbra.reset_account(id.clone(), cx);
        let generation = nimbra.account_gen;
        nimbra.connected(
            generation,
            &id,
            Ok(Some(fake as Arc<mail::Client>)),
            false,
            cx,
        );
    });
    cx.run_until_parked();
    (one, nimbra, cx)
}

#[test]
fn the_app_opens_on_the_sample_mail() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    let (demo, rows, accounts) = nimbra.read_with(cx, |nimbra, _| {
        let accounts = nimbra.settings.accounts.len();
        (nimbra.is_demo(), nimbra.mails.len(), accounts)
    });
    assert_eq!(
        accounts, 0,
        "a new install, whatever the app before it signed in to"
    );
    assert!(demo, "no account in the tests' folders: the sample mail");
    assert!(rows > 0);
}

#[test]
fn j_and_k_move_through_the_list() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    let first = nimbra.read_with(cx, |nimbra, _| nimbra.selected);
    cx.simulate_keystrokes("j");
    let next = nimbra.read_with(cx, |nimbra, _| nimbra.selected);
    assert_ne!(next, first);
    cx.simulate_keystrokes("k");
    assert_eq!(nimbra.read_with(cx, |nimbra, _| nimbra.selected), first);
}

#[test]
fn e_marks_the_open_thread_done() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    let before = nimbra.read_with(cx, |nimbra, _| nimbra.visible().len());
    cx.simulate_keystrokes("e");
    cx.run_until_parked();
    assert_eq!(
        nimbra.read_with(cx, |nimbra, _| nimbra.visible().len()),
        before - 1
    );
}

#[test]
fn c_opens_the_composer() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    cx.simulate_keystrokes("c");
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |nimbra, _| nimbra.compose.is_some()));
}

#[test]
fn signed_in_the_inbox_lists_the_accounts_mail() {
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("t1", &["INBOX", "UNREAD"], 2_000));
    fake.add(Fake::thread("t2", &["INBOX"], 1_000));
    fake.add(Fake::thread("t3", &["SENT"], 3_000));
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake);
    let (ready, ids) = nimbra.read_with(cx, |nimbra, _| {
        let ids: Vec<String> = nimbra
            .visible()
            .into_iter()
            .filter_map(|row| nimbra.mails[row].id.clone())
            .collect();
        (matches!(nimbra.status, Status::Ready), ids)
    });
    assert!(ready, "signed in, and the inbox listed");
    assert_eq!(ids, ["t1", "t2"]);
}

/// A new message, written as a user does: `c`, the address, Tab past the "Cc Bcc" button
/// to the subject, Tab to the text.
fn write_new(cx: &mut gpui::VisualTestContext, to: &str, subject: &str, text: &str) {
    cx.simulate_keystrokes("c");
    cx.simulate_input(to);
    cx.simulate_keystrokes("tab tab");
    cx.simulate_input(subject);
    cx.simulate_keystrokes("tab");
    cx.simulate_input(text);
    cx.run_until_parked();
}

/// Lets `time` pass on the app's clock, and what it started run.
fn wait(cx: &mut gpui::VisualTestContext, time: Duration) {
    cx.executor().advance_clock(time);
    cx.run_until_parked();
}

/// How long a sent message can be taken back (Settings › Composing).
fn undo_time(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> Duration {
    nimbra.read_with(cx, |nimbra, _| {
        crate::outbox::undo_delay(nimbra.settings.undo_send)
    })
}

/// (to, subject, text) of each message the server took.
fn sent(fake: &Fake) -> Vec<(String, String, String)> {
    fake.sent
        .lock()
        .unwrap()
        .iter()
        .map(|mail| (mail.to.clone(), mail.subject.clone(), mail.body.clone()))
        .collect()
}

fn mira() -> Vec<(String, String, String)> {
    vec![(
        "mira@example.com".into(),
        "Lunch".into(),
        "See you at noon".into(),
    )]
}

#[test]
fn a_message_sent_reaches_the_server_once_it_can_no_longer_be_taken_back() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    cx.simulate_keystrokes("cmd-enter");
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |nimbra, _| nimbra.compose.is_none()));
    assert!(sent(&fake).is_empty(), "it can still be taken back");
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo);
    assert_eq!(sent(&fake), mira());
}

#[test]
fn undo_brings_the_message_back_and_nothing_is_sent() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    cx.simulate_keystrokes("cmd-enter");
    cx.run_until_parked();
    cx.simulate_keystrokes("cmd-z");
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo * 2);
    assert!(sent(&fake).is_empty());
    let subject = nimbra.read_with(cx, |nimbra, cx| {
        let composer = nimbra.compose.as_ref()?;
        Some(composer.subject.read(cx).text())
    });
    assert_eq!(subject.as_deref(), Some("Lunch"));
}

#[test]
fn offline_a_message_waits_and_goes_once_the_server_answers_again() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    fake.offline
        .store(true, std::sync::atomic::Ordering::SeqCst);
    cx.simulate_keystrokes("cmd-enter");
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo);
    let (offline, waiting) = nimbra.read_with(cx, |nimbra, _| (nimbra.offline, nimbra.queue.len()));
    assert!(offline);
    assert_eq!(waiting, 1, "it waits to be sent");
    assert!(sent(&fake).is_empty());
    fake.offline
        .store(false, std::sync::atomic::Ordering::SeqCst);
    wait(cx, crate::outbox::RETRY_EVERY);
    assert_eq!(sent(&fake), mira());
    let (offline, waiting) = nimbra.read_with(cx, |nimbra, _| (nimbra.offline, nimbra.queue.len()));
    assert!(!offline);
    assert_eq!(waiting, 0);
}

#[test]
fn a_draft_deleted_elsewhere_comes_back_to_be_sent_again_as_a_new_message() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    // Saved as a draft as it is written.
    wait(cx, Duration::from_secs(5));
    assert_eq!(fake.drafts.lock().unwrap().len(), 1, "saved as a draft");
    fake.drafts.lock().unwrap().clear();
    cx.simulate_keystrokes("cmd-enter");
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo);
    assert!(sent(&fake).is_empty());
    let (error, draft) = nimbra.read_with(cx, |nimbra, _| {
        let composer = nimbra.compose.as_ref();
        (
            composer.and_then(|c| c.error.clone()),
            composer.and_then(|c| c.draft_id.clone()),
        )
    });
    assert_eq!(error, Some(super::composer::draft_gone_on_send()));
    assert_eq!(draft, None, "sent again, it goes as a new message");
}

#[test]
fn a_message_sent_later_goes_at_the_first_check_once_it_is_due() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    // Due as soon as it is in the list (the schedule is read on the system's clock).
    let now = chrono::Utc::now().timestamp_millis();
    nimbra.update(cx, |nimbra, cx| nimbra.schedule_send(now, cx));
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |nimbra, _| nimbra.compose.is_none()));
    wait(cx, Duration::from_secs(20));
    assert_eq!(sent(&fake), mira());
    assert!(nimbra.read_with(cx, |nimbra, _| nimbra.scheduled.is_empty()));
}
