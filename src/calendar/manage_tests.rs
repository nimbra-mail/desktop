//! Whole calendars added and deleted, on the sample.

use std::time::Duration;

use nimbra_core::calendar::{Answer, Draft, Times, When};

use super::super::app_tests::wait;
use super::book::tests::{at, calendar, event};
use super::changes::{Change, merged};
use super::manage::About;
use super::sync::Done;
use super::tests::{Cx, on_the_calendar};
use super::*;

const LAUNCHES: (&str, &str) = (sample::WORK, "launches");

/// The names an account's calendars have on screen.
fn listed(nimbra: &Entity<Nimbra>, cx: &mut Cx, account: &str) -> Vec<String> {
    nimbra.read_with(cx, |n, _| {
        let calendars = n.calendar.book.calendars.iter();
        let own = calendars.filter(|c| c.account == account);
        own.map(|c| c.name.clone()).collect()
    })
}

/// The names its provider has.
fn kept(nimbra: &Entity<Nimbra>, cx: &mut Cx, account: &str) -> Vec<String> {
    nimbra.read_with(cx, |n, _| {
        let provider = n.calendar.sync.provider(account).expect("read already");
        let calendars = provider.calendars().unwrap();
        calendars.into_iter().map(|c| c.name).collect()
    })
}

fn undo_is_over(cx: &mut Cx) {
    wait(cx, Duration::from_secs(60));
    cx.run_until_parked();
}

fn on_row(nimbra: &Entity<Nimbra>, cx: &mut Cx, (account, id): (&str, &str)) {
    let row = SidebarRow::OneCalendar {
        account: account.into(),
        id: id.into(),
    };
    cx.simulate_keystrokes("tab");
    for _ in 0..20 {
        if nimbra.read_with(cx, |n, _| n.sidebar_now().rows()[n.sidebar_cursor] == row) {
            return;
        }
        cx.simulate_keystrokes("down");
    }
    panic!("the keys never reached {row:?}");
}

#[test]
fn a_calendar_is_added_by_its_name_and_ticked() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    nimbra.update(cx, |n, cx| {
        n.open_new_calendar(Some(sample::HOME.into()), cx)
    });
    cx.run_until_parked();
    // Nothing is made of an empty name.
    cx.simulate_keystrokes("enter");
    assert!(nimbra.read_with(cx, |n, _| n.calendar_sheet_open()));
    cx.simulate_input("Garden");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(!nimbra.read_with(cx, |n, _| n.calendar_sheet_open()));
    assert!(listed(&nimbra, cx, sample::HOME).contains(&"Garden".to_string()));
    assert!(!kept(&nimbra, cx, sample::HOME).contains(&"Garden".to_string()));
    undo_is_over(cx);
    let names = kept(&nimbra, cx, sample::HOME);
    assert_eq!(names.iter().filter(|name| *name == "Garden").count(), 1);
    assert_eq!(listed(&nimbra, cx, sample::HOME), names);
    nimbra.read_with(cx, |n, _| {
        let calendars = &n.calendar.book.calendars;
        let garden = calendars.iter().find(|c| c.name == "Garden").unwrap();
        // Its provider has it unticked, as Google does.
        assert!(!garden.shown && garden.writable && garden.deletable);
        let home = n.calendar_space_of(sample::HOME);
        assert!(n.calendar.prefs.shows(ALL_SPACES, garden));
        assert!(n.calendar.prefs.shows(&home, garden));
        let keys = n.calendar.prefs.shown.values().flat_map(|c| c.keys());
        assert!(keys.clone().all(|key| !key.contains(changes::NOT_YET)));
    });
}

#[test]
fn an_added_calendar_taken_back_is_never_made() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let before = listed(&nimbra, cx, sample::WORK);
    nimbra.update(cx, |n, cx| {
        n.add_calendar(sample::WORK.into(), "Garden".into(), cx)
    });
    cx.run_until_parked();
    assert!(nimbra.update(cx, |n, cx| n.undo_calendar(cx)));
    undo_is_over(cx);
    assert_eq!(listed(&nimbra, cx, sample::WORK), before);
    assert_eq!(kept(&nimbra, cx, sample::WORK), before);
}

