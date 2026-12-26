//! Where events go: side by side when they overlap, in rows above the hours when they last
//! whole days, and the days a week and a month show. No drawing here (`grid.rs`, `page.rs`).

use chrono::{
    DateTime, Datelike as _, Days, Local, Months, NaiveDate, TimeZone, Timelike as _, Weekday,
};
use nimbra_core::calendar::{Event, last_day};

/// The minutes of a day.
pub const DAY: u32 = 24 * 60;

/// An event's place in a day's column: its minutes, and its lane among those beside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    pub from: u32,
    pub to: u32,
    pub lane: usize,
    pub lanes: usize,
}

/// The minutes of `day` a time from `start` until `end` has, or `None` when it has none.
pub fn minutes_in<Zone: TimeZone>(
    day: NaiveDate,
    start: DateTime<Zone>,
    end: DateTime<Zone>,
) -> Option<(u32, u32)> {
    let minute = |at: &DateTime<Zone>| at.hour() * 60 + at.minute();
    let from = match start.date_naive().cmp(&day) {
        std::cmp::Ordering::Less => 0,
        std::cmp::Ordering::Equal => minute(&start),
        std::cmp::Ordering::Greater => return None,
    };
    let to = match end.date_naive().cmp(&day) {
        std::cmp::Ordering::Less => return None,
        std::cmp::Ordering::Equal => minute(&end),
        std::cmp::Ordering::Greater => DAY,
    };
    // Over the hour the clocks go back, it ends before it starts by the clock on the wall.
    let lasts = (end.clone() - start.clone()).num_minutes() as u32;
    let to = if from >= to && lasts > 0 && start.date_naive() == end.date_naive() {
        (from + lasts).min(DAY)
    } else {
        to
    };
    // Ending at midnight is not being on the next day; an event with no length still shows.
    (to > from || (start == end && start.date_naive() == day)).then_some((from, to))
}

/// Whether an event is drawn above the hours: it lasts whole days, or a day and more.
pub fn is_long(event: &Event) -> bool {
    event.start.is_day() || event.end.moment() - event.start.moment() >= chrono::Duration::days(1)
}

/// The first and last days an event is on.
pub fn days_of(event: &Event) -> (NaiveDate, NaiveDate) {
    let first = event.start.moment().date_naive();
    let end = event.end.moment();
    let last = if end.time() == chrono::NaiveTime::MIN {
        last_day(end.date_naive())
    } else {
        end.date_naive()
    };
    (first, last.max(first))
}

/// Puts events, by their minutes, side by side where they overlap: a group that touches has
/// as many lanes as it needs at once. The places come back in the order given.
pub fn arrange(times: &[(u32, u32)]) -> Vec<Place> {
    let mut order: Vec<usize> = (0..times.len()).collect();
    order.sort_by_key(|&i| (times[i].0, std::cmp::Reverse(times[i].1)));
    let mut places: Vec<Place> = times
        .iter()
        .map(|&(from, to)| Place {
            from,
            to,
            lane: 0,
            lanes: 1,
        })
        .collect();
    let mut group: Vec<usize> = Vec::new();
    let mut group_ends = 0;
    let close = |group: &mut Vec<usize>, places: &mut Vec<Place>| {
        let lanes = group.iter().map(|&i| places[i].lane + 1).max().unwrap_or(1);
        for i in group.drain(..) {
            places[i].lanes = lanes;
        }
    };
    for i in order {
        let (from, to) = times[i];
        if from >= group_ends {
            close(&mut group, &mut places);
        }
        let taken: Vec<usize> = group
            .iter()
            .filter(|&&other| times[other].1 > from)
            .map(|&other| places[other].lane)
            .collect();
        places[i].lane = (0..).find(|lane| !taken.contains(lane)).unwrap_or(0);
        group.push(i);
        group_ends = group_ends.max(to.max(from + 1));
    }
    close(&mut group, &mut places);
    places
}

/// A long event above the hours: its first column, how many it goes over, and its row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bar {
    pub first: usize,
    pub columns: usize,
    pub row: usize,
}

