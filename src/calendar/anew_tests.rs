//! An event that exists gets another way to repeat, in the form and on the sample: "Weekly
//! with Jonah" is on Wednesdays at 16:30 since 16 December, and its time of 30 December was
//! moved by itself to the 31st at 10:00.

use std::time::Duration;

use nimbra_core::calendar::repeat::{Ends, On};

use super::super::tests::{Cx, on_the_calendar, told};
use super::*;
use crate::app::app_tests::{undo_time, wait};

const WEEKLY: &str = "weekly-1";

fn find(n: &Nimbra, id: &str) -> Event {
    let mut events = n.calendar.book.events.iter();
    events.find(|event| event.id == id).expect(id).clone()
}

fn edit(nimbra: &Entity<Nimbra>, cx: &mut Cx, id: &str) {
    nimbra.update(cx, |n, cx| {
        let event = find(n, id);
        n.show_day(day_of(event.start), cx);
        n.toggle_event_card(EventKey::of(&event), cx);
        n.edit_open_event(cx);
    });
    cx.run_until_parked();
}

fn form<T>(nimbra: &Entity<Nimbra>, cx: &mut Cx, read: impl FnOnce(&Form, &App) -> T) -> T {
    nimbra.read_with(cx, |n, cx| {
        read(n.calendar.form.as_ref().expect("a form"), cx)
    })
}

/// Takes row `at` of the ways to repeat.
fn pick(nimbra: &Entity<Nimbra>, cx: &mut Cx, at: usize) {
    nimbra.update(cx, |n, cx| {
        n.choose(Choosing::Repeat, cx);
        n.take_choice(at, cx);
    });
    cx.run_until_parked();
}

fn save(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> &'static [Times] {
    cx.simulate_keystrokes("cmd-enter");
    cx.run_until_parked();
    nimbra.read_with(cx, |n, cx| n.offered_in_form(cx))
}

fn undo_is_over(nimbra: &Entity<Nimbra>, cx: &mut Cx) {
    let delay = undo_time(nimbra, cx);
    wait(cx, delay + Duration::from_secs(1));
}

fn said(event: &Event) -> String {
    let at = event.start.moment();
    at.format("%m-%d %H:%M").to_string()
}

/// The first times of this title, on screen or at the sample's provider.
fn first(mut events: Vec<Event>, title: &str, most: usize) -> Vec<String> {
    events.retain(|event| event.title == title);
    events.sort_by_key(|event| event.start.moment());
    events.iter().take(most).map(said).collect()
}

fn on_screen(nimbra: &Entity<Nimbra>, cx: &mut Cx, title: &str, most: usize) -> Vec<String> {
    let events = nimbra.read_with(cx, |n, _| n.calendar.book.events.clone());
    first(events, title, most)
}

const JONAH: &str = "Weekly with Jonah";

#[test]
fn how_a_series_repeats_shows_and_stays_until_another_way_is_picked() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    edit(&nimbra, cx, WEEKLY);
    form(&nimbra, cx, |form, cx| {
        assert_eq!(form.repeat.said().as_ref(), "Every week on Wednesday");
        assert_eq!(form.repeat_said(), None, "it can be picked");
        assert!(!form.is_started(cx));
    });
    // Picked again as it is, or moved to another day: it is no other rule.
    pick(&nimbra, cx, 3);
    form(&nimbra, cx, |form, cx| assert!(!form.is_started(cx)));
    pick(&nimbra, cx, 4);
    form(&nimbra, cx, |form, cx| {
        let draft = form.draft(cx);
        assert_eq!(draft.repeat.map(|repeat| repeat.every), Some(2));
        assert!(matches!(draft.was, Some(Repeats::Series(_))));
    });
    // One time of someone else's says nothing of it.
    nimbra.update(cx, |n, cx| n.close_form(cx));
    edit(&nimbra, cx, "crit");
    let present = form_or_none(&nimbra, cx);
    assert!(present.is_none_or(|present| present == Present::Unsaid));
}