#[test]
fn a_name_too_long_for_zoho_is_said_and_not_sent() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    nimbra.update(cx, |n, cx| {
        n.open_new_calendar(Some(sample::HOME.into()), cx)
    });
    cx.run_until_parked();
    cx.simulate_input(&"a".repeat(51));
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(n.calendar_sheet_open() && !n.calendar.sync.is_holding());
    });
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(!n.calendar_sheet_open() && n.on_calendar());
    });
}

#[test]
fn from_settings_one_is_added_in_the_account_picked() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    nimbra.update(cx, |n, cx| n.open_new_calendar(None, cx));
    cx.run_until_parked();
    cx.simulate_input("Garden");
    // To the accounts, then the next one, and through to Create.
    for key in ["tab", "right", "tab", "tab", "tab", "enter"] {
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
    }
    // A button is pressed as Return is let go.
    cx.update(|window, cx| {
        let up = gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse("enter").expect("a key"),
        };
        window.dispatch_event(gpui::PlatformInput::KeyUp(up), cx);
    });
    cx.run_until_parked();
    let second = nimbra.read_with(cx, |n, _| n.calendar.prefs.accounts[1].id.clone());
    assert!(listed(&nimbra, cx, &second).contains(&"Garden".to_string()));
}

#[test]
fn an_accounts_plus_adds_one_in_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    // No room is taken by it until the pointer or the keys are on the row.
    let plus = cx.debug_bounds("calendar-account-new-1").unwrap();
    assert_eq!(plus.size.width, gpui::px(0.));
    let second = nimbra.read_with(cx, |n, _| n.calendar.prefs.accounts[1].id.clone());
    cx.simulate_mouse_move(plus.center(), None, gpui::Modifiers::none());
    cx.run_until_parked();
    let plus = cx.debug_bounds("calendar-account-new-1").unwrap();
    assert!(plus.size.width > gpui::px(0.));
    cx.simulate_click(plus.center(), gpui::Modifiers::none());
    cx.run_until_parked();
    // The account's calendars did not fold with it.
    nimbra.read_with(cx, |n, _| {
        assert!(n.calendar_sheet_open());
        assert!(!n.calendar.prefs.folded.contains(&second));
    });
    cx.simulate_input("Garden");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(listed(&nimbra, cx, &second).contains(&"Garden".to_string()));
}

#[test]
fn deleting_asks_first_and_takes_the_events_with_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let before = kept(&nimbra, cx, LAUNCHES.0);
    nimbra.update(cx, |n, cx| {
        n.ask_delete_calendar(LAUNCHES.0, LAUNCHES.1, cx)
    });
    cx.run_until_parked();
    // Neither Return nor Escape says yes.
    cx.simulate_keystrokes("enter escape");
    cx.run_until_parked();
    undo_is_over(cx);
    assert_eq!(kept(&nimbra, cx, LAUNCHES.0), before);
    let launches = nimbra.read_with(cx, |n, _| {
        assert!(n.confirm.is_none());
        let mut calendars = n.calendar.book.calendars.iter();
        calendars.find(|c| c.id == LAUNCHES.1).unwrap().clone()
    });
    nimbra.update(cx, |n, cx| {
        n.calendar.prefs.show(ALL_SPACES, &launches, true);
        n.delete_whole_calendar(launches.clone(), cx)
    });
    cx.run_until_parked();
    let is_gone = |n: &Nimbra| {
        let book = &n.calendar.book;
        book.events.iter().all(|e| e.calendar != LAUNCHES.1)
            && book.calendars.iter().all(|c| c.id != LAUNCHES.1)
    };
    assert!(nimbra.read_with(cx, |n, _| is_gone(n)));
    assert_eq!(
        kept(&nimbra, cx, LAUNCHES.0),
        before,
        "not before the delay"
    );
    undo_is_over(cx);
    assert_eq!(kept(&nimbra, cx, LAUNCHES.0).len(), before.len() - 1);
    nimbra.read_with(cx, |n, _| {
        assert!(is_gone(n));
        let key = prefs::key_of(LAUNCHES.0, LAUNCHES.1);
        assert!(!n.calendar.prefs.shown[ALL_SPACES].contains_key(&key));
    });
}