/// Rows for long events over `days`, by their first and last days: each in the first row with
/// room. One outside `days` has none.
pub fn bars(spans: &[(NaiveDate, NaiveDate)], days: &[NaiveDate]) -> Vec<Option<Bar>> {
    let (Some(&opens), Some(&closes)) = (days.first(), days.last()) else {
        return vec![None; spans.len()];
    };
    let mut rows: Vec<Vec<(usize, usize)>> = Vec::new();
    spans
        .iter()
        .map(|&(first, last)| {
            if last < opens || first > closes {
                return None;
            }
            let from = days.iter().position(|day| *day >= first)?;
            let to = days.iter().rposition(|day| *day <= last)?;
            let row = rows
                .iter()
                .position(|row| row.iter().all(|&(a, b)| to < a || from > b))
                .unwrap_or_else(|| {
                    rows.push(Vec::new());
                    rows.len() - 1
                });
            rows[row].push((from, to));
            Some(Bar {
                first: from,
                columns: to - from + 1,
                row,
            })
        })
        .collect()
}

/// The first day of the week `day` is in.
pub fn week_start(day: NaiveDate, starts: Weekday) -> NaiveDate {
    day.week(starts).first_day()
}

pub fn week(day: NaiveDate, starts: Weekday) -> Vec<NaiveDate> {
    week_start(day, starts).iter_days().take(7).collect()
}

/// The weeks that show the month of `day`: as many as it needs, or `rows` of them.
pub fn month(day: NaiveDate, starts: Weekday, rows: Option<usize>) -> Vec<NaiveDate> {
    let first = first_of_month(day);
    let opens = week_start(first, starts);
    let last = first
        .checked_add_months(Months::new(1))
        .and_then(|next| next.checked_sub_days(Days::new(1)))
        .unwrap_or(first);
    let needed = (last - opens).num_days() as usize / 7 + 1;
    opens.iter_days().take(7 * rows.unwrap_or(needed)).collect()
}

pub fn first_of_month(day: NaiveDate) -> NaiveDate {
    day.with_day(1).unwrap_or(day)
}

/// The same day `by` months away, or the last of a shorter month.
pub fn months_away(day: NaiveDate, by: i32) -> NaiveDate {
    let months = Months::new(by.unsigned_abs());
    if by < 0 {
        day.checked_sub_months(months)
    } else {
        day.checked_add_months(months)
    }
    .unwrap_or(day)
}

pub fn days_away(day: NaiveDate, by: i64) -> NaiveDate {
    day.checked_add_signed(chrono::Duration::days(by))
        .unwrap_or(day)
}

pub fn is_weekend(day: NaiveDate) -> bool {
    matches!(day.weekday(), Weekday::Sat | Weekday::Sun)
}

/// "GMT+1": the time zone of a moment here, summer time or not.
pub fn zone_said(at: DateTime<Local>) -> String {
    gmt_said(at.offset().local_minus_utc() / 60)
}

/// "GMT+5:30": a distance to GMT, in minutes.
pub fn gmt_said(offset: i32) -> String {
    let sign = if offset < 0 { '-' } else { '+' };
    match (offset.abs() / 60, offset.abs() % 60) {
        (hours, 0) => format!("GMT{sign}{hours}"),
        (hours, minutes) => format!("GMT{sign}{hours}:{minutes:02}"),
    }
}

