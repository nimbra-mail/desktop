//! An account whose inbox categories are turned off while one is open under All inboxes:
//! All inboxes opens in its place, whether or not the servers answer.

use super::super::app_tests::{launched_after, left_on_all_inboxes, rows, wait};
use super::*;
use nimbra_core::settings::CategoryStyle;
use nimbra_core::testing::Fake;
use std::sync::atomic::Ordering::SeqCst;

/// Three accounts with a message in People each, and People open under All inboxes.
fn people_open(
    app: &mut gpui::TestAppContext,
) -> (
    super::super::app_tests::OneApp,
    Vec<String>,
    Entity<Nimbra>,
    [Arc<Fake>; 3],
    &mut gpui::VisualTestContext,
) {
    let servers = ["work", "home", "club"].map(|id| {
        let fake = Fake::new(&format!("me@{id}.example"));
        fake.add(Fake::thread(id, &["INBOX", "CATEGORY_PERSONAL"], 1_000));
        fake
    });
    let (one, ids, nimbra, cx) = launched_after(app, &servers, |ids| left_on_all_inboxes(&ids[0]));
    nimbra.update(cx, |n, cx| {
        for id in &ids {
            let on = CategoryStyle::Categories;
            n.settings.inbox_categories.insert(id.clone(), on);
        }
        n.select_mailbox(View::every(View::Primary), cx);
    });
    wait(cx, Duration::from_secs(1));
    assert_eq!(sorted(&nimbra, cx), ["club", "home", "work"]);
    (one, ids, nimbra, servers, cx)
}

fn sorted(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> Vec<String> {
    let mut rows = rows(nimbra, cx);
    rows.sort();
    rows
}

#[test]
fn a_category_turned_off_opens_all_inboxes_in_its_place() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, servers, cx) = people_open(&mut app);
    for server in &servers {
        server.offline.store(true, SeqCst);
    }
    nimbra.update(cx, |n, cx| {
        n.set_categories(&ids[2], CategoryStyle::Off, cx);
        n.reload(cx);
    });
    wait(cx, Duration::from_secs(60));
    let mailbox = nimbra.read_with(cx, |n, _| n.mailbox);
    assert_eq!(mailbox, View::ALL_INBOXES);
    assert_eq!(sorted(&nimbra, cx), ["club", "home", "work"]);
    // Opened again with no server to ask: nothing kept has its mail.
    nimbra.update(cx, |n, cx| n.select_mailbox(View::every(View::Primary), cx));
    wait(cx, Duration::from_secs(60));
    let listed = sorted(&nimbra, cx);
    assert!(!listed.contains(&"club".to_string()), "{listed:?}");
}

#[test]
fn a_category_turned_off_for_one_without_it_open_changes_only_what_is_kept() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, _, cx) = people_open(&mut app);
    nimbra.update(cx, |n, cx| {
        let people = View::every(View::Primary);
        let lists = vec![(people, Vec::new()), (View::ALL_INBOXES, Vec::new())];
        let kept = spaces::SpaceLists {
            lists,
            all_inboxes_whole: false,
        };
        n.space_lists.insert("other".into(), kept);
        let pages = HashMap::from([(ids[0].clone(), "next".to_string())]);
        n.all_next.insert(people, pages);
        // One that never had it gets other categories: nothing of People goes.
        let styles = &mut n.settings.inbox_categories;
        styles.insert(ids[2].clone(), CategoryStyle::Off);
        n.set_categories(&ids[2], CategoryStyle::ImportantOther, cx);
        assert_eq!(n.mailbox, people);
        assert!(n.all_next.contains_key(&people));
        assert_eq!(n.space_lists["other"].lists.len(), 2);
        // It gets People as well: still open, and what was kept of it goes.
        n.set_categories(&ids[2], CategoryStyle::Categories, cx);
        assert_eq!(n.mailbox, people);
        assert!(n.cache.contains_key(&View::ALL_INBOXES));
        assert!(!n.all_next.contains_key(&people) && !n.every_reached.contains_key(&people));
        let left: Vec<View> = n.space_lists["other"].lists.iter().map(|l| l.0).collect();
        assert_eq!(left, [View::ALL_INBOXES]);
    });
}

#[test]
fn a_category_turned_off_is_not_brought_back_with_an_account() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, servers, cx) = people_open(&mut app);
    nimbra.update(cx, |n, cx| n.switch_account(ids[1].clone(), cx));
    wait(cx, Duration::from_secs(5));
    for server in &servers {
        server.offline.store(true, SeqCst);
    }
    nimbra.update(cx, |n, cx| {
        n.set_categories(&ids[2], CategoryStyle::Off, cx)
    });
    nimbra.update(cx, |n, cx| n.switch_account(ids[0].clone(), cx));
    wait(cx, Duration::from_secs(60));
    nimbra.update(cx, |n, cx| n.select_mailbox(View::every(View::Primary), cx));
    wait(cx, Duration::from_secs(60));
    let listed = sorted(&nimbra, cx);
    assert!(!listed.contains(&"club".to_string()), "{listed:?}");
}
