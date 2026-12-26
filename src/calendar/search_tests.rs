//! Finding an event on the sample, whose clock is held on Tuesday 22 December 2026, 10:24.

use super::super::book::tests::{at, calendar, event};
use super::super::tests::{Cx, on_the_calendar};
use super::*;
use nimbra_core::calendar::Guest;

/// `/`, then `typed`, and every answer.
fn look_for(cx: &mut Cx, typed: &str) {
    cx.simulate_keystrokes("/");
    cx.run_until_parked();
    cx.simulate_input(typed);
    settle(cx);
}

fn settle(cx: &mut Cx) {
    cx.executor().advance_clock(REST * 2);
    cx.run_until_parked();
}

fn found(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> Vec<(String, bool)> {
    nimbra.read_with(cx, |n, _| {
        let search = n.calendar.search.as_ref().expect("the search is open");
        let hits = search.hits.iter();
        hits.map(|hit| (hit.event.title.clone(), hit.upcoming))
            .collect()
    })
}

fn titles(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> Vec<String> {
    let found = found(nimbra, cx);
    found.into_iter().map(|(title, _)| title).collect()
}

fn open_title(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> Option<String> {
    nimbra.read_with(cx, |n, _| n.open_event().map(|event| event.title.clone()))
}

fn shown_day(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> NaiveDate {
    nimbra.read_with(cx, |n, _| n.calendar.day)
}

#[test]
fn an_event_is_found_opened_and_left_with_the_keys() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let was = shown_day(&nimbra, cx);
    look_for(cx, "dentist");
    // The one to come, then the one of last summer, which the page never read.
    assert_eq!(
        found(&nimbra, cx),
        [("Dentist".into(), true), ("Dentist".into(), false)]
    );
    cx.simulate_keystrokes("down enter");
    cx.run_until_parked();
    assert_eq!(open_title(&nimbra, cx).as_deref(), Some("Dentist"));
    assert_eq!((was - shown_day(&nimbra, cx)).num_days(), 167);
    assert!(nimbra.read_with(cx, |n, _| !n.finder_open));
    // Back to the week and nothing open, still on the calendar; then to the mail.
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(shown_day(&nimbra, cx), was);
    assert_eq!(open_title(&nimbra, cx), None);
    assert!(nimbra.read_with(cx, |n, _| n.on_calendar()));
    cx.simulate_keystrokes("escape");
    assert!(nimbra.read_with(cx, |n, _| !n.on_calendar()));
}

#[test]
fn escape_from_the_search_leaves_the_card_that_was_open() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    cx.simulate_keystrokes("j");
    let was = open_title(&nimbra, cx).expect("the next event");
    look_for(cx, "exhibition");
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(open_title(&nimbra, cx), Some(was.clone()));
    look_for(cx, "exhibition");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_ne!(open_title(&nimbra, cx), Some(was.clone()));
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(open_title(&nimbra, cx), Some(was));
}

#[test]
fn going_elsewhere_from_a_result_stays_there() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    look_for(cx, "exhibition");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    cx.simulate_keystrokes("right");
    cx.run_until_parked();
    let there = shown_day(&nimbra, cx);
    cx.simulate_keystrokes("j");
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(shown_day(&nimbra, cx), there);
}

#[test]
fn it_looks_in_guests_and_places_without_case_or_accents() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    look_for(cx, "PETROVIC rog");
    assert_eq!(titles(&nimbra, cx), ["Lunch with Ana", "Team drinks"]);
    cx.simulate_keystrokes("escape");
    // One line for all the times of a meeting that repeats: the next one, tomorrow.
    look_for(cx, "standup");
    let hits = nimbra.read_with(cx, |n, _| n.calendar.search.as_ref().unwrap().hits.clone());
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].event.start.moment(), at(23, 9, 30));
}

