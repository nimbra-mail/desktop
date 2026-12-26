//! The colours of calendars and events: chosen by keyboard, told to Google alone, and kept
//! in Nimbra for the others. The sample's Work is at Google, its Home at Zoho.

use std::time::Duration;

use nimbra_core::calendar::{When, midnight};

use super::super::tests::{Cx, on_the_calendar};
use super::*;
use crate::app::app_tests::{undo_time, wait};

const TOMATO: u32 = COLORS[0].1;
const BANANA: u32 = COLORS[3].1;

fn find(n: &Nimbra, id: &str) -> Event {
    let mut events = n.calendar.book.events.iter();
    events.find(|event| event.id == id).expect(id).clone()
}

fn color(nimbra: &Entity<Nimbra>, cx: &mut Cx, id: &str) -> Option<u32> {
    nimbra.read_with(cx, |n, _| find(n, id).color)
}

/// What the sample's provider has.
fn told(
    nimbra: &Entity<Nimbra>,
    cx: &mut Cx,
    (account, calendar): (&str, &str),
    id: &str,
) -> Event {
    nimbra.read_with(cx, |n, _| {
        let around = |days| Utc::now() + chrono::Duration::days(days);
        let provider = n.calendar.sync.provider(account).unwrap();
        let events = provider.events(calendar, around(-4000), around(4000));
        let mut events = events.unwrap().into_iter();
        events.find(|event| event.id == id).expect(id)
    })
}

fn open_card(nimbra: &Entity<Nimbra>, cx: &mut Cx, id: &str) {
    nimbra.update(cx, |n, cx| {
        let key = EventKey::of(&find(n, id));
        n.toggle_event_card(key, cx);
    });
    cx.run_until_parked();
}

fn undo_is_over(nimbra: &Entity<Nimbra>, cx: &mut Cx) {
    let delay = undo_time(nimbra, cx);
    wait(cx, delay + Duration::from_secs(1));
}

fn event(id: &str, series: Option<&str>) -> Event {
    let at = midnight(NaiveDate::from_ymd_opt(2026, 12, 22).unwrap());
    let mut event = super::super::book::tests::event(("z", "home"), id, at, at);
    event.series = series.map(Into::into);
    event
}

#[test]
fn the_arrows_go_through_the_colors_and_stay_in_them() {
    assert_eq!(step_in_list(0, 0, 1), 1);
    assert_eq!(step_in_list(0, 1, 0), 1);
    assert_eq!(step_in_list(0, -1, 0), 0);
    assert_eq!(step_in_list(5, 0, -1), 0);
    assert_eq!(step_in_list(5, 0, 1), 5);
    assert_eq!(step_in_list(CHOICES - 1, 1, 0), CHOICES - 1);
    assert_eq!(step_in_lines(0, 0, 1), A_LINE);
    assert_eq!(step_in_lines(A_LINE, 0, -1), 0);
    assert_eq!(step_in_lines(0, -1, 0), 0);
    assert_eq!(step_in_lines(CHOICES - 1, 0, 1), CHOICES - 1);
}

#[test]
fn a_time_of_a_series_can_have_another_color_or_its_calendars() {
    let mut prefs = CalendarPrefs::default();
    let (one, other) = (event("a", Some("s")), event("b", Some("s")));
    prefs.keep_event_color(&one, Some(TOMATO), Times::All, []);
    assert_eq!(prefs.event_color(&other), Some(Some(TOMATO)));
    prefs.keep_event_color(&one, Some(BANANA), Times::This, []);
    assert_eq!(prefs.event_color(&one), Some(Some(BANANA)));
    prefs.keep_event_color(&one, None, Times::This, []);
    assert_eq!(prefs.event_color(&one), Some(None));
    assert_eq!(prefs.event_color(&other), Some(Some(TOMATO)));
    // All of them again: the one by itself too.
    prefs.keep_event_color(&other, Some(BANANA), Times::All, ["a", "b"]);
    assert_eq!(prefs.event_color(&one), Some(Some(BANANA)));
    prefs.keep_event_color(&other, None, Times::All, ["a", "b"]);
    assert!(prefs.event_colors.is_empty());
}

#[test]
fn an_event_at_google_is_colored_by_keyboard_and_google_told_after_undo() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    open_card(&nimbra, cx, "pricing");
    cx.simulate_keystrokes("shift-c");
    cx.run_until_parked();
    cx.simulate_keystrokes("down right right right enter");
    cx.run_until_parked();
    assert_eq!(color(&nimbra, cx, "pricing"), Some(BANANA));
    let there = |cx: &mut Cx| told(&nimbra, cx, (sample::WORK, "mira"), "pricing").color;
    assert_eq!(there(cx), None);
    cx.simulate_keystrokes("z");
    cx.run_until_parked();
    assert_eq!(color(&nimbra, cx, "pricing"), None);
    // The card is still open, with the keys back on the page.
    cx.simulate_keystrokes("shift-c");
    cx.run_until_parked();
    cx.simulate_keystrokes("down enter");
    undo_is_over(&nimbra, cx);
    assert_eq!(there(cx), Some(TOMATO));
    assert_eq!(color(&nimbra, cx, "pricing"), Some(TOMATO));
    nimbra.read_with(cx, |n, _| assert!(n.calendar.prefs.event_colors.is_empty()));
}

#[test]
fn escape_closes_the_colors_then_the_card() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    open_card(&nimbra, cx, "pricing");
    cx.simulate_keystrokes("shift-c");
    cx.run_until_parked();
    let is_open = |cx: &mut Cx| {
        nimbra.read_with(cx, |n, _| {
            (n.calendar.coloring.is_some(), n.calendar.card.is_some())
        })
    };
    assert_eq!(is_open(cx), (true, true));
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(is_open(cx), (false, true));
    assert_eq!(color(&nimbra, cx, "pricing"), None);
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(is_open(cx), (false, false));
}

