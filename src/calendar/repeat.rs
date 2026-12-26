//! How an event comes back, as the form asks it: usual ways that follow from its day, and
//! its own settings under them. What it comes to (`Repeat`) and which days that is are the
//! engine's (`nimbra_core::calendar::repeat`), so the days read here are the provider's.

use std::collections::BTreeSet;

use chrono::{Datelike as _, Weekday};
use gpui::FocusHandle;
use nimbra_core::calendar::Service;
use nimbra_core::calendar::repeat::{
    self, Ends, LAST_DATE, LAST_WEEK, MOST_EVERY, MOST_TIMES, On, Repeat, week_of, weekday,
};

use super::form::{Choosing, Form};
use super::*;
use crate::input::{InputEvent, TextInput};
use crate::when;

/// The rows of the list, the last one opening the settings.
pub const ROWS: usize = 9;
pub const CUSTOM: usize = ROWS - 1;
/// After them, for an event that repeats in a way that has no words here: it stays as it is.
pub const KEPT: usize = ROWS;
/// The dates of a row of the month, and the squares: 1 to 31, then the last day.
pub const DATES_A_ROW: usize = 11;
pub const DATES: usize = LAST_DATE as usize;
/// The next days said.
const NEXT: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Days,
    Weeks,
    Months,
    Years,
}

impl Unit {
    pub const ALL: [Unit; 4] = [Unit::Days, Unit::Weeks, Unit::Months, Unit::Years];

    pub fn said(self, n: u32) -> SharedString {
        match self {
            Unit::Days => t!("calendar-repeat-unit-days", n = n),
            Unit::Weeks => t!("calendar-repeat-unit-weeks", n = n),
            Unit::Months => t!("calendar-repeat-unit-months", n = n),
            Unit::Years => t!("calendar-repeat-unit-years", n = n),
        }
    }

    /// "Every", before the number.
    fn before(self) -> SharedString {
        let unit = match self {
            Unit::Days => "day",
            Unit::Weeks => "week",
            Unit::Months => "month",
            Unit::Years => "year",
        };
        t!("calendar-repeat-before", unit = unit)
    }

    fn every(self, n: u32) -> SharedString {
        match (self, n) {
            (Unit::Days, 1) => t!("calendar-repeat-daily"),
            (Unit::Weeks, 1) => t!("calendar-repeat-weekly"),
            (Unit::Months, 1) => t!("calendar-repeat-monthly"),
            (Unit::Years, 1) => t!("calendar-repeat-yearly"),
            _ => {
                let (before, unit) = (self.before(), self.said(n));
                t!(
                    "calendar-repeat-every",
                    before = before.as_ref(),
                    n = n,
                    unit = unit.as_ref()
                )
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    Never,
    On,
    After,
}

impl Ending {
    pub const ALL: [Ending; 3] = [Ending::Never, Ending::On, Ending::After];

    pub fn said(self) -> SharedString {
        match self {
            Ending::Never => t!("calendar-repeat-end-never"),
            Ending::On => t!("calendar-repeat-end-date"),
            Ending::After => t!("calendar-repeat-end-times"),
        }
    }
}

/// One of the settings that several can be chosen of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pick {
    Weekday(u8),
    Date(u8),
    /// Which of its weekdays in the month, and which weekday.
    Week(u8),
    MonthWeekday(u8),
}

/// What the form holds of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    /// The day the user chose. The event is on the first that fits from there.
    picked: NaiveDate,
    /// The row of the list it is.
    pub row: usize,
    pub unit: Unit,
    pub every: u32,
    weekdays: BTreeSet<u8>,
    dates: BTreeSet<u8>,
    weeks: BTreeSet<u8>,
    month_weekdays: BTreeSet<u8>,
    /// By the date, and not by the day of the week: each month or year.
    by_date: bool,
    pub ending: Ending,
    pub until: NaiveDate,
    pub times: u32,
    /// The day weeks start on: the user's, or the one it had already.
    week_start: Weekday,
}

impl Rule {
    pub fn once(picked: NaiveDate) -> Self {
        Rule {
            picked,
            row: 0,
            unit: Unit::Weeks,
            every: 1,
            weekdays: [weekday(picked)].into(),
            dates: [picked.day() as u8].into(),
            weeks: [week_of(picked)].into(),
            month_weekdays: [weekday(picked)].into(),
            by_date: true,
            ending: Ending::Never,
            until: days_away(picked, 182),
            times: 10,
            week_start: when::week_start(),
        }
    }

    /// A way that has no words here, for an event on `picked`.
    pub fn kept(picked: NaiveDate) -> Self {
        Self::usual(KEPT, picked)
    }

    pub fn picked(&self) -> NaiveDate {
        self.picked
    }

    /// The usual way of row `row` for an event chosen on `picked`.
    fn usual(row: usize, picked: NaiveDate) -> Self {
        let mut rule = Rule {
            row,
            ..Self::once(picked)
        };
        match row {
            1 => rule.unit = Unit::Days,
            2 => rule.weekdays = (0..5).collect(),
            4 => rule.every = 2,
            5 | 6 => {
                rule.unit = Unit::Months;
                rule.by_date = row == 5;
            }
            7 => rule.unit = Unit::Years,
            _ => {}
        }
        rule
    }

