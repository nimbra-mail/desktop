//! How an event of a file repeats (RRULE), as Nimbra's own events do: only what comes to the
//! very same times. The rest is said to be otherwise (`Comes::Otherwise`).

use std::collections::BTreeSet;

use chrono::{Datelike as _, Local, NaiveDate, TimeZone as _, Weekday};
use nimbra_core::calendar::Service;
use nimbra_core::calendar::repeat::{
    Ends, LAST_DATE, LAST_WEEK, MOST_EVERY, MOST_TIMES, On, Repeat, week_of, weekday,
};

use super::{Comes, Line, When, Zone, clock, exactly, in_zone};

/// The times compared with those of the file's own time zone, and over how many days: the
/// clocks change twice a year, and a country's rules now and then.
const COMPARED: usize = 400;
const FOR_DAYS: i64 = 6 * 366;

/// `starts`, the line `start` was read from.
pub fn comes(props: &[&Line], starts: &Line, start: When, zones: &[Zone]) -> Comes {
    let all = |name: &str| props.iter().filter(|p| p.name == name).collect::<Vec<_>>();
    let has = |name: &str| props.iter().any(|p| p.name == name);
    // One time of a series, by itself.
    if let [one] = all("RECURRENCE-ID").as_slice() {
        let is_only_that = one.param("RANGE").is_none() && exactly(one, zones).is_some();
        return match is_only_that {
            true => Comes::Once,
            false => Comes::Otherwise,
        };
    }
    let is_changed = ["RDATE", "EXDATE", "EXRULE", "RECURRENCE-ID"]
        .into_iter()
        .any(has);
    let again = match all("RRULE").as_slice() {
        [] if !is_changed => return Comes::Once,
        [one] if !is_changed => read(&one.value, start, zones, starts),
        _ => None,
    };
    let again = again.filter(|repeat| is_kept_here(repeat, starts, start, zones));
    again.map_or(Comes::Otherwise, Comes::Again)
}

fn day_of_week(name: &str) -> Option<u8> {
    const DAYS: [&str; 7] = ["MO", "TU", "WE", "TH", "FR", "SA", "SU"];
    let at = DAYS.iter().position(|day| day.eq_ignore_ascii_case(name))?;
    Some(at as u8)
}

/// "-1SU": the last Sunday. Without a number, every one.
fn nth_day(text: &str) -> Option<(Option<i32>, u8)> {
    let (nth, day) = text.split_at_checked(text.len().checked_sub(2)?)?;
    let nth = match nth {
        "" => None,
        nth => Some(nth.trim_start_matches('+').parse().ok()?),
    };
    Some((nth, day_of_week(day)?))
}

/// Of its weekday in a month, as `On::MonthDays` counts: the fifth is not its last.
fn week(nth: i32) -> Option<u8> {
    match nth {
        1..=4 => Some(nth as u8),
        -1 => Some(LAST_WEEK),
        _ => None,
    }
}