#[test]
fn elsewhere_and_on_someone_elses_meeting_the_color_stays_here() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    for (of, id) in [
        ((sample::HOME, "personal"), "dentist"),
        ((sample::WORK, "mira"), "launch"),
    ] {
        open_card(&nimbra, cx, id);
        nimbra.update(cx, |n, cx| n.color_open_event(Some(TOMATO), cx));
        cx.run_until_parked();
        assert_eq!(color(&nimbra, cx, id), Some(TOMATO));
        assert!(!nimbra.read_with(cx, |n, _| n.calendar.sync.is_holding()));
        undo_is_over(&nimbra, cx);
        assert_eq!(told(&nimbra, cx, of, id).color, None);
        // Read again from its provider, it keeps it.
        nimbra.update(cx, |n, cx| n.read_calendars(cx));
        cx.run_until_parked();
        assert_eq!(color(&nimbra, cx, id), Some(TOMATO));
        nimbra.update(cx, |n, cx| n.color_open_event(None, cx));
        assert_eq!(color(&nimbra, cx, id), None);
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
    }
}

#[test]
fn a_repeating_event_is_colored_whole() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    open_card(&nimbra, cx, "weekly-1");
    nimbra.update(cx, |n, cx| n.color_open_event(Some(TOMATO), cx));
    let of = (sample::WORK, "mira");
    let moved = told(&nimbra, cx, of, "weekly-8").start;
    undo_is_over(&nimbra, cx);
    for id in ["weekly-1", "weekly-8", "weekly-15"] {
        assert_eq!(color(&nimbra, cx, id), Some(TOMATO), "{id}");
    }
    // The time that was moved by itself is where it was.
    let there = told(&nimbra, cx, of, "weekly-8");
    assert_eq!((there.start, there.color), (moved, Some(TOMATO)));
    assert!(matches!(there.start, When::At(_)));
}

#[test]
fn a_new_event_at_zoho_has_the_color_of_its_form_once_made() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    nimbra.update(cx, |n, cx| n.new_event(cx));
    cx.run_until_parked();
    cx.simulate_input("Swim");
    nimbra.update(cx, |n, cx| {
        let calendars = n.form_calendars();
        let personal = calendars.iter().position(|c| c.id == "personal");
        n.choose(Choosing::Calendar, cx);
        n.take_choice(personal.unwrap(), cx);
    });
    cx.run_until_parked();
    let chooser = cx.debug_bounds("calendar-form-color").unwrap();
    cx.simulate_click(chooser.center(), gpui::Modifiers::default());
    cx.run_until_parked();
    nimbra.update(cx, |n, cx| {
        assert!(n.step_choice(1, cx));
        for _ in 0..3 {
            assert!(n.step_form_color(1, 0, cx));
        }
        assert!(n.take_choice_at_cursor(cx));
    });
    cx.simulate_keystrokes("cmd-enter");
    cx.run_until_parked();
    let swim = |cx: &mut Cx| {
        nimbra.read_with(cx, |n, _| {
            let mut events = n.calendar.book.events.iter();
            events.find(|event| event.title == "Swim").cloned()
        })
    };
    assert_eq!(swim(cx).unwrap().color, Some(BANANA));
    undo_is_over(&nimbra, cx);
    assert_eq!(swim(cx).unwrap().color, Some(BANANA));
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.calendar.prefs.event_colors.len(), 1)
    });
}

#[test]
fn the_colors_stay_open_on_an_event_its_provider_makes_meanwhile() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let swim = |n: &Nimbra| {
        let mut events = n.calendar.book.events.iter();
        events.find(|event| event.title == "Swim").unwrap().clone()
    };
    nimbra.update(cx, |n, cx| {
        n.new_event(cx);
        n.calendar.form.as_mut().unwrap().fill("Swim", &[], cx);
        n.save_form(cx);
        let event = swim(n);
        assert!(super::super::changes::is_not_made_yet(&event));
        n.calendar.card = Some(EventKey::of(&event));
        n.color_open_card(cx);
    });
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        let event = swim(n);
        assert!(!super::super::changes::is_not_made_yet(&event));
        assert!(n.calendar.coloring.as_ref().unwrap().of.is(&event));
    });
}

#[test]
fn a_calendar_is_colored_under_its_name_and_escape_takes_it_back() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let row = SidebarRow::OneCalendar {
        account: sample::HELLO.into(),
        id: "studio".into(),
    };
    let now = |cx: &mut Cx| {
        nimbra.read_with(cx, |n, _| {
            let mut calendars = n.calendar.book.calendars.iter();
            let studio = calendars.find(|c| c.id == "studio").unwrap();
            n.calendar.prefs.calendar_color(studio)
        })
    };
    let own = now(cx);
    for (last, after) in [("escape", own), ("tab", Some(BANANA))] {
        nimbra.update(cx, |n, cx| n.start_renaming(row.clone(), cx));
        cx.run_until_parked();
        cx.simulate_keystrokes("down");
        cx.run_until_parked();
        cx.simulate_keystrokes("right right right right space");
        cx.run_until_parked();
        assert_eq!(now(cx), Some(BANANA));
        cx.simulate_keystrokes(last);
        cx.run_until_parked();
        assert_eq!(now(cx), after, "{last}");
        assert!(nimbra.read_with(cx, |n, _| n.calendar.renaming.is_none()));
    }
}
