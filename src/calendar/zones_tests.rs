//! The second column of hours, whatever the time zone of the computer the tests run on.

use chrono::Offset as _;

use super::super::tests::{Cx, on_the_calendar};
use super::*;

fn day(month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, month, day).unwrap()
}

/// Moves this clock's hours as the one here goes: by the minutes between the two.
fn hours(name: &str, on: NaiveDate) -> i32 {
    let noon = grid::minute_of(on, layout::DAY / 2);
    let there = Clock::named(name).unwrap().ahead(noon.to_utc());
    there - noon.offset().fix().local_minus_utc() / 60
}

#[test]
fn an_hour_here_is_named_by_the_other_clock_also_half_an_hour_away() {
    let today = day(12, 22);
    for (name, is_half) in [("America/New_York", false), ("Asia/Kolkata", true)] {
        let clock = Clock::named(name).unwrap();
        let beside = Beside::on(clock, &[today], today).unwrap();
        let ahead = hours(name, today);
        let minute = (13 * 60 + ahead).rem_euclid(24 * 60) as u32;
        let said = match minute % 60 {
            0 => when::hour_name(minute / 60),
            _ => when::clock(minute / 60, minute % 60, when::TIME),
        };
        assert_eq!(beside.hour_name(13), said);
        assert_eq!(minute.is_multiple_of(60), !is_half || ahead % 60 == 0);
        assert!(beside.changes.is_none());
    }
}

#[test]
fn the_day_the_clocks_change_is_said() {
    // New York's go back on 1 November 2026. Where this computer's do too, nothing changes.
    let week: Vec<NaiveDate> = (0..7).map(|n| days_away(day(10, 28), n)).collect();
    let clock = Clock::named("America/New_York").unwrap();
    let beside = Beside::on(clock, &week, day(12, 22)).unwrap();
    let is_together = hours("America/New_York", week[0]) == hours("America/New_York", week[6]);
    let expected = (!is_together).then_some(day(11, 1));
    assert_eq!(beside.changes, expected);
}

#[test]
fn a_city_is_found_by_its_name_or_its_distance() {
    let now = grid::minute_of(day(12, 22), 600).to_utc();
    let names = |typed: &str| -> Vec<String> {
        let found = found(typed, None, now).into_iter().flatten();
        found.map(|clock| clock.city()).collect()
    };
    assert_eq!(names("new y"), ["New York"]);
    assert_eq!(names("york"), ["New York"]);
    assert!(names("gmt+5:30").contains(&"Kolkata".to_string()));
    assert!(names("nowhere").is_empty());
    assert_eq!(found("", None, now)[0], None);
}

#[test]
fn none_is_found_by_its_name_and_stays_in_sight_over_the_city_picked() {
    let now = grid::minute_of(day(12, 22), 600).to_utc();
    let picked = Clock::named("Asia/Tokyo");
    let none = name_of(None);
    assert_eq!(found(&none, picked, now), [None]);
    assert_eq!(found(&none.to_uppercase(), picked, now), [None]);
    // A city that starts the same comes first: Return takes it.
    let few: String = none.chars().take(2).collect();
    let both = found(&few, picked, now);
    assert!(both.len() > 1 && both[0].is_some() && both.last() == Some(&None));
    let all = choices(picked);
    assert_eq!(all[..2], [None, picked]);
    // Each once.
    assert_eq!(all.len(), choices(None).len());
    assert_eq!(all.iter().filter(|clock| **clock == picked).count(), 1);
}

fn second(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> Option<String> {
    nimbra.read_with(cx, |n, _| n.calendar.prefs.second_zone.clone())
}

#[test]
fn a_click_over_the_hours_picks_a_city_by_keyboard_and_none_takes_it_away() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let open = |cx: &mut Cx| {
        let there = cx.debug_bounds("calendar-zone").expect("over the hours");
        cx.simulate_click(there.center(), gpui::Modifiers::default());
        cx.run_until_parked();
    };
    let width = |cx: &mut Cx| cx.debug_bounds("calendar-zone").unwrap().size.width;
    let alone = width(cx);
    open(cx);
    cx.simulate_input("new");
    cx.run_until_parked();
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(second(&nimbra, cx).as_deref(), Some("America/New_York"));
    assert!(width(cx) > alone);
    // Esc closes the list alone.
    open(cx);
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(n.calendar.zone_picking.is_none() && n.on_calendar())
    });
    open(cx);
    for _ in 0..200 {
        cx.simulate_keystrokes("up");
    }
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(second(&nimbra, cx), None);
}
