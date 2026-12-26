//! Which times of a repeating event a change is for: asked before anyone hears of it, told
//! to the provider as it was answered, and shown on each of those times meanwhile. The
//! sample's "Weekly with Jonah" is on Wednesdays at 16:30, and its time of 30 December was
//! moved by itself to the 31st at 10:00.

use std::time::Duration;

use chrono::Timelike as _;
use nimbra_core::calendar::{Answer, Guest};

use super::super::changes::merged;
use super::super::tests::{Cx, on_the_calendar};
use super::*;
use crate::app::app_tests::{undo_time, wait};

const FIRST: &str = "weekly-1";

fn find(n: &Nimbra, id: &str) -> Event {
    let mut events = n.calendar.book.events.iter();
    events.find(|event| event.id == id).expect(id).clone()
}

/// What the sample's provider has of the series, in order: titles, and days with hours.
fn told(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> Vec<(String, String)> {
    nimbra.read_with(cx, |n, _| {
        let around = |days| Utc::now() + chrono::Duration::days(days);
        let provider = n.calendar.sync.provider(sample::WORK).unwrap();
        let events = provider.events("mira", around(-4000), around(4000));
        let mut events = events.unwrap();
        events.retain(|event| event.id.starts_with("weekly"));
        events.sort_by_key(|event| event.original.map(|at| at.moment()));
        let said = |event: Event| (event.title, said(event.start));
        events.into_iter().map(said).collect()
    })
}

fn said(at: When) -> String {
    at.moment().format("%m-%d %H:%M").to_string()
}

fn shown(nimbra: &Entity<Nimbra>, cx: &mut Cx, id: &str) -> (String, String) {
    nimbra.read_with(cx, |n, _| {
        let event = find(n, id);
        (event.title, said(event.start))
    })
}

fn is_asking(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> bool {
    nimbra.read_with(cx, |n, cx| n.asked_in_form(cx).is_some())
}

/// Drops the first of the times to come half an hour later.
fn drop_later(nimbra: &Entity<Nimbra>, cx: &mut Cx) {
    nimbra.update(cx, |n, cx| {
        let event = find(n, FIRST);
        let half = chrono::Duration::minutes(30);
        let to = (event.start.moment() + half, event.end.moment() + half);
        n.move_event(event, to, cx);
    });
    cx.run_until_parked();
}

fn undo_is_over(nimbra: &Entity<Nimbra>, cx: &mut Cx) {
    let delay = undo_time(nimbra, cx);
    wait(cx, delay + Duration::from_secs(1));
}

#[test]
fn saving_asks_which_times_first_and_escape_loses_nothing() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    nimbra.update(cx, |n, cx| {
        n.toggle_event_card(EventKey::of(&find(n, FIRST)), cx);
        n.edit_open_event(cx);
    });
    cx.run_until_parked();
    cx.simulate_input("!");
    cx.simulate_keystrokes("cmd-enter");
    cx.run_until_parked();
    assert!(is_asking(&nimbra, cx));
    assert!(!nimbra.read_with(cx, |n, _| n.calendar.sync.is_holding()));
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(!is_asking(&nimbra, cx));
    nimbra.read_with(cx, |n, cx| {
        let form = n.calendar.form.as_ref().expect("the form stays");
        assert_eq!(form.title_or_new(cx).as_ref(), "Weekly with Jonah!");
    });
    // Asked again, a word more takes the question back; the letters are the field's.
    cx.simulate_keystrokes("cmd-enter");
    cx.run_until_parked();
    nimbra.update(cx, |n, cx| {
        n.focus_form_title(cx);
        cx.notify();
    });
    cx.run_until_parked();
    cx.simulate_input("3");
    cx.run_until_parked();
    assert!(!is_asking(&nimbra, cx));
    assert!(!nimbra.read_with(cx, |n, _| n.calendar.sync.is_holding()));
    cx.simulate_keystrokes("cmd-enter");
    cx.run_until_parked();
    cx.simulate_keystrokes("3");
    cx.run_until_parked();
    let title = "Weekly with Jonah!3";
    // On each of them at once, and the one moved by itself stays where it is.
    assert_eq!(shown(&nimbra, cx, "weekly--6").0, title);
    let moved = (title.to_string(), "12-31 10:00".to_string());
    assert_eq!(shown(&nimbra, cx, "weekly-8"), moved);
    assert_eq!(told(&nimbra, cx)[0].0, "Weekly with Jonah");
    undo_is_over(&nimbra, cx);
    let told = told(&nimbra, cx);
    assert!(told.iter().all(|(named, _)| named == title), "{told:?}");
}

#[test]
fn a_time_dropped_elsewhere_moves_as_many_as_it_is_said_to() {
    for (key, times, starts) in [
        (
            "1",
            Times::This,
            ["12-16 16:30", "12-23 17:00", "12-31 10:00", "01-06 16:30"],
        ),
        (
            "2",
            Times::Following,
            ["12-16 16:30", "12-23 17:00", "12-30 17:00", "01-06 17:00"],
        ),
        (
            "3",
            Times::All,
            ["12-16 17:00", "12-23 17:00", "12-30 17:00", "01-06 17:00"],
        ),
    ] {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = on_the_calendar(&mut app);
        drop_later(&nimbra, cx);
        nimbra.read_with(cx, |n, cx| {
            assert!(!n.calendar.sync.is_holding(), "nobody hears of it yet");
            let (which, event) = n.asked_in_form(cx).expect("asked");
            let lost = usize::from(times != Times::This);
            assert_eq!(which.lost(event, times), Some(lost));
        });
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
        nimbra.read_with(cx, |n, _| {
            assert!(n.calendar.sync.is_holding() && n.calendar.form.is_none());
            // Until it is done, its times are not to be changed again.
            let is_busy = n.is_calendar_event_leaving(&find(n, "weekly-15"));
            assert_eq!(is_busy, times != Times::This);
        });
        for (id, start) in ["weekly--6", FIRST, "weekly-8", "weekly-15"]
            .into_iter()
            .zip(starts)
        {
            assert_eq!(shown(&nimbra, cx, id).1, start, "{id}, {times:?}");
        }
        undo_is_over(&nimbra, cx);
        let told: Vec<String> = told(&nimbra, cx).into_iter().map(|(_, at)| at).collect();
        assert_eq!(told, starts, "{times:?}");
    }
}

#[test]
fn what_would_be_lost_is_agreed_to_or_nothing_changes() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    drop_later(&nimbra, cx);
    cx.simulate_keystrokes("3");
    cx.run_until_parked();
    // Someone moves another one meanwhile.
    nimbra.read_with(cx, |n, _| {
        let last = find(n, "weekly-15");
        let elsewhere = Draft {
            start: last.end,
            ..Draft::of(&last)
        };
        let provider = n.calendar.sync.provider(sample::WORK).unwrap();
        provider.update(&last, &elsewhere, Times::This).unwrap();
    });
    let before = told(&nimbra, cx);
    undo_is_over(&nimbra, cx);
    assert_eq!(told(&nimbra, cx), before);
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.notice, Some(t!("calendar-change-loses")));
        assert!(n.calendar.unsaved.is_some(), "it can be written again");
    });
}