fn read(rule: &str, start: When, zones: &[Zone], starts: &Line) -> Option<Repeat> {
    let first = start.date();
    let mut parts: Vec<(String, &str)> = Vec::new();
    for part in rule.trim().split(';').filter(|part| !part.is_empty()) {
        let (name, value) = part.split_once('=')?;
        let name = name.trim().to_ascii_uppercase();
        let is_known = matches!(
            name.as_str(),
            "FREQ"
                | "INTERVAL"
                | "COUNT"
                | "UNTIL"
                | "WKST"
                | "BYDAY"
                | "BYMONTHDAY"
                | "BYMONTH"
                | "BYSETPOS"
        );
        if !is_known || parts.iter().any(|(known, _)| *known == name) {
            return None;
        }
        parts.push((name, value.trim()));
    }
    let part = |name: &str| parts.iter().find(|(n, _)| n == name).map(|(_, v)| *v);
    let days = part("BYDAY").map(|days| days.split(',').map(nth_day).collect::<Option<Vec<_>>>());
    let days = match days {
        Some(days) => Some(days?),
        None => None,
    };
    let dates = part("BYMONTHDAY").map(|dates| {
        let date = |date: &str| match date.parse::<i32>().ok()? {
            -1 => Some(LAST_DATE),
            date @ 1..=31 => Some(date as u8),
            _ => None,
        };
        dates.split(',').map(date).collect::<Option<BTreeSet<_>>>()
    });
    let dates = match dates {
        Some(dates) => Some(dates?),
        None => None,
    };
    let (month, place) = (part("BYMONTH"), part("BYSETPOS"));
    let plain = |days: &[(Option<i32>, u8)]| {
        let plain = days.iter().map(|(nth, day)| nth.is_none().then_some(*day));
        plain.collect::<Option<BTreeSet<u8>>>()
    };
    let every: u32 = part("INTERVAL").map_or(Some(1), |n| n.parse().ok())?;
    let on = match part("FREQ")?.to_ascii_uppercase().as_str() {
        "DAILY" if (&dates, month, place) == (&None, None, None) => match &days {
            None => On::Days,
            Some(days) if every == 1 => On::Weeks(plain(days)?),
            Some(_) => return None,
        },
        "WEEKLY" if (&dates, month, place) == (&None, None, None) => On::Weeks(match &days {
            Some(days) => plain(days)?,
            None => [weekday(first)].into(),
        }),
        "MONTHLY" if month.is_none() => match (dates, days) {
            (None, None) if place.is_none() => On::MonthDates([first.day() as u8].into()),
            (Some(dates), None) if place.is_none() => On::MonthDates(dates),
            (None, Some(days)) => month_days(&days, place)?,
            _ => return None,
        },
        "YEARLY" => {
            let is_its_month = |month: &str| month.parse() == Ok(first.month());
            if !month.is_none_or(is_its_month) {
                return None;
            }
            match (dates, days) {
                (None, None) if place.is_none() => On::YearDate,
                (Some(dates), None) if place.is_none() && month.is_some() => {
                    (dates == [first.day() as u8].into()).then_some(On::YearDate)?
                }
                (None, Some(days)) if month.is_some() => {
                    let its = On::MonthDays {
                        weeks: [week_of(first)].into(),
                        days: [weekday(first)].into(),
                    };
                    (month_days(&days, place)? == its).then_some(On::YearDay)?
                }
                _ => return None,
            }
        }
        _ => return None,
    };
    let ends = match (part("COUNT"), part("UNTIL")) {
        (None, None) => Ends::Never,
        (Some(times), None) => {
            let times = times.parse().ok()?;
            Ends::After((1..=MOST_TIMES).contains(&times).then_some(times)?)
        }
        (None, Some(until)) => Ends::On(last_day(until, start, zones, starts)?),
        _ => return None,
    };
    let week_start = match part("WKST") {
        Some(day) => Weekday::try_from(day_of_week(day)?).ok()?,
        None => Weekday::Mon,
    };
    (1..=MOST_EVERY).contains(&every).then_some(Repeat {
        every,
        on,
        ends,
        week_start,
    })
}

/// "1TU,3TU", or "TU" with the place it has among them: every week of every day it names.
fn month_days(days: &[(Option<i32>, u8)], place: Option<&str>) -> Option<On> {
    let days: BTreeSet<(u8, u8)> = match (days, place) {
        ([(None, day)], Some(place)) => [(week(place.parse().ok()?)?, *day)].into(),
        (days, None) => {
            let days = days.iter().map(|(nth, day)| Some((week((*nth)?)?, *day)));
            days.collect::<Option<_>>()?
        }
        _ => return None,
    };
    let weeks: BTreeSet<u8> = days.iter().map(|(week, _)| *week).collect();
    let weekdays: BTreeSet<u8> = days.iter().map(|(_, day)| *day).collect();
    (weeks.len() * weekdays.len() == days.len()).then_some(On::MonthDays {
        weeks,
        days: weekdays,
    })
}

/// The last day it can be on, for its UNTIL: a day, or the last moment it can start.
fn last_day(until: &str, start: When, zones: &[Zone], starts: &Line) -> Option<NaiveDate> {
    let first = start.date();
    let last = match start {
        _ if until.len() == 8 => NaiveDate::parse_from_str(until, "%Y%m%d").ok()?,
        When::Day(_) => clock(until.trim_end_matches(['Z', 'z']))?.date(),
        When::At(start) => {
            // Without a zone of its own, it is in the one of the event.
            let until = Line {
                name: "UNTIL".into(),
                params: match until.ends_with(['Z', 'z']) {
                    true => Vec::new(),
                    false => starts.params.clone(),
                },
                value: until.to_string(),
            };
            let When::At(until) = exactly(&until, zones)? else {
                return None;
            };
            let day = until.date_naive();
            match until.time() >= start.time() {
                true => day,
                false => day.pred_opt()?,
            }
        }
    };
    (last >= first).then_some(last)
}