    /// As an event written before had it.
    pub fn of(repeat: Option<&Repeat>, picked: NaiveDate) -> Self {
        let Some(repeat) = repeat else {
            return Self::once(picked);
        };
        let usual = (1..CUSTOM).map(|row| Self::usual(row, picked));
        if let Some(rule) = usual
            .into_iter()
            .find(|rule| rule.repeat().is_some_and(|usual| usual.is_like(repeat)))
        {
            return rule;
        }
        let mut rule = Rule {
            row: CUSTOM,
            every: repeat.every,
            week_start: repeat.week_start,
            ..Self::once(picked)
        };
        match &repeat.on {
            On::Days => rule.unit = Unit::Days,
            On::Weeks(days) => rule.weekdays = days.clone(),
            On::MonthDates(dates) => {
                rule.unit = Unit::Months;
                rule.dates = dates.clone();
            }
            On::MonthDays { weeks, days } => {
                rule.unit = Unit::Months;
                rule.by_date = false;
                rule.weeks = weeks.clone();
                rule.month_weekdays = days.clone();
            }
            On::YearDate => rule.unit = Unit::Years,
            On::YearDay => {
                rule.unit = Unit::Years;
                rule.by_date = false;
            }
        }
        match repeat.ends {
            Ends::Never => {}
            Ends::On(day) => {
                rule.ending = Ending::On;
                rule.until = day;
            }
            Ends::After(times) => {
                rule.ending = Ending::After;
                rule.times = times;
            }
        }
        rule
    }

    /// Row `row` of the list is chosen. The settings open on what was chosen before.
    pub fn choose(&mut self, row: usize) {
        if row == CUSTOM {
            self.row = CUSTOM;
        } else {
            *self = Self::usual(row, self.picked);
        }
    }

    pub fn is_custom(&self) -> bool {
        self.row == CUSTOM
    }

    pub fn repeat(&self) -> Option<Repeat> {
        if matches!(self.row, 0 | KEPT) {
            return None;
        }
        let on = match (self.unit, self.by_date) {
            (Unit::Days, _) => On::Days,
            (Unit::Weeks, _) => On::Weeks(self.weekdays.clone()),
            (Unit::Months, true) => On::MonthDates(self.dates.clone()),
            (Unit::Months, false) => On::MonthDays {
                weeks: self.weeks.clone(),
                days: self.month_weekdays.clone(),
            },
            (Unit::Years, true) => On::YearDate,
            (Unit::Years, false) => On::YearDay,
        };
        Some(Repeat {
            ends: match self.ending {
                Ending::Never => Ends::Never,
                Ending::On => Ends::On(self.until),
                Ending::After => Ends::After(self.times),
            },
            week_start: self.week_start,
            ..Repeat::new(self.every, on)
        })
    }

    /// The day the event is on, with this: the one chosen, or the first after it that fits.
    /// It never ends before that.
    pub fn first(&mut self, service: Service) -> NaiveDate {
        let first = self.repeat().and_then(|repeat| {
            let forever = Repeat {
                ends: Ends::Never,
                ..repeat
            };
            forever.days(self.picked, service).next()
        });
        let first = first.unwrap_or(self.picked);
        self.until = self.until.max(first);
        first
    }

    /// The event, on `from` so far, is put on `day`: what it repeats on follows, unless that
    /// is one of its days already.
    pub fn move_to(&mut self, from: NaiveDate, day: NaiveDate, service: Service) {
        self.picked = day;
        if self.row != CUSTOM {
            *self = Self::usual(self.row, day);
            return;
        }
        let is_one = self
            .repeat()
            .and_then(|repeat| repeat.days(day, service).next())
            == Some(day);
        if is_one {
            return;
        }
        let follow = |set: &mut BTreeSet<u8>, old: &[u8], new: u8| {
            for old in old {
                set.remove(old);
            }
            set.insert(new);
        };
        follow(&mut self.weekdays, &[weekday(from)], weekday(day));
        follow(&mut self.month_weekdays, &[weekday(from)], weekday(day));
        let week = (from.day0() / 7 + 1) as u8;
        follow(&mut self.weeks, &[week, LAST_WEEK], week_of(day));
        let date = from.day() as u8;
        // The 31st of a shorter month at Outlook, or its last day.
        let was: Vec<u8> = match self.dates.contains(&date) {
            true => vec![date],
            false => self.dates.iter().copied().filter(|d| *d > date).collect(),
        };
        follow(&mut self.dates, &was, day.day() as u8);
    }

    fn has(&self, pick: Pick) -> bool {
        match pick {
            Pick::Weekday(day) => self.weekdays.contains(&day),
            Pick::Date(date) => self.dates.contains(&date),
            Pick::Week(week) => self.weeks.contains(&week),
            Pick::MonthWeekday(day) => self.month_weekdays.contains(&day),
        }
    }

    /// Adds it or takes it off, the last one left aside: an event is on some day. Where only
    /// one can be (`is_one`), it takes the place of the others.
    fn toggle(&mut self, pick: Pick, is_one: bool) {
        let (set, value) = match pick {
            Pick::Weekday(day) => (&mut self.weekdays, day),
            Pick::Date(date) => (&mut self.dates, date),
            Pick::Week(week) => (&mut self.weeks, week),
            Pick::MonthWeekday(day) => (&mut self.month_weekdays, day),
        };
        if is_one {
            *set = [value].into();
        } else if !set.insert(value) && set.len() > 1 {
            set.remove(&value);
        }
    }

    /// Only one day a month can be chosen at `service`.
    fn takes_one(&self, service: Service) -> bool {
        self.unit == Unit::Months && matches!(service, Service::Microsoft | Service::Zoho)
    }

