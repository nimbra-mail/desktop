//! Moving a conversation into a folder of another account (`move_across.rs`): every message
//! is put there first, and only then is the conversation trashed where it was (in GPUI's
//! test app, with two servers in memory, as `bulk_tests`).

use super::app_tests::{rows, server_with};
use super::bulk_tests::both_connected;
use super::move_across::Across;
use super::*;
use nimbra_core::testing::Fake;
use std::sync::atomic::Ordering;

const RAW: &[u8] = b"Message-ID: <w1@work.example>\r\nSubject: Offers\r\n\r\nText\r\n";

/// `w1` at work, shown, with its message as the server has it, and `h1` at home.
fn work_and_home() -> [Arc<Fake>; 2] {
    let servers = [
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    ];
    let mut originals = servers[0].originals.lock().unwrap();
    originals.insert("w1-1".into(), RAW.to_vec());
    drop(originals);
    servers
}

fn home_inbox(ids: &[String]) -> Across {
    Across {
        account: ids[1].clone(),
        label: "INBOX".into(),
        name: "Inbox".into(),
        copy: false,
    }
}

#[test]
fn a_conversation_is_put_in_the_other_account_then_trashed_in_its_own() {
    let servers = work_and_home();
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = both_connected(&mut app, &servers);
    assert_eq!(rows(&nimbra, cx), ["w1"]);
    nimbra.update(cx, |n, cx| n.move_across(home_inbox(&ids), cx));
    cx.run_until_parked();
    let [work, home] = &servers;
    let imported = home.imported.lock().unwrap().clone();
    assert_eq!(imported.len(), 1);
    assert_eq!(imported[0].label, "INBOX");
    assert_eq!(imported[0].raw, RAW);
    assert_eq!(work.asked(), [("w1".to_string(), "Trash".to_string())]);
    assert!(home.asked().is_empty());
    assert!(rows(&nimbra, cx).is_empty());
}

/// What the other account does not take stays where it is, untouched.
#[test]
fn a_conversation_the_other_account_refuses_stays() {
    let servers = work_and_home();
    servers[1].refuses_import.store(true, Ordering::SeqCst);
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = both_connected(&mut app, &servers);
    nimbra.update(cx, |n, cx| n.move_across(home_inbox(&ids), cx));
    cx.run_until_parked();
    assert!(servers[1].imported.lock().unwrap().is_empty());
    assert!(servers[0].asked().is_empty());
    assert_eq!(rows(&nimbra, cx), ["w1"]);
    let said = nimbra
        .read_with(cx, |n, _| n.notice.clone())
        .expect("a notice");
    assert!(said.contains("me@home.example"), "{said}");
}

/// Move to offers the other account's folders, its inbox first, never the own account's.
#[test]
fn the_other_accounts_folders_are_offered() {
    let servers = work_and_home();
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = both_connected(&mut app, &servers);
    let places = nimbra.read_with(cx, |n, _| n.across_places());
    assert_eq!(places.len(), 1, "{places:?}");
    assert_eq!(places[0].0, "me@home.example");
    assert_eq!(places[0].1[0], home_inbox(&ids));
}

/// A copy is put in the other account, and the conversation is left as it is.
#[test]
fn a_copy_leaves_the_conversation_where_it_is() {
    let servers = work_and_home();
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = both_connected(&mut app, &servers);
    let copy = Across {
        copy: true,
        ..home_inbox(&ids)
    };
    nimbra.update(cx, |n, cx| n.move_across(copy, cx));
    cx.run_until_parked();
    let imported = servers[1].imported.lock().unwrap().clone();
    assert_eq!(imported.len(), 1);
    assert_eq!(imported[0].raw, RAW);
    assert!(servers[0].asked().is_empty(), "nothing is trashed");
    assert_eq!(rows(&nimbra, cx), ["w1"]);
}

/// Dropped on the other account's row in the sidebar: the bar lists that account's folders
/// alone, and the one picked takes the conversation.
#[test]
fn a_drop_on_the_other_accounts_row_asks_for_one_of_its_folders() {
    let servers = work_and_home();
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = both_connected(&mut app, &servers);
    let home = ids[1].clone();
    cx.update(|window, cx| {
        nimbra.update(cx, |n, cx| {
            let dragged = n.dragged_threads(0, false).expect("its card");
            n.drop_threads(&dragged, View::Inbox, Some(&home), window, cx)
        })
    });
    cx.run_until_parked();
    let (open, mode, first) = nimbra.read_with(cx, |n, _| {
        let first = n.palette_rows.first().map(|row| row.run.clone());
        (n.palette, n.palette_mode, first)
    });
    assert!(open);
    assert_eq!(mode, palette::PaletteMode::Into);
    assert_eq!(
        first,
        Some(palette::PaletteRun::MoveAcross(home_inbox(&ids)))
    );
    assert!(
        servers[0].asked().is_empty(),
        "nothing moves before a folder is picked"
    );
    nimbra.update(cx, |n, cx| n.run_palette(cx));
    cx.run_until_parked();
    assert_eq!(servers[1].imported.lock().unwrap().len(), 1);
    assert_eq!(
        servers[0].asked(),
        [("w1".to_string(), "Trash".to_string())]
    );
    assert!(rows(&nimbra, cx).is_empty());
}

