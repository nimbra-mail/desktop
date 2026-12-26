//! Another way to repeat for an event that exists: read from its provider first, shown as it
//! is, and changed only once the user picks another. One that cannot be said here exactly is
//! kept. What a change comes to is the engine's (`nimbra_core::calendar::anew`), so the days
//! shown until its provider has it are those it is asked for.

use chrono::TimeZone as _;
use nimbra_core::calendar::anew::{self, Repeats, Series};
use nimbra_core::calendar::repeat::Repeat;
use nimbra_core::calendar::{Draft, Service, Times, When, series};

use super::form::{Choosing, Form};
use super::repeat::{KEPT, Number, Rule};
use super::*;

/// How the event of the form repeats at its provider.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Present {
    /// It is a new event, or one whose repeat is not to be changed here.
    #[default]
    Unsaid,
    Reading,
    /// Its provider could not say.
    Unread,
    Known(Repeats),
}

impl Present {
    fn series(&self) -> Option<&Series> {
        match self {
            Present::Known(Repeats::Series(series)) => Some(series),
            _ => None,
        }
    }

    /// It repeats in a way that has no words here.
    pub fn is_kept(&self) -> bool {
        self.series().is_some_and(|series| series.repeat.is_none())
    }

    fn rule(&self, day: NaiveDate) -> Rule {
        match self.series() {
            Some(series) => match &series.repeat {
                Some(repeat) => Rule::of(Some(repeat), day),
                None => Rule::kept(day),
            },
            None => Rule::once(day),
        }
    }
}

/// Whether `repeat` is another way to repeat than what `was` there.
pub fn is_other(was: &Repeats, repeat: Option<&Repeat>) -> bool {
    match (was, repeat) {
        (Repeats::Once, None) => false,
        (Repeats::Series(series), Some(repeat)) => {
            let known = series.repeat.as_ref();
            !known.is_some_and(|known| known.is_like(repeat))
        }
        _ => true,
    }
}

fn day_of(when: When) -> NaiveDate {
    when.moment().date_naive()
}

impl Form {
    /// The day the rule of the event being changed has it on.
    fn day_in_rule(&self) -> Option<NaiveDate> {
        let event = self.event()?;
        Some(day_of(event.original.unwrap_or(event.start)))
    }

    /// The time of a series that was moved by itself: its day says nothing of the others'.
    fn is_moved_alone(&self) -> bool {
        self.event()
            .is_some_and(|event| event.original.is_some_and(|at| at != event.start))
    }

    /// Whether the form follows the days it repeats on: not those of a repeat left alone.
    pub(super) fn follows_repeat(&self) -> bool {
        self.event().is_none() || (self.anew && !self.is_moved_alone())
    }

    /// The user picks how it repeats from now on. It starts from how it does, on the day the
    /// form has.
    pub(super) fn repeat_anew(&mut self) {
        if self.event().is_none() || self.anew {
            return;
        }
        self.anew = true;
        let to = self.starts().date_naive();
        if let Some(from) = self.day_in_rule().filter(|_| !self.is_moved_alone()) {
            self.repeat.move_to(from, to, self.service);
        }
    }

    /// How it repeats, as its provider has it.
    pub(super) fn show_present(&mut self, cx: &mut App) {
        if let Some(day) = self.day_in_rule() {
            self.anew = false;
            self.repeat = self.present.rule(day);
            self.show_numbers(cx);
        }
    }

    pub(super) fn show_numbers(&self, cx: &mut App) {
        let numbers = [
            (Number::Every, self.repeat.every),
            (Number::Times, self.repeat.times),
        ];
        for (which, n) in numbers {
            let field = self.number_field(which);
            field.update(cx, |field, cx| field.set(n.to_string(), usize::MAX, cx));
        }
    }

    /// The repeat written in place of the one there is, for `Draft`: `None` when that stays.
    pub(super) fn other_repeat(&self) -> Option<(Option<Repeat>, Repeats)> {
        if !self.anew || self.is_elsewhere() || self.repeat.row == KEPT {
            return None;
        }
        let Present::Known(was) = &self.present else {
            return None;
        };
        let repeat = self.repeat.repeat();
        is_other(was, repeat.as_ref()).then(|| (repeat, was.clone()))
    }

    /// What the row of a repeat that cannot be picked says, in place of its list.
    pub(super) fn repeat_said(&self) -> Option<SharedString> {
        match &self.present {
            Present::Unsaid => None,
            Present::Reading => Some(t!("calendar-times-checking")),
            Present::Unread => Some(t!("calendar-repeat-unread")),
            Present::Known(_) => self.is_elsewhere().then(|| self.repeat.said()),
        }
    }

    /// The days to come, from the one in the form. `None` when they depend on which times the
    /// change is for.
    pub(super) fn next_days(&self, cx: &App, most: usize) -> Option<Vec<NaiveDate>> {
        let from = self.repeat.picked();
        let service = self.service;
        let days = |repeat: &Repeat, first: NaiveDate| -> Vec<NaiveDate> {
            let days = repeat.days(first, service);
            days.skip_while(|day| *day < from).take(most).collect()
        };
        let repeat = self.repeat.repeat()?;
        let Some(event) = self.event() else {
            return Some(days(&repeat, from));
        };
        let draft = self.draft(cx);
        if draft.was.is_none() {
            let first = self.present.series().map(|series| day_of(series.first));
            return Some(days(&repeat, first.unwrap_or(from)));
        }
        let mut each = series::choices(service, event, Some(&draft))
            .iter()
            .map(|times| {
                let (repeat, first) = anew::planned(event, &draft, *times, service)?;
                Some(days(&repeat, first))
            });
        let first = each.next()??;
        each.all(|other| other.as_ref() == Some(&first))
            .then_some(first)
    }
}

