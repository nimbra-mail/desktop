//! Set up a phone, as a user and a phone do it: opened from the palette, accounts turned off,
//! the code scanned (`nimbra_core::phone_setup::receive`, over loopback), the window closed.

use std::sync::atomic::AtomicBool;

use gpui::{VisualTestContext, WindowHandle};
use nimbra_core::backup::Backup;
use nimbra_core::phone_setup::{SetupError, receive};

use super::*;
use crate::app::a11y_tests::{A11yTree, press, redraw, screen_reader_on};
use crate::app::app_tests::{OneApp, launched_with, server_with, wait};

/// This computer's code with loopback as its only address. The offer listens on every
/// interface, so the tests need nothing of the network.
fn over_loopback(code: &str) -> String {
    let (rest, _) = code.rsplit_once(':').expect("a code ends with addresses");
    format!("{rest}:127.0.0.1")
}

/// A phone that scans `code`, on a thread of its own.
fn scan(code: String) -> std::thread::JoinHandle<Result<Vec<u8>, SetupError>> {
    std::thread::spawn(move || receive(&code, "Camille’s phone", &AtomicBool::new(false)))
}

/// Waits for the offer's own thread, two seconds at most.
fn until(done: impl Fn() -> bool) {
    for _ in 0..200 {
        if done() {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("the offer never got there");
}

/// The phone gives up at once: whether anything still answers at `code`.
fn answers(code: &str) -> bool {
    let port: u16 = over_loopback(code)
        .split(':')
        .nth(3)
        .and_then(|port| port.parse().ok())
        .expect("a port");
    let address = std::net::SocketAddr::from(([127, 0, 0, 1], port));
    std::net::TcpStream::connect_timeout(&address, Duration::from_millis(500)).is_ok()
}

const WORK: &str = "me@work.example";
const HOME: &str = "me@home.example";

/// The app with two accounts, and the window as the palette opens it.
fn opened(
    app: &mut gpui::TestAppContext,
) -> (
    OneApp,
    Vec<String>,
    Entity<Nimbra>,
    WindowHandle<PhoneSetup>,
    VisualTestContext,
) {
    let servers = [server_with(WORK, "w1"), server_with(HOME, "h1")];
    let (one, ids, nimbra, cx) = launched_with(app, &servers);
    // What each account has of its own, named after it.
    nimbra.update(cx, |n, _| {
        for (id, whose) in ids.iter().zip(["work", "home"]) {
            let signature = n.settings.add_signature(id).expect("a signature");
            for kept in &mut n.settings.signatures {
                if kept.id == signature {
                    kept.name = format!("{whose}-signature");
                    kept.html = format!("<p>{whose}-regards</p>");
                    kept.shared = whose == "home";
                }
            }
            // Folded in its own tree and in All inboxes', and put in order there.
            let folds = &mut n.settings.collapsed;
            folds.push(format!("fold:labels:{id}:{whose}-label"));
            folds.push(format!("fold:labels:every:{whose}-label"));
            let order = n.settings.sidebar_order.entry("labels:every".into());
            order.or_default().push(format!("{whose}-label"));
        }
    });
    for (id, whose) in ids.iter().zip(["work", "home"]) {
        crate::notes::set(id, "t1", &format!("{whose}-note"), "");
        let store = nimbra
            .read_with(cx, |n, _| n.store_of(id))
            .expect("the account's store");
        let filter = nimbra_core::filters::Filter {
            query: format!("from:{whose}-shop"),
            star: true,
            ..Default::default()
        };
        nimbra_core::filters::save(&store, filter).expect("a filter");
    }
    cx.simulate_keystrokes("secondary-k");
    cx.simulate_input("set up a phone");
    cx.run_until_parked();
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    let window = nimbra
        .read_with(cx, |n, _| n.phone_window)
        .expect("the window opens");
    let phone_cx = VisualTestContext::from_window(window.into(), &cx.cx);
    (one, ids, nimbra, window, phone_cx)
}

fn code(window: WindowHandle<PhoneSetup>, cx: &mut VisualTestContext) -> String {
    window
        .read_with(cx, |phone, _| {
            let offer = phone.share.offer.as_ref();
            offer.expect("an offer").code().to_string()
        })
        .expect("the window is open")
}

fn shown(window: WindowHandle<PhoneSetup>, cx: &mut VisualTestContext) -> Shown {
    window
        .read_with(cx, |phone, _| phone.shown.clone())
        .expect("the window is open")
}

/// What a phone that scans `code` gets, the app going on meanwhile.
fn received(code: &str, cx: &mut VisualTestContext) -> Vec<u8> {
    let phone = scan(over_loopback(code));
    while !phone.is_finished() {
        cx.run_until_parked();
        std::thread::sleep(Duration::from_millis(5));
    }
    phone.join().unwrap().expect("the settings")
}

/// The window looks at its offer until it says it is sent.
fn until_sent(window: WindowHandle<PhoneSetup>, cx: &mut VisualTestContext) {
    for _ in 0..200 {
        wait(cx, LOOK);
        if matches!(shown(window, cx), Shown::Sent { .. }) {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("never sent: {:?}", shown(window, cx));
}

#[test]
fn an_account_turned_off_leaves_nothing_of_it_in_what_the_phone_gets() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, _, window, mut cx) = opened(&mut app);
    let cx = &mut cx;
    let before = code(window, cx);
    window.update(cx, |phone, _, cx| phone.flip(1, cx)).unwrap();
    cx.run_until_parked();
    assert_eq!(code(window, cx), before, "the code stays");
    let bytes = received(&before, cx);
    let text = String::from_utf8(bytes.clone()).unwrap();
    for work in [
        WORK,
        "work-signature",
        "work-regards",
        "work-note",
        "work-label",
        "work-shop",
    ] {
        assert!(text.contains(work), "{work} goes");
    }
    // Its signature was every account's: it still stays.
    assert!(!text.contains("home"), "nothing of the other account goes");

    // Of the app's own part, only what a phone reads.
    let backup = Backup::read(&bytes).unwrap();
    let parts: Vec<&str> = backup.app.keys().map(String::as_str).collect();
    assert_eq!(parts, ["list", "notes"]);

    until_sent(window, cx);
    screen_reader_on(cx);
    let tree = A11yTree::of(cx);
    let list = tree.expect("List", "Accounts");
    let sent: Vec<_> = tree
        .children(&list)
        .iter()
        .map(|row| {
            (
                row.label().map(str::to_string),
                row.description().map(str::to_string),
            )
        })
        .collect();
    assert_eq!(sent, [(Some(WORK.into()), Some("Sent".into()))]);
    let said = tree
        .with_role("Status")
        .into_iter()
        .find(|n| n.element_id().as_deref() == Some("phone-setup-news"))
        .expect("the news");
    assert_eq!(said.live(), Some("Polite"));
    let said = said.label().unwrap().to_string();
    assert!(said.contains("Continue on “Camille’s phone”."), "{said}");
}

#[test]
fn every_account_goes_unless_it_is_turned_off() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, _, window, mut cx) = opened(&mut app);
    let code = code(window, &mut cx);
    let backup = Backup::read(&received(&code, &mut cx)).unwrap();
    let emails: Vec<_> = backup.accounts.iter().map(|a| a.email.as_str()).collect();
    assert_eq!(emails, [WORK, HOME]);
}