/// Dropped on its own account's row, a conversation still only goes back to its inbox.
#[test]
fn a_drop_on_its_own_accounts_row_opens_no_picker() {
    let servers = work_and_home();
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = both_connected(&mut app, &servers);
    let work = ids[0].clone();
    cx.update(|window, cx| {
        nimbra.update(cx, |n, cx| {
            let dragged = n.dragged_threads(0, false).expect("its card");
            n.drop_threads(&dragged, View::Inbox, Some(&work), window, cx)
        })
    });
    cx.run_until_parked();
    assert!(!nimbra.read_with(cx, |n, _| n.palette));
    assert!(servers[1].imported.lock().unwrap().is_empty());
}

/// Several picked at once: each is put in the other account, and all are trashed together.
#[test]
fn several_conversations_go_at_once() {
    let servers = work_and_home();
    servers[0].add(Fake::thread("w2", &["INBOX"], 2_000));
    let second = b"Message-ID: <w2@work.example>\r\nSubject: More\r\n\r\nText\r\n";
    let mut originals = servers[0].originals.lock().unwrap();
    originals.insert("w2-1".into(), second.to_vec());
    drop(originals);
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = both_connected(&mut app, &servers);
    assert_eq!(rows(&nimbra, cx).len(), 2);
    nimbra.update(cx, |n, cx| {
        n.targets_for = Some(vec![0, 1]);
        n.move_across(home_inbox(&ids), cx);
        n.targets_for = None;
    });
    cx.run_until_parked();
    let mut raws: Vec<Vec<u8>> = servers[1]
        .imported
        .lock()
        .unwrap()
        .iter()
        .map(|one| one.raw.clone())
        .collect();
    raws.sort();
    assert_eq!(raws, [RAW.to_vec(), second.to_vec()]);
    let mut trashed = servers[0].asked();
    trashed.sort();
    assert_eq!(
        trashed,
        [
            ("w1".to_string(), "Trash".to_string()),
            ("w2".to_string(), "Trash".to_string())
        ]
    );
    assert!(rows(&nimbra, cx).is_empty());
}

/// An account that is not connected takes nothing: a notice says so, and all stays.
#[test]
fn an_account_that_is_not_connected_is_refused() {
    let servers = work_and_home();
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = both_connected(&mut app, &servers);
    let gone = Across {
        account: "no-such-account".into(),
        label: "INBOX".into(),
        name: "Inbox".into(),
        copy: false,
    };
    nimbra.update(cx, |n, cx| n.move_across(gone, cx));
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.notice.is_some()));
    assert!(servers[1].imported.lock().unwrap().is_empty());
    assert!(servers[0].asked().is_empty());
    assert_eq!(rows(&nimbra, cx), ["w1"]);
}

/// Copy to, clicked in the bar: only the other account's folders are listed, each for a
/// copy; Move to brings the account's own places back.
#[test]
fn copy_to_lists_the_other_accounts_folders_for_a_copy() {
    let servers = work_and_home();
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = both_connected(&mut app, &servers);
    let runs = |n: &Nimbra| -> Vec<palette::PaletteRun> {
        n.palette_rows.iter().map(|row| row.run.clone()).collect()
    };
    nimbra.update(cx, |n, cx| {
        n.open_palette(palette::PaletteMode::Move, cx);
        n.set_palette_copy(true, cx);
    });
    let copying = nimbra.read_with(cx, |n, _| runs(n));
    let copy = Across {
        copy: true,
        ..home_inbox(&ids)
    };
    assert_eq!(copying, [palette::PaletteRun::MoveAcross(copy)]);
    nimbra.update(cx, |n, cx| n.set_palette_copy(false, cx));
    let moving = nimbra.read_with(cx, |n, _| runs(n));
    assert!(moving.len() > 1, "{moving:?}");
    assert!(moving.contains(&palette::PaletteRun::MoveAcross(home_inbox(&ids))));
    // Opened again, it is Move to.
    nimbra.update(cx, |n, cx| {
        n.set_palette_copy(true, cx);
        n.close_palette(cx);
        n.open_palette(palette::PaletteMode::Move, cx);
    });
    assert!(!nimbra.read_with(cx, |n, _| n.palette_copy));
}

/// The Move to menu ends with a row for the other account: picked, the bar lists that
/// account's folders.
#[test]
fn the_move_to_menu_ends_with_the_other_account() {
    let servers = work_and_home();
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = both_connected(&mut app, &servers);
    cx.update(|window, cx| nimbra.update(cx, |n, cx| n.toggle_menu(Menu::MoveTo, window, cx)));
    cx.run_until_parked();
    let (first, accounts) = nimbra.read_with(cx, |n, _| n.move_accounts.clone());
    assert_eq!(accounts, [ids[1].clone()]);
    assert!(first > 0, "after the account's own places");
    nimbra.update(cx, |n, cx| n.menu_choice(Menu::MoveTo, first, cx));
    cx.run_until_parked();
    let (open, mode, into) = nimbra.read_with(cx, |n, _| {
        (n.palette, n.palette_mode, n.palette_into.clone())
    });
    assert!(open);
    assert_eq!(mode, palette::PaletteMode::Into);
    assert_eq!(into, Some(ids[1].clone()));
    assert!(servers[1].imported.lock().unwrap().is_empty());
}
