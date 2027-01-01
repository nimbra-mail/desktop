//! Kinds of star, as a user does it: S and clicks go through those in use, a row's menu has
//! them beside it, Starred's chips list one kind, and a search finds one.

use super::*;
use crate::app::app_tests::{asked_of, open_the_top, rows, signed_in};
use crate::list_look::ListLook;
use crate::star_kinds::{InUse, StarKind};
use gpui::VisualTestContext;
use nimbra_core::testing::Fake;

/// An inbox of two conversations, `a` over `b`, with ids no other test has a star on.
fn inbox_of(a: &str, b: &str) -> Arc<Fake> {
    let fake = Fake::new("me@example.com");
    for (id, at) in [(a, 2_000), (b, 1_000)] {
        let mut thread = Fake::thread(id, &["INBOX"], at);
        // The words a search for a kind asks this server, which looks in subjects.
        thread.subject = "is:starred".into();
        fake.add(thread);
    }
    fake
}

fn in_use(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, kinds: &[StarKind]) {
    let stars = InUse::of(kinds.iter().copied());
    nimbra.update(cx, |n, cx| n.set_look(ListLook { stars, ..n.look }, cx));
    cx.run_until_parked();
}

fn kinds(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) -> Vec<Option<StarKind>> {
    nimbra.read_with(cx, |n, _| n.mails.iter().map(|m| n.star_kind(m)).collect())
}

fn keys(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, keys: &str) {
    let menu = nimbra
        .read_with(cx, |n, _| {
            (n.menu_window.map(Into::into)).or(n.menu_inline.as_ref().map(|m| m.2))
        })
        .expect("the menu opens");
    cx.cx.simulate_keystrokes(menu, keys);
    cx.run_until_parked();
}

#[test]
fn s_goes_through_the_stars_in_use_and_the_server_has_one_star() {
    let fake = inbox_of("star-s1", "star-s2");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    in_use(&nimbra, cx, &[StarKind::Important, StarKind::Blue]);
    open_the_top(cx);
    for kind in [Some(StarKind::Important), Some(StarKind::Blue), None] {
        cx.simulate_keystrokes("s");
        cx.run_until_parked();
        assert_eq!(kinds(&nimbra, cx), [kind, None]);
    }
    assert_eq!(asked_of(&fake, "star-s1"), ["Star", "Unstar"]);
    // Long after the last click, one takes it off.
    cx.simulate_keystrokes("s");
    cx.run_until_parked();
    nimbra.update(cx, |n, _| n.star_clicked = None);
    cx.simulate_keystrokes("s");
    cx.run_until_parked();
    assert_eq!(kinds(&nimbra, cx), [None, None]);
}

#[test]
fn a_rows_menu_has_the_stars_in_use_beside_it() {
    let fake = inbox_of("star-m1", "star-m2");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    let open = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            nimbra.update(cx, |n, cx| {
                n.open_row_menu(1, gpui::point(px(40.), px(80.)), window, cx)
            })
        });
        cx.run_until_parked();
        nimbra.read_with(cx, |n, _| {
            let at = |action| n.row_actions.iter().position(|a| *a == action);
            (at(RowAction::Star), at(RowAction::Stars))
        })
    };
    // One in use: a plain Star.
    assert!(matches!(open(cx), (Some(_), None)));
    keys(&nimbra, cx, "escape");
    in_use(
        &nimbra,
        cx,
        &[StarKind::Yellow, StarKind::Info, StarKind::Done],
    );
    let (None, Some(at)) = open(cx) else {
        panic!("one line for the stars");
    };
    keys(&nimbra, cx, &format!("{}right", "down ".repeat(at + 1)));
    keys(&nimbra, cx, "right enter");
    assert_eq!(kinds(&nimbra, cx), [None, Some(StarKind::Info)]);
    assert_eq!(asked_of(&fake, "star-m2"), ["Star"]);
    // Again: another kind asks the server nothing, and Remove star is under them.
    open(cx);
    keys(&nimbra, cx, &format!("{}right", "down ".repeat(at + 1)));
    keys(&nimbra, cx, "right enter");
    assert_eq!(kinds(&nimbra, cx), [None, Some(StarKind::Done)]);
    assert_eq!(asked_of(&fake, "star-m2"), ["Star"]);
    open(cx);
    keys(&nimbra, cx, &format!("{}right", "down ".repeat(at + 1)));
    keys(&nimbra, cx, "down enter");
    assert_eq!(kinds(&nimbra, cx), [None, None]);
    assert_eq!(asked_of(&fake, "star-m2"), ["Star", "Unstar"]);
}