#[test]
fn an_export_that_comes_back_late_never_replaces_a_newer_choice() {
    let offer = open_offer().unwrap();
    let code = over_loopback(offer.code());
    let mut share = Share {
        offer: Some(offer),
        ..Default::default()
    };
    let export = |undo_send| {
        let settings = nimbra_core::settings::Settings {
            undo_send,
            ..Default::default()
        };
        nimbra_core::backup::export(&settings, Default::default()).unwrap()
    };
    let everyone = share.choose();
    assert!(share.ready(everyone, vec!["a".into(), "b".into()], export(5)));
    // B turned off, on, and off again: three exports, back in any order.
    let (first, second, third) = (share.choose(), share.choose(), share.choose());
    assert!(!share.ready(second, vec!["a".into(), "b".into()], export(10)));
    // A phone that scans now waits: neither the export before nor a late one is given.
    let phone = scan(code);
    std::thread::sleep(Duration::from_millis(300));
    assert!(!phone.is_finished(), "it waits for the last choice");
    assert!(share.ready(third, vec!["a".into()], export(20)));
    assert!(!share.ready(first, vec!["a".into(), "b".into()], export(10)));
    let got = Backup::read(&phone.join().unwrap().unwrap()).unwrap();
    assert_eq!(got.preferences.undo_send, Some(20));
    until(|| share.offer.as_ref().unwrap().taken().is_some());
    assert_eq!(share.sent(), ["a"]);
    // A choice made too late: the list still says what the phone has.
    let late = share.choose();
    share.ready(late, vec!["b".into()], export(30));
    assert_eq!(share.sent(), ["a"]);
}