impl Nimbra {
    /// Finds out how the event of the form repeats, for one whose repeat can be changed.
    pub(super) fn look_repeat(&mut self, cx: &mut Context<Self>) {
        let Some(form) = &self.calendar.form else {
            return;
        };
        let Some(event) = form.event().cloned() else {
            return;
        };
        let is_known = event.series.is_none() || event.original.is_some();
        if form.is_only_reminder() || !event.mine || !is_known || changes::is_not_made_yet(&event) {
            return self.set_present(Present::Unsaid, cx);
        }
        if event.series.is_none() {
            return self.set_present(Present::Known(Repeats::Once), cx);
        }
        let Some(provider) = self.calendar.sync.provider(&event.account).cloned() else {
            return self.set_present(Present::Unread, cx);
        };
        // Written before, it shows as it was written until its provider says what is there.
        if !form.anew {
            self.set_present(Present::Reading, cx);
        }
        cx.spawn(async move |this, cx| {
            let asked = event.clone();
            let read = cx.background_spawn(async move { provider.repeats(&asked) });
            let present = match read.await {
                Ok(repeats @ Repeats::Series(_)) => Present::Known(repeats),
                Ok(Repeats::Once) => Present::Unread,
                Err(error) => {
                    eprintln!("nimbra: calendar: {error:#}");
                    Present::Unread
                }
            };
            this.update(cx, |this, cx| {
                let form = this.calendar.form.as_ref();
                // Another one is written by now.
                if form.is_some_and(|form| form.event() == Some(&event)) {
                    this.set_present(present, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn set_present(&mut self, present: Present, cx: &mut Context<Self>) {
        let Some(form) = &mut self.calendar.form else {
            return;
        };
        let is_known = matches!(present, Present::Known(_));
        // What was written stays: its provider refuses it when the series is another by then.
        if is_known || !form.anew {
            form.present = present;
        }
        if !form.anew {
            form.show_present(cx);
        }
        cx.notify();
    }

    /// The sample's series, as one with a rule that has no words here (`screens`).
    pub(super) fn keep_sample_repeat(&mut self, cx: &mut Context<Self>) {
        let series = self.calendar.form.as_ref();
        let first = series.and_then(|form| Some(form.present.series()?.first));
        if let Some(first) = first {
            let kept = Series::new(None, first, String::new(), Service::Google);
            self.set_present(Present::Known(Repeats::Series(kept)), cx);
        }
    }

    /// The row that says how the event repeats, and opens the ways it can.
    pub(super) fn repeat_row(
        &self,
        t: &Theme,
        form: &Form,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if form.event().is_some() && form.present == Present::Unsaid {
            return None;
        }
        Some(match form.repeat_said() {
            Some(words) => div()
                .id("calendar-repeat-said")
                .role(gpui::Role::Status)
                .aria_label(words.clone())
                .py(dp(7.))
                .pl(dp(9.))
                .min_w(dp(0.))
                .text_color(t.text2)
                .child(words)
                .into_any_element(),
            None => self
                .chooser(t, form, Choosing::Repeat, form.repeat.said(), cx)
                .into_any_element(),
        })
    }
}

/// `when`, on `day` at the same hour here.
fn on_day(when: When, day: NaiveDate) -> Option<When> {
    match when {
        When::Day(_) => Some(When::Day(day)),
        When::At(at) => {
            let there = day.and_time(at.with_timezone(&Local).time());
            let there = Local.from_local_datetime(&there).earliest()?;
            Some(When::At(there.to_utc()))
        }
    }
}

/// When the series is, once `draft` is given to `times` of `event`: its start and end on each
/// of its days from `from` until `to`, which is left out. `None` when it repeats no more, or
/// that cannot be known here.
pub fn times(
    event: &Event,
    draft: &Draft,
    times: Times,
    service: Service,
    (from, to): (NaiveDate, NaiveDate),
) -> Option<Vec<(When, When)>> {
    let (repeat, first) = anew::planned(event, draft, times, service)?;
    // One moved by itself says nothing of the hours of the others.
    let is_moved = (event.start, event.end) != (draft.start, draft.end);
    let base = match event.original.filter(|_| !is_moved) {
        Some(at) => at,
        None => draft.start,
    };
    let days = repeat.days(first, service);
    let days = days.skip_while(|day| *day < from);
    let days = days.take_while(|day| *day < to);
    let at = |day| {
        let start = on_day(base, day)?;
        let end = match (start, draft.start, draft.end) {
            (When::At(start), When::At(from), When::At(to)) => When::At(start + (to - from)),
            (When::Day(start), When::Day(from), When::Day(to)) => When::Day(start + (to - from)),
            _ => return None,
        };
        Some((start, end))
    };
    Some(days.filter_map(at).collect())
}

#[cfg(test)]
#[path = "anew_tests.rs"]
mod tests;