#[test]
fn deleting_this_one_and_the_following_leaves_those_before() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    nimbra.update(cx, |n, cx| {
        n.toggle_event_card(EventKey::of(&find(n, FIRST)), cx)
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("backspace escape");
    cx.run_until_parked();
    assert_eq!(told(&nimbra, cx).len(), 4);
    cx.simulate_keystrokes("backspace 2");
    cx.run_until_parked();
    undo_is_over(&nimbra, cx);
    let left: Vec<String> = told(&nimbra, cx).into_iter().map(|(_, at)| at).collect();
    assert_eq!(left, ["12-16 16:30"]);
}

#[test]
fn a_change_half_done_is_said_and_not_offered_again() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    nimbra.update(cx, |n, cx| {
        let event = find(n, FIRST);
        for (error, words, is_offered) in [
            (
                anyhow::Error::from(HalfDone::Both),
                t!("calendar-change-twice"),
                false,
            ),
            (
                HalfDone::TakenBack.into(),
                t!("calendar-change-taken-back"),
                false,
            ),
            (Refused::Rule.into(), t!("calendar-change-rule"), true),
            (Loses(None).into(), t!("calendar-change-loses"), true),
        ] {
            let change = Change::Update {
                draft: Draft::of(&event),
                event: Box::new(event.clone()),
                times: Times::Following,
            };
            n.say_change_failed(change, &error, &[], cx);
            assert_eq!(n.notice.as_ref(), Some(&words));
            assert_eq!(n.calendar.unsaved.is_some(), is_offered, "{words}");
        }
    });
}