/// `repeat` has the very times of the file, on the clocks here: `start` is its first, and in
/// another time zone, the hour and the day are the same here all along.
fn is_kept_here(repeat: &Repeat, starts: &Line, start: When, zones: &[Zone]) -> bool {
    let first = start.date();
    let horizon = first + chrono::Duration::days(FOR_DAYS);
    let mut days = repeat
        .days(first, Service::Google)
        .take(COMPARED)
        .take_while(|day| *day <= horizon)
        .peekable();
    if days.peek() != Some(&first) {
        return false;
    }
    let When::At(start) = start else {
        return true;
    };
    let value = starts.value.trim();
    let is_utc = value.ends_with(['Z', 'z']);
    let tzid = starts.param("TZID").filter(|_| !is_utc);
    // On the clocks wherever one is.
    if !is_utc && tzid.is_none() {
        return true;
    }
    let Some(there) = clock(value.trim_end_matches(['Z', 'z'])) else {
        return false;
    };
    // An hour that the clocks here skip one night: the calendar moves it, as the file's does.
    let is_skipped = |day: NaiveDate| {
        let here = day.and_time(start.time());
        Local.from_local_datetime(&here).earliest().is_none()
    };
    days.all(|day| {
        let naive = day.and_time(there.time());
        let at = match tzid {
            None => Some(naive.and_utc().with_timezone(&Local)),
            Some(tzid) => in_zone(naive, tzid, zones),
        };
        at.is_some_and(|at| {
            is_skipped(day) || (at.date_naive() == day && at.time() == start.time())
        })
    })
}

#[cfg(test)]
mod tests {
    use super::super::events;
    use super::*;

    fn of(lines: &str) -> Comes {
        let ics = format!("BEGIN:VEVENT\nUID:r\n{lines}\nEND:VEVENT");
        events(&ics).remove(0).comes
    }

    /// From Tuesday 22 December 2026, the fourth of its month, on the clocks here.
    fn from_tuesday(rule: &str) -> Option<Repeat> {
        match of(&format!("DTSTART:20261222T100000\nRRULE:{rule}")) {
            Comes::Again(repeat) => Some(repeat),
            Comes::Otherwise => None,
            Comes::Once => panic!("{rule}: it repeats"),
        }
    }

    fn set(all: &[u8]) -> BTreeSet<u8> {
        all.iter().copied().collect()
    }

    #[test]
    fn a_rule_is_read_as_the_repeat_it_is() {
        let on = |rule: &str| from_tuesday(rule).unwrap_or_else(|| panic!("{rule}"));
        for (rule, every, expected) in [
            ("FREQ=DAILY", 1, On::Days),
            (
                "FREQ=DAILY;BYDAY=MO,TU,WE,TH,FR",
                1,
                On::Weeks(set(&[0, 1, 2, 3, 4])),
            ),
            ("FREQ=WEEKLY;INTERVAL=2", 2, On::Weeks(set(&[1]))),
            ("freq=weekly;byday=tu,th", 1, On::Weeks(set(&[1, 3]))),
            ("FREQ=MONTHLY", 1, On::MonthDates(set(&[22]))),
            (
                "FREQ=MONTHLY;BYMONTHDAY=22,-1",
                1,
                On::MonthDates(set(&[22, LAST_DATE])),
            ),
            (
                "FREQ=MONTHLY;BYDAY=2TU,4TU",
                1,
                On::MonthDays {
                    weeks: set(&[2, 4]),
                    days: set(&[1]),
                },
            ),
            (
                "FREQ=MONTHLY;BYDAY=TU;BYSETPOS=4",
                1,
                On::MonthDays {
                    weeks: set(&[4]),
                    days: set(&[1]),
                },
            ),
            ("FREQ=YEARLY", 1, On::YearDate),
            ("FREQ=YEARLY;BYMONTH=12;BYMONTHDAY=22", 1, On::YearDate),
            ("FREQ=YEARLY;BYMONTH=12;BYDAY=4TU", 1, On::YearDay),
        ] {
            let repeat = on(rule);
            assert_eq!((repeat.every, repeat.on), (every, expected), "{rule}");
        }
        assert_eq!(on("FREQ=DAILY;COUNT=5").ends, Ends::After(5));
        let day = |text: &str| Ends::On(text.parse().unwrap());
        assert_eq!(on("FREQ=DAILY;UNTIL=20270105").ends, day("2027-01-05"));
        // At ten, or a minute short of it: that day has none anymore.
        for (until, last) in [("T100000", "2027-01-05"), ("T095900", "2027-01-04")] {
            let rule = format!("FREQ=DAILY;UNTIL=20270105{until}");
            assert_eq!(on(&rule).ends, day(last), "{rule}");
        }
        assert_eq!(
            on("FREQ=WEEKLY;INTERVAL=2;WKST=SU").week_start,
            Weekday::Sun
        );
    }