#[test]
fn an_export_for_a_code_that_is_gone_is_not_given_to_the_next_one() {
    let mut share = Share {
        offer: open_offer(),
        ..Default::default()
    };
    let late = share.choose();
    share.offer = open_offer();
    let now = share.choose();
    assert!(!share.ready(late, Vec::new(), Vec::new()));
    assert!(share.ready(now, Vec::new(), Vec::new()));
}

#[test]
fn escape_closes_the_window_and_the_code_no_longer_answers() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, window, mut cx) = opened(&mut app);
    let code = code(window, &mut cx);
    assert!(answers(&code));
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(nimbra.read_with(&cx.cx, |n, _| n.phone_window.is_none()));
    // It stops listening at its next look, a moment later.
    let until = std::time::Instant::now() + Duration::from_secs(5);
    while answers(&code) {
        assert!(std::time::Instant::now() < until, "still listening");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn the_window_is_drawn_again_only_when_what_it_says_changes() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, _, window, mut cx) = opened(&mut app);
    let drawn = Rc::new(std::cell::Cell::new(0));
    let count = drawn.clone();
    let entity = window.root(&mut cx).unwrap();
    let _seen = cx.update(|_, cx| cx.observe(&entity, move |_, _| count.set(count.get() + 1)));
    // Looked at twenty times within one second of the real clock, which the offer goes by.
    let started = std::time::Instant::now();
    for _ in 0..20 {
        wait(&mut cx, LOOK);
    }
    let seconds = started.elapsed().as_secs() + 1;
    assert!(drawn.get() <= seconds, "{} in {seconds} s", drawn.get());
}

#[test]
fn a_spent_code_gives_way_to_a_new_one_that_keeps_the_choice() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, _, window, mut cx) = opened(&mut app);
    let cx = &mut cx;
    let first = code(window, cx);
    window
        .update(cx, |phone, _, cx| {
            phone.flip(0, cx);
            phone.share.offer.as_ref().unwrap().close();
        })
        .unwrap();
    wait(cx, LOOK);
    assert_eq!(shown(window, cx), Shown::Expired);
    screen_reader_on(cx);
    let tree = A11yTree::of(cx);
    tree.expect("Heading", "This code has expired.");
    assert_eq!(
        tree.expect("Status", "This code has expired.").live(),
        Some("Polite")
    );
    // The spent code is no longer announced as one to scan.
    assert!(tree.with_role("Image").is_empty());
    press(cx, &tree.expect("Button", "New code"));
    cx.run_until_parked();
    assert!(matches!(shown(window, cx), Shown::Code { .. }));
    assert_ne!(code(window, cx), first);
    let chosen = window.read_with(cx, |phone, _| phone.chosen()).unwrap();
    assert_eq!(chosen, [ids[1].clone()]);
    // Escape still closes it: the keyboard was on a button that is gone.
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(window.read_with(cx, |_, _| ()).is_err());
}

