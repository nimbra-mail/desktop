//! When an event reminds the user, chosen in its form: what the list offers, and how it is
//! said.

use nimbra_core::calendar::Reminds;

use super::*;
use crate::when;

/// A new event's, when its calendar's provider does not say what it gives them.
const USUAL: u32 = 10;
const DAY: u32 = layout::DAY;
/// Minutes before an event with hours.
const HOURS: [u32; 7] = [0, 5, 10, 15, 30, 60, DAY];
/// Minutes before the first minute of a whole day: the day before at 18:00, then at 9:00.
/// Google keeps none after an event starts, so none is offered on the day itself.
const DAYS: [u32; 2] = [6 * 60, 15 * 60];

/// What was chosen in a form, for hours and for whole days: each stays as it was while the
/// event is the other.
#[derive(Clone, Copy, Debug, Default)]
pub struct Chosen {
    hours: Option<Option<u32>>,
    days: Option<Option<u32>>,
}

impl Chosen {
    pub fn set(&mut self, all_day: bool, reminder: Option<u32>) {
        *if all_day {
            &mut self.days
        } else {
            &mut self.hours
        } = Some(reminder);
    }

    /// The one chosen, else the one `event` has, else what the calendar gives a new one.
    pub fn of(&self, all_day: bool, event: Option<&Event>, reminds: Reminds) -> Option<u32> {
        let chosen = if all_day { self.days } else { self.hours };
        let its = event.filter(|event| event.start.is_day() == all_day);
        chosen
            .or(its.map(|event| event.reminder))
            .unwrap_or(match reminds {
                _ if all_day => None,
                Reminds::Unsaid => Some(USUAL),
                Reminds::Never => None,
                Reminds::Before(minutes) => Some(minutes),
            })
    }
}

/// The rows of the list, with `now` among them whatever it is.
pub fn choices(all_day: bool, now: Option<u32>) -> Vec<Option<u32>> {
    let offered: &[u32] = if all_day { &DAYS } else { &HOURS };
    let mut rows: Vec<Option<u32>> = offered.iter().copied().map(Some).collect();
    rows.push(None);
    if !rows.contains(&now) {
        rows.push(now);
    }
    rows.sort();
    rows
}

/// "10 min before", or for whole days "The day before at 9:00".
pub fn said(reminder: Option<u32>, all_day: bool) -> SharedString {
    match reminder {
        None => t!("calendar-remind-none"),
        Some(minutes) if all_day => {
            let days = minutes.div_ceil(DAY);
            let any = NaiveDate::from_ymd_opt(2026, 1, 5).unwrap_or_default();
            let time = when::local(grid::minute_of(any, days * DAY - minutes), when::TIME);
            match days {
                0 => t!("calendar-remind-same-day", time = time),
                _ => t!("calendar-remind-days-at", n = days, time = time),
            }
        }
        Some(0) => t!("calendar-remind-start"),
        Some(minutes) if minutes.is_multiple_of(DAY) => {
            t!("calendar-remind-days", n = minutes / DAY)
        }
        Some(minutes) => {
            let length = form::length_said(minutes.into());
            t!("calendar-remind-before", length = length)
        }
    }
}

impl Nimbra {
    /// Whether the user can choose their reminder of an event and change nothing else of it:
    /// someone else's meeting, still to come.
    pub(super) fn is_only_remindable(&self, event: &Event) -> bool {
        let calendar = self.calendar.book.calendar_of(event);
        calendar.is_some_and(|calendar| event.remindable(calendar) && !event.editable(calendar))
            && event.start.moment() > self.calendar.now()
    }
}

#[cfg(test)]
#[path = "remind_tests.rs"]
mod tests;