#[test]
fn a_calendar_that_shows_as_busy_is_not_searched() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let hide = |shown: bool, cx: &mut Cx| {
        nimbra.update(cx, |n, cx| {
            n.toggle_calendar_shown(sample::HOME, "personal", cx);
            let calendars = &n.calendar.book.calendars;
            let personal = calendars.iter().find(|c| c.id == "personal").unwrap();
            assert_eq!(n.calendar.prefs.shows(ALL_SPACES, personal), shown);
        })
    };
    hide(false, cx);
    look_for(cx, "dentist");
    assert!(titles(&nimbra, cx).is_empty());
    let asked = nimbra.read_with(cx, |n, _| n.calendars_to_search());
    assert!(
        asked
            .iter()
            .all(|(_, ids)| !ids.contains(&"personal".to_string()))
    );
    cx.simulate_keystrokes("escape");
    hide(true, cx);
    // Nor is another Space's.
    let work = nimbra.read_with(cx, |n, _| {
        let mut spaces = n.settings.spaces.iter();
        spaces.find(|s| s.name == "Work").unwrap().id.clone()
    });
    nimbra.update(cx, |n, cx| n.filter_calendar(Some(&work), cx));
    look_for(cx, "dentist");
    assert!(titles(&nimbra, cx).is_empty());
    // With every Space again, the same words find it at once.
    nimbra.update(cx, |n, cx| n.filter_calendar(None, cx));
    assert_eq!(titles(&nimbra, cx)[0], "Dentist");
}

#[test]
fn a_private_or_declined_event_is_no_result() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    nimbra.update(cx, |n, _| {
        n.with_sample_events(|event| {
            event.private |= event.id == "lunch";
            if event.id == "drinks" {
                event.answer = Some(Answer::No);
            }
        })
    });
    look_for(cx, "rog");
    // The provider still has both as they were: what the page holds goes first.
    assert!(titles(&nimbra, cx).is_empty());
}

#[test]
fn what_was_typed_before_is_dropped() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    cx.simulate_keystrokes("/");
    cx.run_until_parked();
    cx.simulate_input("exh");
    cx.run_until_parked();
    let first = nimbra.read_with(cx, |n, _| {
        let search = n.calendar.search.as_ref().unwrap();
        assert!(search.is_asking());
        search.stop.clone()
    });
    cx.simulate_input("zz");
    assert!(first.load(Ordering::SeqCst), "nothing more is asked for it");
    settle(cx);
    assert!(titles(&nimbra, cx).is_empty());
    let last = nimbra.read_with(cx, |n, _| {
        let search = n.calendar.search.as_ref().unwrap();
        assert!(!search.is_asking());
        search.stop.clone()
    });
    cx.simulate_keystrokes("escape");
    assert!(last.load(Ordering::SeqCst));
}

#[test]
fn it_says_what_could_not_be_searched() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    look_for(cx, "dentist");
    let said = nimbra.read_with(cx, |n, _| n.calendar.search.as_ref().unwrap().limits_said());
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(said[0].starts_with("Microsoft") && said[1].starts_with("Zoho"));
}

#[test]
fn a_calendar_that_was_not_searched_is_said_and_no_other_word_is_asked_for() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    look_for(cx, "zzz");
    let said = nimbra.update(cx, |n, _| {
        let search = n.calendar.search.as_mut().unwrap();
        let limits = Limits {
            unread: true,
            ..Limits::default()
        };
        search.limits = vec![(Service::Zoho, limits)];
        search.limits_said()
    });
    assert_eq!(said, [t!("calendar-search-unread", service = "Zoho")]);
}

#[test]
fn the_mails_own_search_is_there_without_a_calendar_and_from_the_mail() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    cx.simulate_keystrokes("1 /");
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.finder_open && n.calendar.search.is_none()));
}

fn upcoming_of(events: Vec<Event>, now: DateTime<Local>) -> Vec<(String, bool)> {
    let mut second = calendar("home", "own");
    second.primary = true;
    let book = Book {
        calendars: vec![calendar("work", "team"), second],
        events: Vec::new(),
    };
    let prefs = CalendarPrefs::default();
    let view = View {
        prefs: &prefs,
        id: ALL_SPACES,
        spaces: &HashMap::new(),
    };
    let hits = results(&book, &view, events, now);
    hits.into_iter()
        .map(|hit| (hit.event.id, hit.upcoming))
        .collect()
}