fn weekly(id: &str, start: &str) -> Event {
    let start = chrono::NaiveDateTime::parse_from_str(start, "%Y-%m-%d %H:%M").unwrap();
    let start = Local.from_local_datetime(&start).unwrap();
    let end = start + chrono::Duration::hours(1);
    let mut event = book::tests::event(("work", "team"), id, start, end);
    event.series = Some("weekly".into());
    event.original = Some(event.start);
    event
}

#[test]
fn the_others_keep_the_hour_on_the_clock_and_what_is_their_own() {
    let summer = weekly("one", "2026-06-02 09:00");
    let mut winter = weekly("two", "2026-12-01 09:00");
    winter.place = "Room 2".into();
    let draft = Draft {
        title: "Later".into(),
        start: When::At((summer.start.moment() + chrono::Duration::days(1)).to_utc()),
        end: When::At((summer.end.moment() + chrono::Duration::hours(25)).to_utc()),
        ..Draft::of(&summer)
    };
    let after = along(&winter, &summer, &draft);
    assert_eq!(
        (after.title.as_str(), after.place.as_str()),
        ("Later", "Room 2")
    );
    assert_eq!(after.start.moment().hour(), 9);
    assert_eq!(said(after.start), "12-02 09:00");
    assert_eq!(said(after.end), "12-02 11:00");
    assert_eq!(after.original, Some(after.start));
}

#[test]
fn changes_to_other_times_of_a_series_are_not_told_as_one() {
    let (one, two) = (
        weekly("one", "2026-12-01 09:00"),
        weekly("two", "2026-12-08 09:00"),
    );
    let titled = |event: &Event, title: &str, times| Change::Update {
        draft: Draft {
            title: title.into(),
            ..Draft::of(event)
        },
        event: Box::new(event.clone()),
        times,
    };
    let alone = titled(&one, "Alone", Times::This);
    let all = titled(&one, "All", Times::All);
    let both = [alone.clone(), all.clone()];
    assert_eq!(merged(both.clone()), both);
    let deleted = |times| Change::Delete {
        event: Box::new(two.clone()),
        times,
    };
    // Deleted from the second on, what was done to the first is still told, and what was
    // done to the whole series too.
    let second = titled(&two, "Second", Times::This);
    let from = deleted(Times::Following);
    let told = merged([alone.clone(), all.clone(), second, from.clone()]);
    assert_eq!(told, [alone.clone(), all.clone(), from.clone()]);
    assert!(from.concerns(&all) && !from.concerns(&alone));
    let every = deleted(Times::All);
    assert_eq!(merged([alone, all, every.clone()]), [every]);
}

#[test]
fn someone_elses_meeting_is_answered_not_changed_as_a_series() {
    let mut meeting = weekly("one", "2026-12-01 09:00");
    meeting.answer = Some(Answer::Yes);
    let yes = Change::Answer {
        event: Box::new(meeting.clone()),
        answer: Answer::No,
        times: Times::All,
    };
    assert!(!yes.changes_series_of(&meeting));
    let guests = vec![Guest {
        email: "ana@example.com".into(),
        name: "Ana".into(),
        answer: Answer::Waiting,
        optional: false,
        unreached: false,
    }];
    let draft = Draft {
        guests: guests.clone(),
        ..Draft::of(&meeting)
    };
    let given = Change::Update {
        event: Box::new(meeting.clone()),
        draft: draft.clone(),
        times: Times::All,
    };
    assert!(given.changes_series_of(&weekly("two", "2026-12-08 09:00")));
    assert_eq!(
        along(&weekly("two", "2026-12-08 09:00"), &meeting, &draft).guests,
        guests
    );
}