#[test]
fn undone_a_deleted_calendar_is_back_whole() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let before = nimbra.read_with(cx, |n, _| n.calendar.book.events.len());
    nimbra.update(cx, |n, cx| {
        let mut calendars = n.calendar.book.calendars.iter();
        let launches = calendars.find(|c| c.id == LAUNCHES.1).unwrap().clone();
        n.delete_whole_calendar(launches, cx);
        assert!(n.undo_calendar(cx));
    });
    undo_is_over(cx);
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.calendar.book.events.len(), before);
    });
    assert_eq!(kept(&nimbra, cx, LAUNCHES.0).len(), 3);
}

#[test]
fn an_accounts_own_calendar_and_a_shared_one_are_never_offered_for_deletion() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    for (account, id) in [
        (sample::WORK, "mira"),
        (sample::HOME, "personal"),
        (sample::HOME, "si#holiday@sample"),
    ] {
        nimbra.update(cx, |n, cx| n.ask_delete_calendar(account, id, cx));
        nimbra.read_with(cx, |n, _| assert!(n.confirm.is_none(), "{id}"));
        let listed = nimbra.read_with(cx, |n, _| n.calendars_to_manage());
        let (_, _, why) = listed.into_iter().find(|(c, ..)| c.id == id).unwrap();
        assert!(why.is_some(), "{id}");
    }
}

#[test]
fn the_menu_opens_from_the_keys_on_the_row() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    on_row(&nimbra, cx, LAUNCHES);
    cx.simulate_keystrokes("shift-f10");
    cx.run_until_parked();
    let t = nimbra.read_with(cx, |n, _| n.theme());
    nimbra.read_with(cx, |n, _| assert_eq!(n.calendar_menu_items(&t).len(), 2));
    nimbra.update(cx, |n, cx| {
        n.close_menu_window(cx);
        n.run_calendar_menu(1, cx)
    });
    nimbra.read_with(cx, |n, _| {
        assert!(matches!(&n.confirm, Some(Ask::DeleteCalendar(c)) if c.id == LAUNCHES.1));
    });
}

#[test]
fn an_accounts_menu_makes_a_calendar_in_it_and_deletes_nothing() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    cx.update(|window, cx| {
        nimbra.update(cx, |n, cx| {
            let about = About::Account(sample::HELLO.into());
            n.open_calendar_menu(about, gpui::Point::default(), window, cx);
            assert_eq!(n.calendar_menu_items(&n.theme()).len(), 1);
            n.close_menu_window(cx);
            n.run_calendar_menu(0, cx);
        })
    });
    cx.run_until_parked();
    cx.simulate_input("Garden");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(listed(&nimbra, cx, sample::HELLO).contains(&"Garden".to_string()));
}

/// Changes to the events of a calendar that then goes.
#[test]
fn what_waits_in_a_deleted_calendar_goes_with_it_but_for_what_people_must_hear() {
    let team = || Box::new(calendar("work", "team"));
    let meeting = |id: &str| event(("work", "team"), id, at(22, 9, 0), at(22, 10, 0));
    let gone = Change::DeleteCalendar { calendar: team() };
    let moved = Change::Update {
        event: Box::new(meeting("moved")),
        draft: Draft {
            start: When::At(at(23, 9, 0).to_utc()),
            ..Draft::of(&meeting("moved"))
        },
        times: Times::This,
    };
    let made = Change::Create {
        account: "work".into(),
        calendar: "team".into(),
        draft: Draft::of(&meeting("new")),
    };
    let cancelled = Change::Delete {
        event: Box::new(meeting("cancelled")),
        times: Times::This,
    };
    let answered = Change::Answer {
        event: Box::new(meeting("answered")),
        answer: Answer::No,
        times: Times::This,
    };
    let done = [&moved, &made, &cancelled, &answered];
    for change in done {
        assert!(change.concerns(&gone) && gone.concerns(change));
    }
    let elsewhere = Change::Answer {
        event: Box::new(event(("home", "team"), "x", at(22, 9, 0), at(22, 10, 0))),
        answer: Answer::No,
        times: Times::This,
    };
    assert!(!gone.concerns(&elsewhere) && !elsewhere.concerns(&gone));
    // Its guests are not written to of a move that is never made.
    assert!(gone.is_of(&EventKey::of(&meeting("moved"))));
    let told = merged(done.into_iter().cloned().chain([gone.clone()]));
    assert_eq!(told, [cancelled, answered, gone]);
}