fn form_or_none(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> Option<Present> {
    nimbra.read_with(cx, |n, _| {
        n.calendar.form.as_ref().map(|form| form.present.clone())
    })
}

#[test]
fn a_series_gets_another_rule_for_all_of_it_or_from_a_time_on() {
    for (key, times, starts) in [
        (
            "1",
            Times::Following,
            ["12-16 16:30", "12-23 16:30", "01-06 16:30", "01-20 16:30"],
        ),
        (
            "2",
            Times::All,
            ["12-16 16:30", "12-30 16:30", "01-13 16:30", "01-27 16:30"],
        ),
    ] {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = on_the_calendar(&mut app);
        edit(&nimbra, cx, WEEKLY);
        pick(&nimbra, cx, 4);
        assert_eq!(save(&nimbra, cx), [Times::Following, Times::All]);
        assert!(!nimbra.read_with(cx, |n, _| n.calendar.sync.is_holding()));
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
        assert_eq!(on_screen(&nimbra, cx, JONAH, 2), starts[..2], "{times:?}");
        undo_is_over(&nimbra, cx);
        let there = told(&nimbra, cx, sample::WORK, "mira");
        assert_eq!(first(there, JONAH, 4), starts, "{times:?}");
        assert!(!nimbra.read_with(cx, |n, _| n.calendar.unsaved.is_some()));
    }
}

#[test]
fn undone_a_series_repeats_as_it_did() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let before = on_screen(&nimbra, cx, JONAH, 9);
    edit(&nimbra, cx, WEEKLY);
    pick(&nimbra, cx, 1);
    save(&nimbra, cx);
    cx.simulate_keystrokes("2");
    cx.run_until_parked();
    assert_ne!(on_screen(&nimbra, cx, JONAH, 9), before);
    nimbra.update(cx, |n, cx| assert!(n.undo_calendar(cx)));
    assert_eq!(on_screen(&nimbra, cx, JONAH, 9), before);
    undo_is_over(&nimbra, cx);
    let there = told(&nimbra, cx, sample::WORK, "mira");
    assert_eq!(first(there, JONAH, 9), before);
}

#[test]
fn a_series_stops_after_the_time_chosen_and_those_before_stay() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    edit(&nimbra, cx, WEEKLY);
    pick(&nimbra, cx, 0);
    // One answer, still asked: a time moved by itself goes, and guests hear of it.
    assert_eq!(save(&nimbra, cx), [Times::Following]);
    assert!(!nimbra.read_with(cx, |n, _| n.calendar.sync.is_holding()));
    cx.simulate_keystrokes("1");
    cx.run_until_parked();
    let left = ["12-16 16:30", "12-23 16:30"];
    assert_eq!(on_screen(&nimbra, cx, JONAH, 9), left);
    undo_is_over(&nimbra, cx);
    let there = told(&nimbra, cx, sample::WORK, "mira");
    assert_eq!(first(there, JONAH, 9), left);
}

#[test]
fn an_event_that_is_there_once_repeats_from_now_on() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    edit(&nimbra, cx, "skating");
    form(&nimbra, cx, |form, _| {
        assert_eq!(form.repeat.said().as_ref(), "Does not repeat");
    });
    pick(&nimbra, cx, 3);
    // It has no other times to ask about.
    assert!(save(&nimbra, cx).is_empty());
    assert!(nimbra.read_with(cx, |n, _| n.calendar.form.is_none()));
    let weeks = ["12-26 10:00", "01-02 10:00", "01-09 10:00"];
    assert_eq!(on_screen(&nimbra, cx, "Skating with Luka", 2), weeks[..2]);
    undo_is_over(&nimbra, cx);
    let there = told(&nimbra, cx, sample::HOME, "personal");
    assert_eq!(first(there, "Skating with Luka", 3), weeks);
}