    /// "Every month, on the first and third Tuesday, 10 times".
    pub fn said(&self) -> SharedString {
        match self.row {
            0 => return t!("calendar-repeat-never"),
            KEPT => return t!("calendar-repeat-kept"),
            _ => {}
        }
        let every = self.unit.every(self.every);
        let every = every.as_ref();
        let said = match (self.unit, self.by_date) {
            (Unit::Days, _) => every.to_string().into(),
            (Unit::Weeks, _) if self.every == 1 && self.weekdays.iter().copied().eq(0..5) => {
                t!("calendar-repeat-weekdays")
            }
            (Unit::Weeks, _) => {
                let days = self.weekdays.iter();
                let days =
                    listed(days.map(|day| t!("calendar-repeat-weekday", day = u32::from(*day))));
                let on = t!("calendar-repeat-on-weekdays", days = days);
                t!("calendar-repeat-on", every = every, on = on.as_ref())
            }
            (Unit::Months, true) => {
                let dates = self.dates.iter();
                let dates =
                    listed(dates.map(|date| t!("calendar-repeat-date", date = u32::from(*date))));
                let on = t!("calendar-repeat-on-dates", dates = dates);
                t!("calendar-repeat-on", every = every, on = on.as_ref())
            }
            (Unit::Months, false) => {
                let days = self.month_weekdays.iter();
                let on = listed(days.map(|day| nth_weekday(&self.weeks, *day)));
                t!("calendar-repeat-on", every = every, on = on)
            }
            (Unit::Years, by_date) => {
                let on = self.year_said(by_date);
                t!("calendar-repeat-on", every = every, on = on.as_ref())
            }
        };
        match self.ending {
            Ending::Never => said,
            Ending::After => t!(
                "calendar-repeat-times",
                repeat = said.as_ref(),
                n = self.times
            ),
            Ending::On => t!(
                "calendar-repeat-until",
                repeat = said.as_ref(),
                date = when::day(self.until, when::DAY_MONTH_YEAR)
            ),
        }
    }

    /// Its day of the year: "on December 22", or "on the fourth Tuesday of December".
    fn year_said(&self, by_date: bool) -> SharedString {
        if by_date {
            let date = when::day(self.picked, when::FULL_DATE);
            return t!("calendar-repeat-year-date", date = date);
        }
        let weekday = nth_weekday(&[week_of(self.picked)].into(), weekday(self.picked));
        let month = t!("calendar-repeat-of-month", month = self.picked.month());
        t!(
            "calendar-repeat-year-weekday",
            weekday = weekday.as_ref(),
            month = month.as_ref()
        )
    }

    /// Why `service` cannot keep it, and what to do.
    fn refused(&self, service: Service) -> Option<SharedString> {
        let repeat = self.repeat()?;
        if repeat.fits(service) {
            return None;
        }
        let name = service_name(service);
        Some(match &repeat.on {
            On::MonthDates(dates) if dates.len() == 1 => {
                t!("calendar-repeat-no-last-day", service = name)
            }
            _ => t!("calendar-repeat-one-day-choose", service = name),
        })
    }

    pub fn fits(&self, service: Service) -> bool {
        self.repeat().is_none_or(|repeat| repeat.fits(service))
    }

    /// What becomes of the 31st in a month without one.
    fn short_months(&self, service: Service) -> Option<SharedString> {
        let is_monthly = self.unit == Unit::Months && self.by_date;
        let date = self.dates.iter().rfind(|date| **date < LAST_DATE)?;
        (is_monthly && *date > 28).then(|| {
            if repeat::falls_back(service) {
                t!("calendar-repeat-falls-back")
            } else {
                t!("calendar-repeat-skips", n = u32::from(*date))
            }
        })
    }

    /// "Next times: Jan 5, Jan 19, …", of the next `days` and one more.
    fn next_said(mut days: Vec<NaiveDate>) -> Option<SharedString> {
        let is_more = days.len() > NEXT;
        days.truncate(NEXT);
        let is_far = (*days.last()? - *days.first()?).num_days() > 365;
        let pattern = if is_far {
            when::DAY_MONTH_YEAR
        } else {
            when::DAY_MONTH
        };
        let mut said = days.into_iter().map(|day| when::day(day, pattern));
        let first = said.next()?;
        let more = said.chain(is_more.then(|| "…".to_string()));
        let dates = more.fold(first, |all, day| {
            t!("calendar-repeat-more", a = all, b = day).to_string()
        });
        Some(t!("calendar-repeat-next", dates = dates))
    }
}

/// `repeat` of an event not made yet, put from the day `from` on `to`: it follows, as it does
/// in the form.
pub fn moved(repeat: &Repeat, from: NaiveDate, to: NaiveDate) -> Option<Repeat> {
    // Only one day a month stays only one: it is right for every provider.
    let service = Service::Google;
    let mut rule = Rule::of(Some(repeat), from);
    if from != to {
        rule.move_to(from, to, service);
        rule.first(service);
    }
    rule.repeat()
}

/// "the first and third Tuesday".
fn nth_weekday(weeks: &BTreeSet<u8>, day: u8) -> SharedString {
    let weeks = weeks.iter();
    let weeks = listed(weeks.map(|week| {
        t!(
            "calendar-repeat-nth",
            week = u32::from(*week),
            day = u32::from(day)
        )
    }));
    t!(
        "calendar-repeat-nth-weekday",
        weeks = weeks,
        day = u32::from(day)
    )
}

/// "a, b and c".
fn listed(all: impl Iterator<Item = SharedString>) -> String {
    let mut all: Vec<SharedString> = all.collect();
    let last = all.pop().unwrap_or_default();
    let before = all
        .into_iter()
        .reduce(|all, one| t!("calendar-repeat-more", a = all.as_ref(), b = one.as_ref()));
    match before {
        Some(before) => t!(
            "calendar-repeat-two",
            a = before.as_ref(),
            b = last.as_ref()
        )
        .to_string(),
        None => last.to_string(),
    }
}

/// As people call the calendar they connected.
pub(super) fn service_name(service: Service) -> &'static str {
    match service {
        Service::Microsoft => "Outlook",
        service => service.name(),
    }
}