/// An event on its way out of a calendar that goes is out before, and one on its way in goes
/// with it: moved first either way.
#[test]
fn an_event_moves_before_the_calendar_it_leaves_or_reaches_is_deleted() {
    let one = event(("work", "team"), "one", at(22, 9, 0), at(22, 10, 0));
    let to = |account: &str, id: &str| Change::Move {
        event: Box::new(one.clone()),
        to: (account.into(), id.into()),
        way: nimbra_core::calendar::moving::Way::Moved,
        draft: Draft::of(&one),
    };
    let delete = |account: &str, id: &str| Change::DeleteCalendar {
        calendar: Box::new(calendar(account, id)),
    };
    let moved = to("home", "other");
    for gone in [delete("work", "team"), delete("home", "other")] {
        assert!(moved.concerns(&gone) && gone.concerns(&moved));
        let told = merged([moved.clone(), gone.clone()]);
        assert_eq!(told, [moved.clone(), gone]);
    }
    assert!(!moved.concerns(&delete("work", "other")));
}

#[test]
fn a_calendar_deleted_leaves_no_name_behind() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let key = prefs::key_of(LAUNCHES.0, LAUNCHES.1);
    nimbra.update(cx, |n, cx| {
        let prefs = &mut n.calendar.prefs;
        prefs.rename(key.clone(), "Big days", "Launches");
        let mut calendars = n.calendar.book.calendars.iter();
        let launches = calendars.find(|c| c.id == LAUNCHES.1).unwrap().clone();
        // Asked by the name the user knows it by.
        let (title, ..) = n.delete_calendar_words(&launches);
        assert!(title.contains("Big days"), "{title}");
        n.delete_whole_calendar(launches, cx);
    });
    undo_is_over(cx);
    nimbra.read_with(cx, |n, _| {
        assert!(!n.calendar.prefs.names.contains_key(&key))
    });
}

#[test]
fn a_refusal_says_what_was_not_done_and_offers_to_sign_in_again() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let deleted = Change::DeleteCalendar {
        calendar: Box::new(calendar(sample::WORK, "launches")),
    };
    nimbra.update(cx, |n, cx| {
        let error = nimbra_core::calendar::SignInAgain.into();
        assert!(n.say_calendar_failed(&deleted, &error, cx));
        let (_, action) = n.notice_action.clone().expect("a button");
        assert_eq!(action, NoticeAction::AllowCalendars(sample::WORK.into()));
        // Maybe deleted: not said to have failed.
        let error = nimbra_core::calendar::Unsure.into();
        assert!(n.say_calendar_failed(&deleted, &error, cx));
        assert_eq!(n.notice_failure, Some(t!("calendar-change-unsure")));
    });
}

#[test]
fn a_change_still_held_in_it_goes_before_the_calendar_does() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    nimbra.update(cx, |n, cx| {
        let mut events = n.calendar.book.events.iter();
        let one = events.find(|e| e.calendar == LAUNCHES.1).unwrap().clone();
        n.change_calendar(
            Done {
                changes: vec![Change::Delete {
                    event: Box::new(one),
                    times: Times::This,
                }],
                ..Done::default()
            },
            cx,
        );
        let mut calendars = n.calendar.book.calendars.iter();
        let launches = calendars.find(|c| c.id == LAUNCHES.1).unwrap().clone();
        n.delete_whole_calendar(launches, cx);
        assert_eq!(n.calendar.sync.outbox.changes().count(), 2);
    });
    undo_is_over(cx);
    nimbra.read_with(cx, |n, _| {
        assert!(n.calendar.sync.outbox.is_empty() && n.notice_failure.is_none());
    });
    assert_eq!(kept(&nimbra, cx, LAUNCHES.0).len(), 2);
}