#[test]
fn those_to_come_are_first_and_a_series_is_its_next_time_or_its_last() {
    let one = |id: &str, day| event(("work", "team"), id, at(day, 9, 0), at(day, 10, 0));
    let of_series = |id: &str, day, series: &str| Event {
        uid: series.into(),
        series: Some(series.into()),
        ..one(id, day)
    };
    let events = vec![
        one("before", 3),
        one("later", 28),
        one("just over", 21),
        one("soon", 23),
        of_series("a1", 14, "a"),
        of_series("a3", 26, "a"),
        of_series("a2", 24, "a"),
        of_series("b1", 7, "b"),
        of_series("b2", 8, "b"),
    ];
    let is = |list: &[(&str, bool)]| {
        list.iter()
            .map(|(id, on)| (id.to_string(), *on))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        upcoming_of(events, at(22, 12, 0)),
        is(&[
            ("soon", true),
            ("a2", true),
            ("later", true),
            ("just over", false),
            ("b2", false),
            ("before", false),
        ])
    );
    // One that is on is not over.
    assert_eq!(
        upcoming_of(vec![one("on", 22)], at(22, 9, 30)),
        is(&[("on", true)])
    );
}

#[test]
fn a_meeting_in_two_calendars_is_one_result() {
    let mut team = event(("work", "team"), "copy", at(23, 9, 0), at(23, 10, 0));
    let own = event(("home", "own"), "own", at(23, 9, 0), at(23, 10, 0));
    team.uid = own.uid.clone();
    let found = upcoming_of(vec![team, own], at(22, 9, 0));
    assert_eq!(found, [("own".to_string(), true)]);
}

#[test]
fn a_meeting_the_user_organises_is_found_as_the_copy_to_change() {
    let mut asked = event(("home", "own"), "asked", at(23, 9, 0), at(23, 10, 0));
    (asked.mine, asked.can_change) = (false, false);
    asked.answer = Some(Answer::Yes);
    let mut own = event(("work", "team"), "own", at(23, 9, 0), at(23, 10, 0));
    own.uid = asked.uid.clone();
    own.guests = vec![Default::default()];
    for events in [vec![asked.clone(), own.clone()], vec![own, asked]] {
        let found = upcoming_of(events, at(22, 9, 0));
        assert_eq!(found, [("own".to_string(), true)]);
    }
}

#[test]
fn a_meeting_moved_since_is_found_as_the_page_shows_it() {
    let now = at(22, 9, 0);
    let guest = Guest {
        email: "home@example.com".into(),
        ..Guest::default()
    };
    let of = |place, id: &str, hour, series: bool| Event {
        uid: "review".into(),
        guests: vec![guest.clone()],
        series: series.then(|| place_of(place)),
        original: series.then(|| When::At(at(23, 11, 0).to_utc())),
        ..event(place, id, at(23, hour, 0), at(23, hour + 1, 0))
    };
    for series in [false, true] {
        // The invited account still has it earlier.
        let own = of(("work", "team"), "own", 15, series);
        let asked = Event {
            mine: false,
            can_change: false,
            answer: Some(Answer::Yes),
            ..of(("home", "own"), "asked", 11, series)
        };
        for events in [vec![own.clone(), asked.clone()], vec![asked, own]] {
            assert_eq!(upcoming_of(events, now), [("own".into(), true)]);
        }
    }
}

fn place_of((account, calendar): (&str, &str)) -> String {
    format!("{account}/{calendar}")
}

#[test]
fn search_opens_with_the_keys_in_the_sidebar_too() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    cx.simulate_keystrokes("tab");
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.pane == Pane::Sidebar));
    cx.simulate_keystrokes("/");
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.calendar.search.is_some()));
}