/// The rows of the list, for an event on `day`, and one more for a way that is kept.
pub fn rows(day: NaiveDate, is_kept: bool) -> Vec<SharedString> {
    let usual = (0..CUSTOM).map(|row| Rule::usual(row, day).said());
    let kept = is_kept.then(|| t!("calendar-repeat-kept"));
    let rows = usual.chain([t!("calendar-repeat-custom")]);
    rows.chain(kept).collect()
}

/// The number typed, or `None` for what is none.
fn number(typed: &str, most: u32) -> Option<u32> {
    let n = typed.trim().parse::<u32>().ok()?;
    (n > 0).then(|| n.min(most))
}

/// The two numbers of the settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Number {
    Every,
    Times,
}

impl Nimbra {
    /// A number was typed, or stepped with the arrows.
    pub(super) fn repeat_number(
        &mut self,
        which: Number,
        event: &InputEvent,
        cx: &mut Context<Self>,
    ) {
        let Some(form) = &mut self.calendar.form else {
            return;
        };
        let most = match which {
            Number::Every => MOST_EVERY,
            Number::Times => MOST_TIMES,
        };
        let field = form.number_field(which).clone();
        let now = match which {
            Number::Every => &mut form.repeat.every,
            Number::Times => &mut form.repeat.times,
        };
        let typed = field.read(cx).text();
        match event {
            InputEvent::Changed => *now = number(&typed, most).unwrap_or(1),
            InputEvent::Up => *now = (*now + 1).min(most),
            InputEvent::Down => *now = (*now - 1).max(1),
            InputEvent::Blur | InputEvent::Enter => {}
            _ => return,
        }
        // While it is being typed, the field keeps what is written in it.
        if !matches!(event, InputEvent::Changed) {
            let text = now.to_string();
            field.update(cx, |field, cx| field.set(text, usize::MAX, cx));
        }
        self.repeat_changed(cx);
    }

    /// The event goes to the first day it is on.
    pub(super) fn repeat_changed(&mut self, cx: &mut Context<Self>) {
        let Some(form) = &mut self.calendar.form else {
            return;
        };
        if form.put_on_first() {
            self.follow_form(cx);
        }
        cx.notify();
    }

    /// The settings, on the first and third weekday or on the 1st and the 15th (`screens`).
    pub(super) fn show_sample_repeat(&mut self, by_date: bool, cx: &mut Context<Self>) {
        if let Some(form) = &mut self.calendar.form {
            let rule = &mut form.repeat;
            rule.choose(CUSTOM);
            rule.unit = Unit::Months;
            rule.by_date = by_date;
            rule.weeks = [1, 3].into();
            rule.dates = [1, 15].into();
            if by_date {
                rule.ending = Ending::After;
            }
        }
        self.repeat_changed(cx);
    }

    fn pick_repeat(&mut self, pick: Pick, cx: &mut Context<Self>) {
        if let Some(form) = &mut self.calendar.form {
            let is_one = form.repeat.takes_one(form.service);
            form.repeat.toggle(pick, is_one);
            if let Pick::Date(date) = pick {
                form.date_at = Some(usize::from(date) - 1);
            }
        }
        self.repeat_changed(cx);
    }

    /// The arrows on the dates of the month. Whether one of them had the keyboard.
    pub(super) fn step_date(
        &mut self,
        by: isize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(form) = &mut self.calendar.form else {
            return false;
        };
        let squares = squares(form.service);
        let dates = &form.date_focus[..squares];
        let Some(at) = dates.iter().position(|date| date.is_focused(window)) else {
            return false;
        };
        if let Some(to) = at.checked_add_signed(by).filter(|to| *to < squares) {
            window.focus(&dates[to], cx);
            form.date_at = Some(to);
        }
        cx.notify();
        true
    }