#[test]
fn a_rule_that_has_no_words_here_is_kept() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    edit(&nimbra, cx, WEEKLY);
    nimbra.update(cx, |n, cx| n.keep_sample_repeat(cx));
    form(&nimbra, cx, |form, cx| {
        assert_eq!(form.repeat.said(), t!("calendar-repeat-kept"));
        assert!(!form.is_started(cx));
    });
    // Its row is the last of the list. Picked, nothing of the rule is asked for.
    pick(&nimbra, cx, KEPT);
    cx.simulate_input("!");
    cx.run_until_parked();
    form(&nimbra, cx, |form, cx| {
        let draft = form.draft(cx);
        assert_eq!((draft.repeat, draft.was), (None, None));
    });
    // Another way takes its place only when it is picked.
    pick(&nimbra, cx, 3);
    form(&nimbra, cx, |form, cx| {
        let draft = form.draft(cx);
        assert!(draft.repeat.is_some() && draft.was.is_some());
    });
}

#[test]
fn a_change_put_away_opens_again_as_it_was_written() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    edit(&nimbra, cx, WEEKLY);
    pick(&nimbra, cx, 4);
    let written = form(&nimbra, cx, |form, cx| form.draft(cx));
    nimbra.update(cx, |n, cx| {
        n.put_away_form(cx);
        n.write_unsaved_event(cx);
    });
    cx.run_until_parked();
    let again = form(&nimbra, cx, |form, cx| form.draft(cx));
    assert_eq!((again.repeat, again.was), (written.repeat, written.was));
}

#[test]
fn only_its_end_is_for_the_whole_series() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    edit(&nimbra, cx, WEEKLY);
    pick(&nimbra, cx, super::super::repeat::CUSTOM);
    let until = "2027-01-06".parse().unwrap();
    nimbra.update(cx, |n, cx| {
        let form = n.calendar.form.as_mut().unwrap();
        assert_eq!(form.next_days(cx, 2).map(|days| days.len()), Some(2));
        form.repeat.ending = super::super::repeat::Ending::On;
        form.repeat.until = until;
        n.repeat_changed(cx);
    });
    form(&nimbra, cx, |form, cx| {
        let repeat = form.draft(cx).repeat.unwrap();
        assert_eq!(repeat.ends, Ends::On(until));
        assert_eq!(repeat.on, On::Weeks([2].into()));
    });
    assert_eq!(save(&nimbra, cx), [Times::All]);
    cx.simulate_keystrokes("1");
    undo_is_over(&nimbra, cx);
    let there = told(&nimbra, cx, sample::WORK, "mira");
    let all = ["12-16 16:30", "12-23 16:30", "12-30 16:30", "01-06 16:30"];
    assert_eq!(first(there, JONAH, 9), all);
}

#[test]
fn a_time_moved_by_itself_stays_where_it_is() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    // Its day is not the others'.
    for (id, starts) in [(WEEKLY, "12-23 16:30"), ("weekly-8", "12-31 10:00")] {
        edit(&nimbra, cx, id);
        pick(&nimbra, cx, 2);
        form(&nimbra, cx, |form, _| {
            let at = form.starts().format("%m-%d %H:%M");
            assert_eq!(at.to_string(), starts);
        });
        nimbra.update(cx, |n, cx| n.close_form(cx));
    }
}

#[test]
fn on_another_calendar_it_says_how_it_goes_there() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    edit(&nimbra, cx, "skating");
    pick(&nimbra, cx, 3);
    nimbra.update(cx, |n, cx| {
        let calendars = n.form_calendars();
        let form = n.calendar.form.as_ref().unwrap();
        let other = calendars.iter().position(|calendar| !form.is_on(calendar));
        n.choose_calendar(cx);
        n.take_choice(other.expect("another calendar"), cx);
    });
    form(&nimbra, cx, |form, cx| {
        assert!(form.is_elsewhere());
        assert_eq!(form.repeat_said(), Some(t!("calendar-repeat-never")));
        assert_eq!(form.draft(cx).was, None);
    });
}