#[test]
fn settings_the_phone_never_confirmed_are_not_said_to_be_there() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, _, window, mut cx) = opened(&mut app);
    let cx = &mut cx;
    let first = code(window, cx);
    window
        .update(cx, |phone, _, _| {
            // The phone refuses what it gets: it leaves without a word.
            let offer = phone.share.offer.as_ref().unwrap();
            offer.put(b"not settings".to_vec());
        })
        .unwrap();
    assert!(scan(first.clone()).join().unwrap().is_err());
    until(|| !answers(&first));
    wait(cx, LOOK);
    assert_eq!(shown(window, cx), Shown::Unconfirmed);
    screen_reader_on(cx);
    let tree = A11yTree::of(cx);
    tree.expect("Heading", "The connection was lost.");
    press(cx, &tree.expect("Button", "New code"));
    cx.run_until_parked();
    assert!(matches!(shown(window, cx), Shown::Code { .. }));
    assert_ne!(code(window, cx), first);
}

#[test]
fn a_screen_reader_hears_the_switches_and_never_the_code() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, _, window, mut cx) = opened(&mut app);
    let cx = &mut cx;
    screen_reader_on(cx);
    let tree = A11yTree::of(cx);
    tree.expect("Dialog", "Set up a phone");
    tree.expect("Heading", "Scan this code with your phone");
    tree.expect("Image", "QR code to scan with your phone");
    tree.expect("Label", "2 accounts and your settings. No passwords.");
    // Said once by the title, not each second.
    assert!(tree.with_role("Status").is_empty());
    let said = tree.dump();
    let code = code(window, cx);
    for part in code.split(':').filter(|part| part.len() > 1) {
        assert!(!said.contains(part), "the code is in the tree");
    }
    let home = tree.expect("Switch", HOME);
    assert_eq!(home.toggled(), Some("True"));
    press(cx, &home);
    redraw(cx);
    let tree = A11yTree::of(cx);
    assert_eq!(tree.expect("Switch", HOME).toggled(), Some("False"));
    tree.expect("Label", "1 account and your settings. No passwords.");
    let chosen = window.read_with(cx, |phone, _| phone.chosen()).unwrap();
    assert_eq!(chosen, [ids[0].clone()]);
}

#[test]
fn the_keyboard_goes_through_the_switches_to_close() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, _, _, mut cx) = opened(&mut app);
    let cx = &mut cx;
    screen_reader_on(cx);
    let mut stops = Vec::new();
    for _ in 0..3 {
        cx.simulate_keystrokes("tab");
        redraw(cx);
        let focused = A11yTree::of(cx).focused().expect("a focused control");
        stops.push(focused.label().unwrap_or_default().to_string());
    }
    assert_eq!(stops, [WORK, HOME, "Close"]);
    cx.simulate_keystrokes("shift-tab");
    redraw(cx);
    assert_eq!(A11yTree::of(cx).focused().unwrap().label(), Some(HOME));
}

#[test]
fn settings_opens_the_same_window_and_only_one() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, window, mut cx) = opened(&mut app);
    let code_before = code(window, &mut cx);
    nimbra.update(&mut cx, |n, cx| n.open_phone_setup(cx));
    cx.run_until_parked();
    let again = nimbra.read_with(&cx.cx, |n, _| n.phone_window).unwrap();
    assert_eq!(again.window_id(), window.window_id());
    assert_eq!(code(window, &mut cx), code_before, "a live code stays");
}

#[test]
fn the_time_left_reads_as_minutes_and_seconds() {
    assert_eq!(clock(120), "2:00");
    assert_eq!(clock(112), "1:52");
    assert_eq!(clock(5), "0:05");
}