    /// The settings of how it repeats, under it, when it is not one of the usual ways. Those
    /// of an event that exists open once the user picks them.
    pub(super) fn repeat_settings(
        &self,
        t: &Theme,
        form: &Form,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let rule = &form.repeat;
        let is_open = form.event().is_none() || (form.anew && !form.is_elsewhere());
        if !rule.is_custom() || !is_open {
            return None;
        }
        let service = form.service;
        let line = || {
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(dp(4.))
                .min_h(dp(30.))
        };
        let number = |which: Number| {
            div()
                .flex()
                .flex_none()
                .items_center()
                .w(dp(if which == Number::Every { 40. } else { 48. }))
                .h(dp(28.))
                .mx(dp(2.))
                .px(dp(10.))
                .rounded(dp(8.))
                .bg(t.surface)
                .border_1()
                .border_color(t.control_edge)
                .child(form.number_field(which).clone())
        };
        let before = rule.unit.before();
        let every = line()
            .child(before)
            .child(number(Number::Every))
            .child(self.chooser(t, form, Choosing::Unit, rule.unit.said(rule.every), cx));
        let refused = rule.refused(service);
        let note = |words: SharedString, ink: Hsla, id: &'static str| {
            meta(words.clone(), ink)
                .whitespace_normal()
                .id(id)
                .role(gpui::Role::Status)
                .aria_label(words)
        };
        let said = match &refused {
            Some(words) => {
                let ink = crate::theme::readable_text_on(t.amber, t.raised, t.dark);
                Some(note(words.clone(), ink, "calendar-repeat-refused"))
            }
            None if rule.takes_one(service) => {
                let words = t!("calendar-repeat-one-day", service = service_name(service));
                Some(note(words, t.text2, "calendar-repeat-one-day"))
            }
            None => None,
        };
        let short = rule
            .short_months(service)
            .map(|words| note(words, t.text2, "calendar-repeat-short"));
        let next = match refused {
            Some(_) => None,
            None => form.next_days(cx, NEXT + 1).and_then(Rule::next_said),
        };
        let ends = line()
            .child(t!("calendar-repeat-end"))
            .child(self.chooser(t, form, Choosing::Ending, rule.ending.said(), cx))
            .map(|d| match rule.ending {
                Ending::Never => d,
                Ending::On => {
                    let until = when::day(rule.until, when::DAY_MONTH_YEAR).into();
                    d.child(self.chooser(t, form, Choosing::Until, until, cx))
                }
                Ending::After => d
                    .child(number(Number::Times))
                    .child(t!("calendar-repeat-times-after", n = rule.times)),
            });
        Some(
            div()
                .flex()
                .flex_col()
                .gap(dp(8.))
                .pl(dp(33.))
                .pb(dp(6.))
                .child(every)
                .children(self.repeat_days(t, form, cx))
                .children(said)
                .children(short)
                .child(ends)
                .children(next.map(|words| note(words, t.text2, "calendar-repeat-next"))),
        )
    }

    /// The days of the week, of the month or of the year it is on.
    fn repeat_days(&self, t: &Theme, form: &Form, cx: &mut Context<Self>) -> Vec<Div> {
        let rule = &form.repeat;
        match (rule.unit, rule.by_date) {
            (Unit::Days, _) => Vec::new(),
            (Unit::Weeks, _) => vec![self.weekday_picks(t, rule, Pick::Weekday, cx)],
            (Unit::Months, by_date) => {
                let ways = [
                    t!("calendar-repeat-by-date"),
                    t!("calendar-repeat-by-weekday"),
                ];
                let mut rows = vec![self.repeat_ways(t, ways, by_date, cx)];
                if by_date {
                    rows.push(self.date_picks(t, form, cx));
                } else {
                    let weeks = (1..=LAST_WEEK).map(|week| {
                        let label = t!("calendar-repeat-nth-short", week = u32::from(week));
                        self.pick(t, rule, Pick::Week(week), label.clone(), label, cx)
                            .px(dp(10.))
                            .tab_index(0)
                    });
                    rows.push(div().flex().flex_wrap().gap(dp(4.)).children(weeks));
                    rows.push(self.weekday_picks(t, rule, Pick::MonthWeekday, cx));
                }
                rows
            }
            (Unit::Years, by_date) => {
                let ways = [rule.year_said(true), rule.year_said(false)].map(capitalized);
                vec![self.repeat_ways(t, ways, by_date, cx)]
            }
        }
    }

    /// By the date, or by the day of the week: as the calendar's Day, Week and Month.
    fn repeat_ways(
        &self,
        t: &Theme,
        ways: [SharedString; 2],
        by_date: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let (hover, focus) = (t.hover, t.focus);
        div().flex().flex_wrap().gap(dp(2.)).ml(dp(-10.)).children(
            ways.into_iter().enumerate().map(|(i, label)| {
                let on = by_date == (i == 0);
                div()
                    .id(("calendar-repeat-way", i))
                    .role(gpui::Role::RadioButton)
                    .aria_label(label.clone())
                    .aria_toggled(toggled(on))
                    .tab_index(0)
                    .flex()
                    .items_center()
                    .min_h(dp(28.))
                    .px(dp(9.))
                    .rounded(dp(8.))
                    .border_1()
                    .border_color(gpui::transparent_black())
                    .focus_visible(move |s| s.border_color(focus))
                    .cursor_pointer()
                    .own_press()
                    .map(|d| {
                        if on {
                            d.bg(t.selected)
                                .text_color(t.text)
                                .font_weight(FontWeight::SEMIBOLD)
                        } else {
                            d.text_color(t.text2).hover(move |s| s.bg(hover))
                        }
                    })
                    .child(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        if let Some(form) = &mut this.calendar.form {
                            form.repeat.by_date = i == 0;
                        }
                        this.repeat_changed(cx);
                    }))
            }),
        )
    }

    fn weekday_picks(
        &self,
        t: &Theme,
        rule: &Rule,
        pick: fn(u8) -> Pick,
        cx: &mut Context<Self>,
    ) -> Div {
        let week = layout::week_start(rule.picked, when::week_start());
        div().flex().gap(dp(4.)).children((0..7).map(|i| {
            let day = days_away(week, i);
            let short = grid::short_weekday(day);
            let letter: String = short.chars().take(1).collect();
            let name = when::day(day, when::FULL_WEEKDAY).into();
            let letter = letter.to_uppercase().into();
            self.pick(t, rule, pick(weekday(day)), letter, name, cx)
                .w(dp(28.))
                .tab_index(0)
        }))
    }

    /// The dates of a month, and its last day: one stop for Tab, then the arrows.
    fn date_picks(&self, t: &Theme, form: &Form, cx: &mut Context<Self>) -> Div {
        let rule = &form.repeat;
        let squares = squares(form.service);
        let dates = &form.date_focus[..squares];
        let chosen = rule.dates.iter().next().map(|date| usize::from(*date) - 1);
        let stop = form.date_at.or(chosen).unwrap_or(0).min(squares - 1);
        let square = |at: usize, cx: &mut Context<Self>| {
            let date = at as u8 + 1;
            let (label, name) = if date == LAST_DATE {
                (t!("calendar-repeat-last"), t!("calendar-repeat-last-a11y"))
            } else {
                let label = SharedString::from(date.to_string());
                (label.clone(), label)
            };
            let focus = dates[at].clone().tab_index(0).tab_stop(at == stop);
            self.pick(t, rule, Pick::Date(date), label, name, cx)
                .h(dp(26.))
                .track_focus(&focus)
        };
        div()
            .flex()
            .flex_col()
            .gap(dp(1.))
            .max_w(dp(330.))
            .children((0..DATES.div_ceil(DATES_A_ROW)).map(|row| {
                let first = row * DATES_A_ROW;
                div().flex().children((0..DATES_A_ROW).map(|column| {
                    let at = first + column;
                    let cell = div().flex().flex_1().flex_basis(px(0.)).justify_center();
                    match at {
                        // The last day has the room of the two squares left in its row.
                        at if at + 1 == DATES && at < squares => cell
                            .flex_grow(2.)
                            .child(square(at, cx).px(dp(4.)))
                            .into_any_element(),
                        at if at < squares => {
                            cell.child(square(at, cx).w(dp(26.))).into_any_element()
                        }
                        at if at == DATES && squares == DATES => div().into_any_element(),
                        _ => cell.into_any_element(),
                    }
                }))
            }))
    }

    /// A day that can be chosen with others: round, and full once it is.
    fn pick(
        &self,
        t: &Theme,
        rule: &Rule,
        pick: Pick,
        label: SharedString,
        name: SharedString,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let on = rule.has(pick);
        let (kind, value) = match pick {
            Pick::Weekday(day) => ("calendar-repeat-weekday", day),
            Pick::Date(date) => ("calendar-repeat-date", date),
            Pick::Week(week) => ("calendar-repeat-week", week),
            Pick::MonthWeekday(day) => ("calendar-repeat-month-weekday", day),
        };
        let (hover, focus) = (t.hover, t.focus);
        div()
            .id((kind, usize::from(value)))
            .role(gpui::Role::CheckBox)
            .aria_label(name)
            .aria_toggled(toggled(on))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .h(dp(28.))
            .rounded_full()
            .border_1()
            .border_color(gpui::transparent_black())
            .cursor_pointer()
            .own_press()
            .map(|d| {
                if on {
                    d.bg(grid::accent())
                        .text_color(crate::theme::primary_words())
                        .font_weight(FontWeight::SEMIBOLD)
                        .focus_visible(|s| s.border_color(crate::theme::primary_words()))
                } else {
                    d.text_color(t.text2)
                        .hover(move |s| s.bg(hover))
                        .focus_visible(move |s| s.border_color(focus))
                }
            })
            .child(label)
            .on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.pick_repeat(pick, cx)
            }))
    }
}