    #[test]
    fn a_rule_that_cannot_be_the_same_is_not_made_something_close_to_it() {
        for rule in [
            "FREQ=HOURLY",
            "FREQ=DAILY;BYHOUR=9,14",
            "FREQ=DAILY;INTERVAL=2;BYDAY=TU",
            "FREQ=DAILY;INTERVAL=0",
            "FREQ=DAILY;INTERVAL=100",
            "FREQ=DAILY;COUNT=0",
            "FREQ=DAILY;COUNT=1000",
            "FREQ=DAILY;COUNT=3;UNTIL=20270105",
            "FREQ=DAILY;UNTIL=20261201",
            "FREQ=DAILY;UNTIL=soon",
            "FREQ=DAILY;FREQ=WEEKLY",
            "FREQ=WEEKLY;BYDAY=2TU",
            // Its first time would be another day.
            "FREQ=WEEKLY;BYDAY=WE",
            "FREQ=MONTHLY;BYMONTHDAY=-2",
            "FREQ=MONTHLY;BYDAY=TU",
            "FREQ=MONTHLY;BYDAY=5TU",
            "FREQ=MONTHLY;BYDAY=4TU,1TH",
            "FREQ=MONTHLY;BYDAY=MO,TU,WE,TH,FR;BYSETPOS=-1",
            "FREQ=MONTHLY;BYMONTH=12",
            "FREQ=YEARLY;BYMONTH=6",
            "FREQ=YEARLY;BYDAY=4TU",
            "FREQ=YEARLY;BYWEEKNO=52",
            "FREQ=",
            "FREQ=DAILY;BYDAY=日",
        ] {
            assert_eq!(from_tuesday(rule), None, "{rule}");
        }
    }

    #[test]
    fn dates_left_out_added_or_changed_are_not_lost_in_silence() {
        let start = "DTSTART:20261222T100000\nRRULE:FREQ=WEEKLY";
        for more in [
            "EXDATE:20261229T100000",
            "RDATE:20261230T100000",
            "EXRULE:FREQ=MONTHLY",
            "RRULE:FREQ=MONTHLY",
        ] {
            assert_eq!(of(&format!("{start}\n{more}")), Comes::Otherwise, "{more}");
        }
        assert!(matches!(of(start), Comes::Again(_)));
        assert_eq!(of("DTSTART:20261222T100000"), Comes::Once);
        let dates = "DTSTART:20261222T100000\nRDATE:20261230T100000";
        assert_eq!(of(dates), Comes::Otherwise);
        // One of its times moved or called off, in an event of its own, dated or not.
        for changed in ["DTSTART:20261230T100000", "STATUS:CANCELLED"] {
            let ics = format!(
                "BEGIN:VEVENT\nUID:r\n{start}\nEND:VEVENT\n\
BEGIN:VEVENT\nUID:r\nRECURRENCE-ID:20261229T100000\n{changed}\nEND:VEVENT"
            );
            assert_eq!(events(&ics)[0].comes, Comes::Otherwise, "{changed}");
        }
        // That one alone is an event of its own; from it on, it is not.
        let one = "DTSTART:20261230T100000\nRECURRENCE-ID";
        assert_eq!(of(&format!("{one}:20261229T100000")), Comes::Once);
        let on = format!("{one};RANGE=THISANDFUTURE:20261229T100000");
        assert_eq!(of(&on), Comes::Otherwise);
    }

    #[test]
    fn hours_that_follow_other_clocks_are_not_kept() {
        // Its clocks change by half an hour: like nowhere else.
        let there = "DTSTART;TZID=Australia/Lord_Howe:20261222T100000";
        assert_eq!(of(&format!("{there}\nRRULE:FREQ=WEEKLY")), Comes::Otherwise);
        // Whole days, and the clocks wherever one is, are the same here.
        for start in ["DTSTART;VALUE=DATE:20261222", "DTSTART:20261222T100000"] {
            let comes = of(&format!("{start}\nRRULE:FREQ=WEEKLY"));
            assert!(matches!(comes, Comes::Again(_)), "{start}");
        }
        // The clocks here, by their name.
        let here = jiff::tz::TimeZone::system();
        if let Some(name) = here.iana_name() {
            let start = format!("DTSTART;TZID={name}:20261222T100000\nRRULE:FREQ=WEEKLY");
            assert!(matches!(of(&start), Comes::Again(_)), "{name}");
        }
    }

    #[test]
    fn a_file_made_to_be_slow_is_read_at_once() {
        let one = "BEGIN:VEVENT\nUID:x\nDTSTART;TZID=Europe/Paris:20280229T100000\n\
RRULE:FREQ=YEARLY;INTERVAL=99\nEND:VEVENT\n";
        let all: String = (0..50)
            .map(|i| one.replace("UID:x", &format!("UID:{i}")))
            .collect();
        let started = std::time::Instant::now();
        assert_eq!(events(&all).len(), 50);
        assert!(started.elapsed() < std::time::Duration::from_secs(5));
    }
}