/// The closest quarter of an hour.
pub fn quarter(minutes: f32) -> u32 {
    ((minutes / 15.).round().max(0.) as u32 * 15).min(DAY)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on(month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, month, day).unwrap()
    }

    fn at(day: u32, hour: u32, minute: u32) -> DateTime<Local> {
        Local
            .with_ymd_and_hms(2026, 12, day, hour, minute, 0)
            .unwrap()
    }

    #[test]
    fn events_that_overlap_go_side_by_side_and_the_others_have_the_whole_width() {
        let hour = 60;
        // Three that hold each other up in two lanes, then one on its own.
        let times = [
            (9 * hour, 11 * hour),
            (10 * hour, 12 * hour),
            (11 * hour, 13 * hour),
            (15 * hour, 16 * hour),
        ];
        let placed = arrange(&times);
        let lanes: Vec<_> = placed.iter().map(|p| (p.lane, p.lanes)).collect();
        assert_eq!(lanes, [(0, 2), (1, 2), (0, 2), (0, 1)]);
        // Two at the same time: the longer one first. Touching is not overlapping.
        let placed = arrange(&[(540, 570), (540, 600), (600, 660)]);
        let lanes: Vec<_> = placed.iter().map(|p| (p.lane, p.lanes)).collect();
        assert_eq!(lanes, [(1, 2), (0, 2), (0, 1)]);
        assert!(arrange(&[]).is_empty());
    }

    #[test]
    fn an_event_over_midnight_is_on_both_days_and_one_that_ends_there_is_not() {
        assert_eq!(
            minutes_in(on(12, 22), at(22, 23, 0), at(23, 1, 30)),
            Some((1380, DAY))
        );
        assert_eq!(
            minutes_in(on(12, 23), at(22, 23, 0), at(23, 1, 30)),
            Some((0, 90))
        );
        assert_eq!(minutes_in(on(12, 23), at(22, 23, 0), at(23, 0, 0)), None);
        assert_eq!(minutes_in(on(12, 21), at(22, 23, 0), at(23, 0, 0)), None);
        // With no length it still has its place.
        assert_eq!(
            minutes_in(on(12, 22), at(22, 9, 0), at(22, 9, 0)),
            Some((540, 540))
        );
    }

    #[test]
    fn an_event_over_the_hour_the_clocks_go_back_keeps_its_length() {
        let at = |hour, minute, offset| {
            let zone = chrono::FixedOffset::east_opt(offset * 3600).unwrap();
            zone.with_ymd_and_hms(2026, 10, 25, hour, minute, 0)
                .unwrap()
        };
        let day = on(10, 25);
        assert_eq!(
            minutes_in(day, at(2, 30, 2), at(2, 15, 1)),
            Some((150, 195))
        );
        assert_eq!(
            minutes_in(day, at(2, 30, 2), at(2, 30, 1)),
            Some((150, 210))
        );
        assert_eq!(minutes_in(day, at(1, 0, 2), at(4, 0, 1)), Some((60, 240)));
    }

    #[test]
    fn long_events_share_rows_when_they_can() {
        let days = week(on(12, 22), Weekday::Mon);
        let spans = [
            (on(12, 21), on(12, 23)),
            (on(12, 25), on(12, 25)),
            (on(12, 23), on(12, 26)),
            (on(12, 1), on(12, 2)),
            (on(12, 26), on(12, 31)),
        ];
        let found = bars(&spans, &days);
        let bar = |first, columns, row| {
            Some(Bar {
                first,
                columns,
                row,
            })
        };
        assert_eq!(
            found,
            [bar(0, 3, 0), bar(4, 1, 0), bar(2, 4, 1), None, bar(5, 2, 0)]
        );
    }

    #[test]
    fn a_month_shows_whole_weeks_from_the_day_they_start_on() {
        let december = month(on(12, 22), Weekday::Mon, None);
        assert_eq!((december[0], december.len()), (on(11, 30), 35));
        assert_eq!(month(on(12, 22), Weekday::Mon, Some(6)).len(), 42);
        let sunday = month(on(12, 22), Weekday::Sun, None);
        assert_eq!(sunday[0], on(11, 29));
        assert_eq!(month(on(2, 10), Weekday::Mon, None)[0], on(1, 26));
    }

    #[test]
    fn a_month_away_stays_in_that_month() {
        assert_eq!(months_away(on(1, 31), 1), on(2, 28));
        assert_eq!(months_away(on(3, 31), -1), on(2, 28));
    }

    #[test]
    fn a_time_lands_on_a_quarter() {
        assert_eq!([7., 8., 22., 1439., -5.].map(quarter), [0, 15, 15, DAY, 0]);
    }
}