/// How many dates can be chosen: Zoho has no last day of the month.
fn squares(service: Service) -> usize {
    match service {
        Service::Zoho => DATES - 1,
        _ => DATES,
    }
}

fn toggled(on: bool) -> gpui::Toggled {
    if on {
        gpui::Toggled::True
    } else {
        gpui::Toggled::False
    }
}

/// Words of the middle of a sentence, alone on a button.
fn capitalized(words: SharedString) -> SharedString {
    let mut chars = words.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect::<String>().into(),
        None => words,
    }
}

/// One focus for each date, made with the form.
pub fn date_focus(cx: &mut Context<Nimbra>) -> Vec<FocusHandle> {
    (0..DATES).map(|_| cx.focus_handle()).collect()
}

/// A field for one of the numbers.
pub fn number_field(t: &Theme, which: Number, cx: &mut Context<Nimbra>) -> Entity<TextInput> {
    let (label, value) = match which {
        Number::Every => (t!("calendar-repeat-number-a11y"), 1),
        Number::Times => (t!("calendar-repeat-times-a11y"), 10),
    };
    cx.new(|cx| {
        let mut input = TextInput::new(cx, "", t.text3, t.violet);
        input.tab_moves_focus();
        input.set_label(label);
        input.set(i32::to_string(&value), usize::MAX, cx);
        input
    })
}

#[cfg(test)]
mod tests {
    use super::super::tests::{Cx, on_the_calendar};
    use super::*;
    use crate::i18n::{Language, Os};

    fn day(text: &str) -> NaiveDate {
        text.parse().unwrap()
    }

    fn set(all: &[u8]) -> BTreeSet<u8> {
        all.iter().copied().collect()
    }