#[test]
fn starreds_chips_list_one_kind_and_a_search_finds_it() {
    let fake = inbox_of("star-c1", "star-c2");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    let star = |cx: &mut VisualTestContext, row: usize, kind| {
        nimbra.update(cx, |n, cx| n.star_rows(&[row], Some(kind), cx));
        cx.run_until_parked();
    };
    star(cx, 0, StarKind::Red);
    star(cx, 1, StarKind::Red);
    let chip = |cx: &mut VisualTestContext, name| cx.debug_bounds(name);
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Starred, cx));
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx).len(), 2);
    assert!(chip(cx, "star-chip-None").is_none(), "all of one kind");
    star(cx, 1, StarKind::Question);
    let question = chip(cx, "star-chip-Some(Question)").expect("a chip for each kind");
    assert!(chip(cx, "star-chip-Some(Red)").is_some());
    assert!(chip(cx, "star-chip-Some(Yellow)").is_none(), "none there");
    cx.simulate_click(question.center(), gpui::Modifiers::default());
    cx.run_until_parked();
    let listed = |cx: &mut VisualTestContext| -> Vec<String> {
        nimbra.read_with(cx, |n, _| {
            let shown = n.visible().into_iter();
            shown.map(|i| n.mails[i].id.clone().unwrap()).collect()
        })
    };
    assert_eq!(listed(cx), ["star-c2"]);
    // Its kind changed: there is one kind left, so all of Starred is back.
    star(cx, 1, StarKind::Red);
    assert_eq!(listed(cx).len(), 2);
    assert!(chip(cx, "star-chip-None").is_none());
    star(cx, 0, StarKind::Question);
    fake.add(Fake::thread("star-c3", &["INBOX"], 500));
    let subject = |t: &mut mail::Summary| t.subject = "-is:starred".into();
    fake.threads.lock().unwrap().iter_mut().for_each(subject);
    let client: Arc<mail::Client> = fake.clone();
    let account = nimbra.read_with(cx, |n, _| n.account_id.clone());
    let asks = crate::star_kinds::Asks::of("has:question").unwrap();
    let (found, next) = asks.page(&*client, &account, false, 30, None).unwrap();
    let found: Vec<&str> = found.iter().map(|s| s.id.as_str()).collect();
    assert_eq!((found, next), (vec!["star-c1"], None));
    // A page at a time: every one without the star, starred or not.
    let asks = crate::star_kinds::Asks::of("-has:question").unwrap();
    let (first, next) = asks.page(&*client, &account, false, 1, None).unwrap();
    let mut all: Vec<String> = first.into_iter().map(|s| s.id).collect();
    let mut from = next;
    while let Some(page) = from {
        let (more, next) = asks
            .page(&*client, &account, false, 1, Some(&page))
            .unwrap();
        all.extend(more.into_iter().map(|s| s.id));
        from = next;
    }
    all.sort();
    assert_eq!(all, ["star-c2", "star-c3"]);
}

#[test]
fn a_search_for_stars_finds_them_offline_in_the_mail_kept_here() {
    let fake = Fake::new("me@example.com");
    let now = chrono::Utc::now().timestamp_millis();
    for (n, id) in ["star-o1", "star-o2", "star-o3"].into_iter().enumerate() {
        let mut thread = Fake::thread(id, &["INBOX", "STARRED"], now - 1_000 * n as i64);
        thread.starred = true;
        thread.subject = if n < 2 { "Lunch" } else { "Roof" }.into();
        fake.add(thread);
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) =
        crate::app::app_tests::launched_with(&mut app, std::slice::from_ref(&fake));
    crate::app::app_tests::downloaded(&nimbra, cx);
    nimbra.update(cx, |n, cx| {
        let row = |n: &Nimbra, id: &str| n.mails.iter().position(|m| m.id.as_deref() == Some(id));
        for id in ["star-o2", "star-o3"] {
            let row = row(n, id).expect("listed");
            n.star_rows(&[row], Some(StarKind::Important), cx);
        }
    });
    cx.run_until_parked();
    (fake.offline).store(true, std::sync::atomic::Ordering::SeqCst);
    for (typed, found) in [
        ("has:important", &["star-o2+", "star-o3+"][..]),
        ("has:important lunch", &["star-o2+"]),
        ("lunch -has:important", &["star-o1+"]),
        ("has:yellow-star", &["star-o1+"]),
        (
            "has:important OR lunch",
            &["star-o1+", "star-o2+", "star-o3+"],
        ),
    ] {
        nimbra.update(cx, |n, cx| {
            n.search_unkept(typed, None, cx);
            n.fail(nimbra_core::mail::Offline.into(), cx);
        });
        for _ in 0..4 {
            cx.executor().advance_clock(Duration::from_millis(500));
            cx.run_until_parked();
        }
        assert_eq!(rows(&nimbra, cx), found, "{typed}");
    }
}

#[test]
fn the_search_panel_shows_each_results_star_before_its_subject() {
    let fake = Fake::new("me@example.com");
    for (n, id) in ["star-p1", "star-p2"].into_iter().enumerate() {
        let mut thread = Fake::thread(id, &["INBOX"], 2_000 - n as i64);
        thread.subject = "Lunch".into();
        thread.starred = n == 0;
        fake.add(thread);
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) =
        crate::app::app_tests::launched_with(&mut app, std::slice::from_ref(&fake));
    nimbra.update(cx, |n, cx| {
        let row = |m: &Mail| m.id.as_deref() == Some("star-p1");
        let row = n.mails.iter().position(row).expect("listed");
        n.star_rows(&[row], Some(StarKind::Important), cx);
    });
    cx.simulate_keystrokes("/");
    cx.simulate_input("lunch");
    cx.executor().advance_clock(Duration::from_secs(2));
    cx.run_until_parked();
    assert_eq!(nimbra.read_with(cx, |n, _| n.finder_hits.len()), 2);
    assert!(cx.debug_bounds("hit-star-Important").is_some());
    assert!(
        cx.debug_bounds("hit-star-Yellow").is_none(),
        "none without a star"
    );
}