    fn custom(picked: &str, change: impl FnOnce(&mut Rule)) -> Rule {
        let mut rule = Rule::once(day(picked));
        rule.row = CUSTOM;
        change(&mut rule);
        rule
    }

    fn first_and_third(rule: &mut Rule) {
        rule.unit = Unit::Months;
        rule.by_date = false;
        rule.weeks = set(&[1, 3]);
    }

    #[test]
    fn the_usual_ways_follow_from_the_day() {
        let picked = day("2026-12-22");
        let said: Vec<_> = rows(picked, false);
        assert_eq!(said.len(), ROWS);
        assert_eq!(said[3].as_ref(), "Every week on Tuesday");
        assert_eq!(said[4].as_ref(), "Every 2 weeks on Tuesday");
        assert_eq!(said[5].as_ref(), "Every month on the 22nd");
        assert_eq!(said[6].as_ref(), "Every month on the fourth Tuesday");
        for row in 1..CUSTOM {
            let rule = Rule::usual(row, picked);
            for service in Service::ALL {
                assert!(rule.fits(service), "{row} at {service:?}");
            }
            // Put away and opened again, it is the same row.
            assert_eq!(Rule::of(rule.repeat().as_ref(), picked), rule);
        }
    }

    #[test]
    fn it_is_said_as_it_is() {
        let mut rule = custom("2026-12-22", first_and_third);
        assert_eq!(
            rule.said().as_ref(),
            "Every month on the first and third Tuesday"
        );
        rule.ending = Ending::After;
        assert!(rule.said().ends_with(", 10 times"));
        assert_eq!(Rule::of(rule.repeat().as_ref(), rule.picked), rule);
        let twice = custom("2026-12-22", |rule| {
            rule.unit = Unit::Months;
            rule.dates = set(&[1, 15, LAST_DATE]);
        });
        assert_eq!(
            twice.said().as_ref(),
            "Every month on the 1st, 15th and last day"
        );
        let yearly = custom("2026-12-22", |rule| {
            rule.unit = Unit::Years;
            rule.by_date = false;
            rule.every = 2;
        });
        assert_eq!(
            yearly.said().as_ref(),
            "Every 2 years on the fourth Tuesday of December"
        );
    }

    #[test]
    fn the_event_goes_to_the_first_day_that_fits() {
        let mut rule = custom("2026-12-22", first_and_third);
        rule.ending = Ending::On;
        rule.until = day("2026-12-25");
        assert_eq!(rule.first(Service::Google), day("2027-01-05"));
        assert_eq!(rule.until, day("2027-01-05"), "it never ends before");
        // Back to a usual way, it is on the day chosen again.
        rule.choose(4);
        assert_eq!(rule.first(Service::Google), day("2026-12-22"));
    }

    #[test]
    fn what_it_repeats_on_follows_the_day_it_is_moved_to() {
        let google = Service::Google;
        let mut rule = custom("2026-12-22", |rule| rule.weekdays = set(&[1, 3]));
        rule.move_to(day("2026-12-22"), day("2026-12-24"), google);
        assert_eq!(rule.weekdays, set(&[1, 3]), "one of its days already");
        rule.move_to(day("2026-12-24"), day("2026-12-25"), google);
        assert_eq!(rule.weekdays, set(&[1, 4]));
        assert_eq!(rule.first(google), day("2026-12-25"));
        let mut rule = custom("2026-12-31", |rule| {
            rule.unit = Unit::Months;
            rule.dates = set(&[31]);
        });
        rule.move_to(day("2027-02-28"), day("2027-03-10"), Service::Microsoft);
        assert_eq!(rule.dates, set(&[10]));
        let mut usual = Rule::usual(5, day("2026-12-22"));
        usual.move_to(day("2026-12-22"), day("2026-12-23"), google);
        assert_eq!(usual.said().as_ref(), "Every month on the 23rd");
    }

    #[test]
    fn an_event_moved_before_it_is_made_repeats_on_its_new_day() {
        let (from, to) = (day("2026-12-22"), day("2026-12-23"));
        let weekly = Repeat::new(1, On::Weeks(set(&[1])));
        let moved = moved(&weekly, from, to).unwrap();
        assert_eq!(moved.on, On::Weeks(set(&[2])));
    }

    #[test]
    fn one_day_a_month_is_one_where_the_provider_has_no_more() {
        let mut rule = custom("2026-12-22", first_and_third);
        assert!(rule.refused(Service::Google).is_none());
        for (service, name) in [(Service::Microsoft, "Outlook"), (Service::Zoho, "Zoho")] {
            let words = rule.refused(service).unwrap();
            assert!(words.contains(name) && !rule.fits(service));
            assert!(rule.takes_one(service));
        }
        rule.toggle(Pick::Week(3), true);
        assert_eq!(rule.weeks, set(&[3]));
        assert!(rule.fits(Service::Microsoft));
        // The last one stays: an event is on some day.
        rule.toggle(Pick::Week(3), false);
        assert_eq!(rule.weeks, set(&[3]));
        let last = custom("2026-12-31", |rule| {
            rule.unit = Unit::Months;
            rule.dates = set(&[LAST_DATE]);
        });
        assert!(last.fits(Service::Microsoft) && !last.fits(Service::Zoho));
        assert!(last.short_months(Service::Google).is_none());
        assert_eq!(squares(Service::Zoho), 31);
    }

    #[test]
    fn a_number_is_one_or_more() {
        assert_eq!(number(" 3 ", 99), Some(3));
        assert_eq!(number("500", 99), Some(99));
        for none in ["", "0", "-2", "two"] {
            assert_eq!(number(none, 99), None, "{none}");
        }
    }

    /// Nothing is left out or said twice in any language, whatever is chosen.
    #[test]
    fn every_language_has_words_for_every_day() {
        for language in Language::ALL {
            let entries = crate::i18n::tests::entries(language, Os::Mac);
            let english = crate::i18n::tests::entries(Language::English, Os::Mac);
            for id in english
                .keys()
                .filter(|id| id.starts_with("calendar-repeat"))
            {
                assert!(entries.contains_key(id), "{} has no {id}", language.id());
            }
        }
    }

    fn form<T>(nimbra: &Entity<Nimbra>, cx: &mut Cx, read: impl FnOnce(&Form) -> T) -> T {
        nimbra.read_with(cx, |n, _| read(n.calendar.form.as_ref().expect("a form")))
    }

    #[test]
    fn a_repeat_no_provider_keeps_is_not_saved_as_another() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = on_the_calendar(&mut app);
        cx.simulate_keystrokes("b");
        cx.run_until_parked();
        nimbra.update(cx, |n, cx| {
            let form = n.calendar.form.as_mut().unwrap();
            form.repeat.choose(CUSTOM);
            first_and_third(&mut form.repeat);
            form.service = Service::Microsoft;
            n.repeat_changed(cx);
        });
        cx.run_until_parked();
        cx.simulate_keystrokes("cmd-enter");
        cx.run_until_parked();
        form(&nimbra, cx, |form| assert!(!form.repeat.fits(form.service)));
        nimbra.update(cx, |n, cx| n.pick_repeat(Pick::Week(1), cx));
        cx.run_until_parked();
        form(&nimbra, cx, |form| {
            let (start, _) = form.times().unwrap();
            assert_eq!(week_of(start.date_naive()), 1);
        });
        cx.simulate_keystrokes("cmd-enter");
        cx.run_until_parked();
        nimbra.read_with(cx, |n, _| assert!(n.calendar.form.is_none()));
    }

    #[test]
    fn the_arrows_go_through_the_dates_and_space_chooses() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = on_the_calendar(&mut app);
        cx.simulate_keystrokes("b");
        cx.run_until_parked();
        nimbra.update_in(cx, |n, window, cx| {
            let form = n.calendar.form.as_mut().unwrap();
            form.repeat.choose(CUSTOM);
            form.repeat.unit = Unit::Months;
            form.repeat.dates = set(&[1]);
            n.repeat_changed(cx);
            let first = n.calendar.form.as_ref().unwrap().date_focus[0].clone();
            window.focus(&first, cx);
        });
        cx.run_until_parked();
        cx.simulate_keystrokes("right down down left");
        cx.run_until_parked();
        // Its last row ends with the last day: 1, 2, 13, 24, 23.
        form(&nimbra, cx, |form| assert_eq!(form.date_at, Some(22)));
        // A button is pressed as the key comes back up.
        cx.simulate_keystrokes("space");
        cx.simulate_event(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse("space").unwrap(),
        });
        cx.run_until_parked();
        form(&nimbra, cx, |form| {
            assert_eq!(form.repeat.dates, set(&[1, 23]))
        });
    }

    #[test]
    fn other_days_take_an_event_that_exists_to_the_first_of_them() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = on_the_calendar(&mut app);
        nimbra.update(cx, |n, cx| {
            let mut events = n.calendar.book.events.iter();
            let event = events.find(|event| event.id == "weekly-1").unwrap();
            let key = EventKey::of(event);
            n.toggle_event_card(key, cx);
            n.edit_open_event(cx);
        });
        cx.run_until_parked();
        nimbra.update(cx, |n, cx| {
            n.choose(Choosing::Repeat, cx);
            n.take_choice(CUSTOM, cx);
            n.pick_repeat(Pick::Weekday(3), cx);
            n.pick_repeat(Pick::Weekday(2), cx);
        });
        cx.run_until_parked();
        form(&nimbra, cx, |form| {
            assert_eq!(form.starts().date_naive(), day("2026-12-24"));
        });
        // And back on its own day, once that is one of them again.
        nimbra.update(cx, |n, cx| n.pick_repeat(Pick::Weekday(2), cx));
        form(&nimbra, cx, |form| {
            assert_eq!(form.starts().date_naive(), day("2026-12-23"));
        });
    }

    #[test]
    fn a_number_typed_is_how_often_it_repeats() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = on_the_calendar(&mut app);
        cx.simulate_keystrokes("b");
        cx.run_until_parked();
        nimbra.update_in(cx, |n, window, cx| {
            use gpui::Focusable as _;
            let form = n.calendar.form.as_mut().unwrap();
            form.repeat.choose(CUSTOM);
            let field = form.number_field(Number::Every).clone();
            field.update(cx, |field, cx| field.select_all_text(cx));
            let focus = field.read(cx).focus_handle(cx);
            window.focus(&focus, cx);
            cx.notify();
        });
        cx.run_until_parked();
        cx.simulate_input("3");
        cx.run_until_parked();
        form(&nimbra, cx, |form| assert_eq!(form.repeat.every, 3));
        cx.simulate_keystrokes("up");
        cx.run_until_parked();
        form(&nimbra, cx, |form| assert_eq!(form.repeat.every, 4));
    }
}
