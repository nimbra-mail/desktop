//! What the user does to their calendar, shown at once and told to the provider once it can
//! no longer be undone: until then nobody has heard of it.

use std::collections::BTreeMap;

use anyhow::Result;
use chrono::{Local, TimeZone as _};
use nimbra_core::calendar::{
    Answer, Calendar, Draft, Event, Gone, Guest, Provider, Service, Times, When,
    kept::{Agenda, Month},
    moving::{self, Way},
};

use super::{anew, book::one_time, series};

#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    Create {
        account: String,
        calendar: String,
        draft: Draft,
    },
    Update {
        event: Box<Event>,
        draft: Draft,
        times: Times,
    },
    Delete {
        event: Box<Event>,
        times: Times,
    },
    Answer {
        event: Box<Event>,
        answer: Answer,
        times: Times,
    },
    /// Every time of the event goes to another account's or calendar's, this one as written.
    Move {
        event: Box<Event>,
        to: (String, String),
        way: Way,
        draft: Draft,
    },
    /// A whole calendar, as it shows until its provider has made it (`manage`).
    NewCalendar {
        calendar: Box<Calendar>,
    },
    /// A whole calendar and every event in it.
    DeleteCalendar {
        calendar: Box<Calendar>,
    },
}

pub const NOT_YET: &str = "nimbra-not-yet-";

/// The id a new event has here until its provider gives it one.
pub fn id_until_made(draft: &Draft) -> String {
    format!("{NOT_YET}{}", draft.key)
}

impl Change {
    pub fn account(&self) -> &str {
        match self {
            Change::Create { account, .. } => account,
            Change::Update { event, .. }
            | Change::Delete { event, .. }
            | Change::Answer { event, .. }
            | Change::Move { event, .. } => &event.account,
            Change::NewCalendar { calendar } | Change::DeleteCalendar { calendar } => {
                &calendar.account
            }
        }
    }

    /// The accounts it is told to: two for an event that goes from one to the other.
    pub fn accounts(&self) -> impl Iterator<Item = &str> {
        let other = match self {
            Change::Move { to, .. } => Some(to.0.as_str()),
            _ => None,
        };
        let own = self.account();
        [own].into_iter().chain(other.filter(move |to| *to != own))
    }

    pub fn title(&self) -> &str {
        match self {
            Change::Create { draft, .. } => &draft.title,
            Change::Update { event, .. }
            | Change::Delete { event, .. }
            | Change::Answer { event, .. }
            | Change::Move { event, .. } => &event.title,
            Change::NewCalendar { calendar } | Change::DeleteCalendar { calendar } => {
                &calendar.name
            }
        }
    }

    pub fn is_yes(&self) -> bool {
        matches!(
            self,
            Change::Answer {
                answer: Answer::Yes,
                ..
            }
        )
    }

    /// The event it is about, and which of its times. `None` for a new one.
    pub fn about(&self) -> Option<(&Event, Times)> {
        match self {
            Change::Create { .. } | Change::NewCalendar { .. } | Change::DeleteCalendar { .. } => {
                None
            }
            Change::Update { event, times, .. }
            | Change::Delete { event, times }
            | Change::Answer { event, times, .. } => Some((event, *times)),
            Change::Move { event, .. } => Some((event, Times::All)),
        }
    }

    fn is_about(&self, other: &Event) -> bool {
        self.about()
            .is_some_and(|(event, times)| is_one_of(other, event, times))
    }

    /// Whether it changes the series `event` is one of, and that time with it.
    pub fn changes_series_of(&self, event: &Event) -> bool {
        matches!(self, Change::Update { times, draft, .. }
            if *times != Times::This || draft.was.is_some())
            && self.is_about(event)
    }

    /// The event it makes, by the id that has here until its provider gives it one. One that
    /// goes to another calendar is made there. When it repeats, nothing can be done to it
    /// until it is.
    pub fn makes(&self, id: &str) -> bool {
        let is_whole = matches!(self, Change::Move { event, .. } if event.series.is_some());
        !is_whole && self.shows_as(id)
    }

    /// The event it is written for has this id until its provider has it.
    pub fn shows_as(&self, id: &str) -> bool {
        match self {
            Change::Create { draft, .. } | Change::Move { draft, .. } => id == id_until_made(draft),
            _ => false,
        }
    }

    /// Done to an event that `maker` was making and that its provider has now, as `now`: it
    /// is done to that one, every time of it when it repeats, as it was new as a whole.
    /// Whether it was.
    pub fn follow(&mut self, maker: &Change, now: &Event) -> bool {
        let is_its = self
            .about()
            .is_some_and(|(event, _)| maker.makes(&event.id));
        if !is_its {
            return false;
        }
        let all = |times: &mut Times| {
            if now.series.is_some() {
                *times = Times::All;
            }
        };
        match self {
            Change::Update {
                event,
                draft,
                times,
            } => {
                *draft = Draft {
                    agreed: usize::MAX,
                    ..written_over(draft, event, now)
                };
                **event = now.clone();
                all(times);
            }
            Change::Delete { event, times } => {
                **event = now.clone();
                all(times);
            }
            Change::Answer { event, .. } | Change::Move { event, .. } => **event = now.clone(),
            _ => {}
        }
        true
    }

    /// Takes the event shown with this id to another calendar.
    pub fn moves(&self, id: &str) -> bool {
        let Change::Move { event, draft, .. } = self else {
            return false;
        };
        let new = id_until_made(draft);
        id == new || (event.series.is_some() && id.starts_with(NOT_YET) && id.ends_with(&event.id))
    }

    /// Whether someone else hears of it.
    pub fn is_heard(&self) -> bool {
        match self {
            Change::Create { draft, .. } => !draft.guests.is_empty(),
            Change::Update { event, draft, .. } | Change::Move { event, draft, .. } => {
                !event.guests.is_empty() || !draft.guests.is_empty()
            }
            Change::Delete { event, .. } => !event.guests.is_empty(),
            Change::Answer { .. } => true,
            Change::NewCalendar { .. } | Change::DeleteCalendar { .. } => true,
        }
    }

    /// The addresses it invites that are not in the event as its provider `made` it: it left
    /// them out, and they get nothing.
    pub fn left_out(&self, made: &Event) -> Vec<String> {
        let (before, draft) = match self {
            Change::Create { draft, .. } => (&[][..], draft),
            Change::Update { event, draft, .. } | Change::Move { event, draft, .. } => {
                (&event.guests[..], draft)
            }
            _ => return Vec::new(),
        };
        let has = |guests: &[Guest], email: &str| {
            let mut guests = guests.iter();
            guests.any(|guest| guest.email.trim().eq_ignore_ascii_case(email.trim()))
        };
        let invited = draft.guests.iter().map(|guest| guest.email.as_str());
        invited
            .filter(|email| !has(before, email) && !has(&made.guests, email))
            .map(String::from)
            .collect()
    }

    /// The addresses its provider could not write to about it, in the event as it `made` it.
    pub fn not_reached(&self, made: &Event) -> Vec<String> {
        let is_heard = match self {
            Change::Create { .. } | Change::Move { .. } => true,
            Change::Update { event, draft, .. } => {
                !nimbra_core::calendar::series::is_own(event, draft)
            }
            _ => false,
        };
        let guests = made
            .guests
            .iter()
            .filter(|guest| guest.unreached && is_heard);
        guests.map(|guest| guest.email.clone()).collect()
    }

    /// Nobody but the user hears of it, and it makes a new event: it can go at once, as
    /// deleting that event undoes it.
    pub fn is_new_and_unheard(&self) -> bool {
        matches!(self, Change::Create { draft, .. } if draft.guests.is_empty())
    }

    /// Whether it is done to this event, or makes it.
    pub fn is_of(&self, key: &super::EventKey) -> bool {
        self.about().is_some_and(|(event, _)| key.is(event))
            || self.makes(&key.id)
            || self.deletes_calendar(&key.account, &key.calendar)
    }

    /// The calendar it is done in, or to: its account and its id. An event that goes to
    /// another is done with in the one it leaves.
    fn calendar(&self) -> (&str, &str) {
        match self {
            Change::Create {
                account, calendar, ..
            } => (account, calendar),
            Change::Update { event, .. }
            | Change::Delete { event, .. }
            | Change::Answer { event, .. }
            | Change::Move { event, .. } => (&event.account, &event.calendar),
            Change::NewCalendar { calendar } | Change::DeleteCalendar { calendar } => {
                (&calendar.account, &calendar.id)
            }
        }
    }

    fn deletes_calendar(&self, account: &str, id: &str) -> bool {
        matches!(self, Change::DeleteCalendar { .. }) && self.calendar() == (account, id)
    }

    /// Whether the two are about one event: they get to the provider together.
    pub fn concerns(&self, other: &Change) -> bool {
        // A calendar goes after all that was done in it.
        let takes_in = |change: &Change, other: &Change| {
            let (account, id) = other.calendar();
            let goes_there = matches!(other, Change::Move { to, .. }
                if change.deletes_calendar(&to.0, &to.1));
            goes_there || change.deletes_calendar(account, id)
        };
        if takes_in(self, other) || takes_in(other, self) {
            return true;
        }
        let is_made_by = |change: &Change, maker: &Change| {
            change
                .about()
                .is_some_and(|(event, _)| maker.makes(&event.id))
        };
        if is_made_by(self, other) || is_made_by(other, self) {
            return true;
        }
        let of = |change: &Change, other: &Change| {
            other
                .about()
                .is_some_and(|(event, _)| change.is_about(event))
        };
        of(self, other) || of(other, self)
    }

    /// Shows the change in what is on screen, before the provider has it.
    pub fn show(&self, agendas: &mut BTreeMap<String, Agenda>) {
        let made = match self {
            Change::Create {
                account,
                calendar,
                draft,
            } => Some(made(account, calendar, draft)),
            Change::Update {
                event,
                draft,
                times,
            } => Some(series::given(event, draft, *times)),
            Change::Move { event, draft, .. } => {
                let id = id_until_made(draft);
                let one = rewritten(event, draft);
                return self.put_elsewhere(Some(Event { id, ..one }), agendas);
            }
            Change::NewCalendar { calendar } => {
                if let Some(agenda) = agendas.get_mut(&calendar.account) {
                    agenda.calendars.push((**calendar).clone());
                }
                None
            }
            Change::Delete { .. } | Change::Answer { .. } | Change::DeleteCalendar { .. } => None,
        };
        self.settle(made, agendas);
    }

    /// Puts what came of it in `agendas`: `made`, the event as its provider has it now.
    pub fn settle(&self, made: Option<Event>, agendas: &mut BTreeMap<String, Agenda>) {
        if matches!(self, Change::Move { .. }) {
            return self.put_elsewhere(made, agendas);
        }
        self.withdraw(agendas);
        let Some(agenda) = agendas.get_mut(self.account()) else {
            return;
        };
        let mut made = made;
        let mut others = match self {
            Change::Update {
                event,
                draft,
                times,
            } if draft.was.is_some() => {
                let (others, is_there) = anew_times(event, draft, *times, made.as_ref(), agenda);
                made = made.filter(|_| is_there);
                others
            }
            _ => series::others(self, agenda),
        };
        match self {
            Change::Create { draft, .. } => {
                others.extend(made.iter().flat_map(|one| repeated(one, draft, agenda)));
            }
            Change::Move { .. } | Change::NewCalendar { .. } => {}
            Change::DeleteCalendar { calendar } => {
                agenda.calendars.retain(|known| known.id != calendar.id);
                agenda.read.retain(|(_, id)| *id != calendar.id);
                for events in agenda.months.values_mut() {
                    events.retain(|event| event.calendar != calendar.id);
                }
            }
            Change::Update { .. } | Change::Delete { .. } => {
                let new = self.about().map(|(event, _)| event);
                let new = new.filter(|event| is_not_made_yet(event));
                let its_others = new.map(|event| format!("{}{OTHER}", event.id));
                for events in agenda.months.values_mut() {
                    events.retain(|event| {
                        let mut others = its_others.iter();
                        !self.is_about(event) && !others.any(|its| event.id.starts_with(its))
                    });
                }
            }
            Change::Answer { answer, .. } => {
                for event in agenda.months.values_mut().flatten() {
                    if self.is_about(event) {
                        event.answer = Some(*answer);
                    }
                }
            }
        }
        for event in others.into_iter().chain(made) {
            let start = event.start.moment().to_utc().date_naive();
            let month = agenda.months.entry(Month::of(start)).or_default();
            month.push(event);
        }
    }

    /// A meeting the user organises and deletes goes from their other accounts that were
    /// invited to it too, before those hear of it.
    fn withdraw(&self, agendas: &mut BTreeMap<String, Agenda>) {
        let Change::Delete { event, times } = self else {
            return;
        };
        if !event.mine || event.guests.is_empty() || event.uid.is_empty() {
            return;
        }
        let at = |event: &Event| event.original.unwrap_or(event.start).moment();
        let is_meant = |other: &Event| match times {
            Times::This => one_time(other) == one_time(event),
            Times::Following => at(other) >= at(event),
            Times::All => true,
        };
        let months = agendas.values_mut().flat_map(|a| a.months.values_mut());
        for events in months {
            events.retain(|other| {
                other.answer.is_none() || other.uid != event.uid || !is_meant(other)
            });
        }
    }

    /// Takes a `Move`'s event out of its calendar, every time of it, and puts `one` and its
    /// other times in the calendar they go to.
    fn put_elsewhere(&self, one: Option<Event>, agendas: &mut BTreeMap<String, Agenda>) {
        let (Change::Move { event, to, .. }, Some(one)) = (self, one) else {
            return;
        };
        let mut gone: Vec<Event> = Vec::new();
        for events in agendas
            .get_mut(&event.account)
            .into_iter()
            .flat_map(|agenda| agenda.months.values_mut())
        {
            gone.extend(events.extract_if(.., |event| self.is_about(event)));
        }
        let Some(agenda) = agendas.get_mut(&to.0) else {
            return;
        };
        gone.retain(|other| other.id != event.id);
        let is_until_made = is_not_made_yet(&one);
        // Some providers call a series by where it is: its times have another name there.
        let series = event.series.as_ref().zip(one.series.clone());
        let series = series.filter(|(old, new)| *old != new);
        let others = gone.into_iter().map(|other| {
            let named_anew = series.as_ref().map(|(old, new)| {
                let rest = other.id.strip_prefix(old.as_str());
                rest.map(|rest| format!("{new}{rest}"))
            });
            Event {
                // Its provider has not moved it, or its name there is not known: nothing can
                // be done to it until it is read.
                id: match named_anew {
                    _ if is_until_made => format!("{NOT_YET}{}", other.id),
                    Some(None) => format!("{NOT_YET}{}", other.id),
                    Some(Some(id)) => id,
                    None => other.id.clone(),
                },
                series: match &series {
                    Some((_, new)) => Some(new.clone()),
                    None => other.series.clone(),
                },
                ..other
            }
        });
        for event in others.chain([one]) {
            let start = event.start.moment().to_utc().date_naive();
            let month = agenda.months.entry(Month::of(start)).or_default();
            if !month.iter().any(|known| known.id == event.id) {
                month.push(Event {
                    account: to.0.clone(),
                    calendar: to.1.clone(),
                    ..event
                });
            }
        }
    }

    /// Tells the provider, and gives the event as it has it now. `to` is the provider of the
    /// account an event goes to, the same one for any other change. A calendar it made goes in
    /// `calendars`. Blocking (network).
    pub fn tell(
        &self,
        provider: &dyn Provider,
        to: &dyn Provider,
        calendars: &mut Vec<(Calendar, Calendar)>,
    ) -> Result<Option<Event>> {
        match self {
            Change::Move {
                event,
                to: (_, calendar),
                way,
                draft,
            } => moving::relocate(provider, to, *way, event, calendar, draft).map(Some),
            Change::Create {
                calendar, draft, ..
            } => provider.create(calendar, draft).map(Some),
            Change::Update {
                event,
                draft,
                times,
            } => provider.update(event, draft, *times).map(Some),
            Change::Delete { event, times } => provider.delete(event, *times).map(|_| None),
            Change::Answer {
                event,
                answer,
                times,
            } => provider.answer(event, *answer, *times).map(|_| None),
            Change::NewCalendar { calendar } => {
                let made = provider.create_calendar(&calendar.name)?;
                calendars.push(((**calendar).clone(), made));
                Ok(None)
            }
            Change::DeleteCalendar { calendar } => match provider.delete_calendar(&calendar.id) {
                // Deleted elsewhere meanwhile: it is as the user wants it.
                Err(error) if !error.is::<Gone>() => Err(error),
                _ => Ok(None),
            },
        }
    }
}

/// What was written over `before`, for the event as it is `now`: what the user left alone is
/// as it is by then.
pub fn written_over(draft: &Draft, before: &Event, now: &Event) -> Draft {
    let (was, is) = (Draft::of(before), Draft::of(now));
    fn pick<T: Clone + PartialEq>(written: &T, was: &T, is: &T) -> T {
        if written == was { is } else { written }.clone()
    }
    let (start, end) = pick(
        &(draft.start, draft.end),
        &(was.start, was.end),
        &(is.start, is.end),
    );
    Draft {
        title: pick(&draft.title, &was.title, &is.title),
        start,
        end,
        place: pick(&draft.place, &was.place, &is.place),
        notes: pick(&draft.notes, &was.notes, &is.notes),
        guests: pick(&draft.guests, &was.guests, &is.guests),
        reminder: pick(&draft.reminder, &was.reminder, &is.reminder),
        color: pick(&draft.color, &was.color, &is.color),
        repeat: draft.repeat.clone(),
        was: draft.was.clone(),
        free: pick(&draft.free, &was.free, &is.free),
        marked_private: pick(
            &draft.marked_private,
            &was.marked_private,
            &is.marked_private,
        ),
        ..is
    }
}

/// `other` is `event`, or another time of it that is meant with it.
pub fn is_one_of(other: &Event, event: &Event, times: Times) -> bool {
    let is_meant = match times {
        Times::This => false,
        Times::Following => {
            let at = |event: &Event| event.original.unwrap_or(event.start).moment();
            at(other) >= at(event)
        }
        Times::All => true,
    };
    other.calendar == event.calendar
        && other.account == event.account
        && (other.id == event.id
            || (is_meant && event.series.is_some() && other.series == event.series))
}

/// What is left to tell of `changes`, made one after the other: of several to one event, only
/// what it comes to. Its guests hear once of an event moved twice, and never of an answer
/// taken back. The answers go last: nobody gets a yes to a meeting that another still stands
/// in the way of.
pub fn merged(changes: impl IntoIterator<Item = Change>) -> Vec<Change> {
    let mut left: Vec<Change> = Vec::new();
    for mut change in changes {
        // An event not made yet is made as it is now, or not at all.
        let maker = change.about().and_then(|(event, _)| {
            let maker = |before: &Change| before.makes(&event.id);
            left.iter().position(maker)
        });
        if let Some(at) = maker {
            match (&mut left[at], change) {
                (
                    Change::Create { draft: made, .. } | Change::Move { draft: made, .. },
                    Change::Update { draft, .. },
                ) => {
                    let days = [made.start, draft.start].map(|at| at.moment().date_naive());
                    let repeat = made.repeat.as_ref();
                    *made = Draft {
                        repeat: repeat.and_then(|r| super::repeat::moved(r, days[0], days[1])),
                        key: std::mem::take(&mut made.key),
                        video: made.video,
                        ..draft
                    };
                }
                // It was to go elsewhere: it is deleted where it is.
                (Change::Move { event, .. }, Change::Delete { times, .. }) => {
                    let event = event.clone();
                    left[at] = Change::Delete { event, times };
                }
                (_, Change::Delete { .. }) => {
                    left.remove(at);
                }
                _ => {}
            }
            continue;
        }
        let same_kind = |before: &Change| match (&change, before) {
            (
                Change::Update { event, times, .. },
                Change::Update {
                    event: first,
                    times: of_first,
                    ..
                },
            ) => times == of_first && is_one_of(first, event, Times::This),
            (
                Change::Move { event, .. },
                Change::Update {
                    event: first,
                    times: Times::This,
                    ..
                },
            ) => is_one_of(first, event, Times::This),
            (
                Change::Answer { event, times, .. },
                Change::Answer {
                    event: first,
                    times: of_first,
                    ..
                },
            ) => times == of_first && is_one_of(first, event, *times),
            _ => false,
        };
        // From the event as it was before the first of them.
        if let Some(at) = left.iter().position(same_kind) {
            let first = left.remove(at);
            match (&mut change, first) {
                (
                    Change::Update { event, .. } | Change::Move { event, .. },
                    Change::Update { event: was, .. },
                )
                | (Change::Answer { event, .. }, Change::Answer { event: was, .. }) => *event = was,
                _ => {}
            }
        }
        left.retain(|before| !change.leaves_nothing_of(before));
        if !change.is_nothing() {
            left.push(change);
        }
    }
    left.sort_by_key(|change| match change {
        Change::Answer { .. } => 1,
        // Its events' guests and organizers hear first of what was done to them.
        Change::DeleteCalendar { .. } => 2,
        _ => 0,
    });
    left
}

impl Change {
    /// Whether nothing of `before` is seen after it: an event deleted has no title to change,
    /// and an answer to every time is one to each.
    fn leaves_nothing_of(&self, before: &Change) -> bool {
        let (account, id) = before.calendar();
        if self.deletes_calendar(account, id) {
            // Guests are still told of an event deleted before, and organizers answered.
            return matches!(before, Change::Create { .. } | Change::Update { .. });
        }
        let (Some((event, times)), Some((other, of_other))) = (self.about(), before.about()) else {
            return false;
        };
        let covers = is_one_of(other, event, times)
            && match times {
                Times::All => true,
                Times::Following => of_other != Times::All,
                Times::This => of_other == Times::This,
            };
        match self {
            Change::Delete { .. } => covers,
            Change::Answer { .. } => covers && matches!(before, Change::Answer { .. }),
            _ => false,
        }
    }

    /// The event is as it was before.
    fn is_nothing(&self) -> bool {
        match self {
            Change::Update { event, draft, .. } => *draft == Draft::of(event),
            Change::Answer { event, answer, .. } => event.answer == Some(*answer),
            _ => false,
        }
    }
}

pub fn made(account: &str, calendar: &str, draft: &Draft) -> Event {
    let blank = Event {
        id: id_until_made(draft),
        account: account.to_string(),
        calendar: calendar.to_string(),
        uid: String::new(),
        series: None,
        original: None,
        changed_alone: false,
        title: String::new(),
        start: draft.start,
        end: draft.end,
        place: String::new(),
        notes: String::new(),
        join: None,
        page: None,
        organizer: None,
        made_by: None,
        guests: Vec::new(),
        mine: true,
        can_change: true,
        answer: None,
        free: false,
        private: false,
        marked_private: false,
        can_set_free: true,
        can_set_private: true,
        reminder: None,
        color: None,
    };
    rewritten(&blank, draft)
}

/// Between the id of a new event and the number of another time of it.
const OTHER: char = '#';
/// The most times of a new event shown before its provider gives them.
const MOST_OTHERS: usize = 400;

/// The other times of `one`, just made as `draft`, in the months known: they show at once,
/// until its provider gives them. Nothing can be done to them before.
fn repeated(one: &Event, draft: &Draft, agenda: &Agenda) -> Vec<Event> {
    let Some((repeat, last)) = draft.repeat.as_ref().zip(agenda.months.keys().next_back()) else {
        return Vec::new();
    };
    let first = draft.start.moment().date_naive();
    let until = last.next().first_day();
    let id = id_until_made(draft);
    let on_day = |when: When, days: i64| match when {
        When::Day(day) => Some(When::Day(day + chrono::Duration::days(days))),
        When::At(at) => {
            let there = at.with_timezone(&Local).naive_local() + chrono::Duration::days(days);
            let there = Local.from_local_datetime(&there).earliest()?;
            Some(When::At(there.to_utc()))
        }
    };
    // Which day weeks start on, or what a short month does, can differ at its provider: it
    // says so in a moment.
    repeat
        .days(first, Service::Google)
        .take_while(|day| *day < until)
        .take(MOST_OTHERS)
        .filter(|day| *day != one.start.moment().date_naive())
        .enumerate()
        .filter_map(|(n, day)| {
            let days = (day - first).num_days();
            Some(Event {
                id: format!("{id}{OTHER}{n}"),
                series: None,
                original: None,
                start: on_day(draft.start, days)?,
                end: on_day(draft.end, days)?,
                ..one.clone()
            })
        })
        .collect()
}

/// The other times of `event` once it repeats in another way, in the months known, and whether
/// `one`, the event itself, is still one of them. Nothing can be done to the others before
/// their provider gives them.
fn anew_times(
    event: &Event,
    draft: &Draft,
    times: Times,
    one: Option<&Event>,
    agenda: &Agenda,
) -> (Vec<Event>, bool) {
    let months = agenda.months.keys();
    let around = months.clone().next().zip(months.last());
    let Some((one, (first, last))) = one.zip(around) else {
        return (Vec::new(), true);
    };
    let within = (first.first_day(), last.next().first_day());
    // What differs from one provider to the other shows as soon as this one gives it.
    let Some(all) = anew::times(event, draft, times, Service::Google, within) else {
        // It repeats no more: this time is the last.
        return (Vec::new(), true);
    };
    let day = |when: When| when.moment().date_naive();
    let is_there = all.iter().any(|(start, _)| day(*start) == day(one.start));
    let others = all
        .into_iter()
        .filter(|(start, _)| day(*start) != day(one.start))
        .take(MOST_OTHERS)
        .enumerate()
        .map(|(n, (start, end))| Event {
            id: format!("{NOT_YET}{}{OTHER}{n}", event.id),
            series: None,
            original: None,
            start,
            end,
            ..one.clone()
        });
    (others.collect(), is_there)
}

pub fn rewritten(event: &Event, draft: &Draft) -> Event {
    Event {
        title: draft.title.clone(),
        start: draft.start,
        end: draft.end,
        place: draft.place.clone(),
        notes: draft.notes.clone(),
        guests: draft.guests.clone(),
        reminder: draft.reminder,
        color: draft.color,
        free: draft.free,
        marked_private: draft.marked_private,
        ..event.clone()
    }
}

/// Whether an event is still only here: its provider has not given it an id.
pub fn is_not_made_yet(event: &Event) -> bool {
    event.id.starts_with(NOT_YET)
}

#[cfg(test)]
mod tests {
    use super::super::book::Book;
    use super::super::book::tests::{at, calendar, event};
    use super::*;
    use nimbra_core::calendar::When;

    fn agendas() -> BTreeMap<String, Agenda> {
        let mut agenda = Agenda {
            calendars: vec![calendar("work", "team")],
            ..Agenda::default()
        };
        let days = [("one", 22), ("two", 23)].map(|(id, day)| {
            let mut standup = event(("work", "team"), id, at(day, 9, 30), at(day, 10, 0));
            standup.series = Some("standup".into());
            standup
        });
        let month = Month::of(at(22, 9, 0).date_naive());
        agenda.months.insert(month, days.to_vec());
        [("work".to_string(), agenda)].into()
    }

    #[test]
    fn a_yes_goes_after_the_move_that_makes_room_for_it() {
        let events = Book::of(agendas().values()).events;
        let yes = Change::Answer {
            event: Box::new(events[0].clone()),
            answer: Answer::Yes,
            times: Times::This,
        };
        let moved = |hour| Change::Update {
            draft: Draft {
                start: When::At(at(23, hour, 0).to_utc()),
                ..Draft::of(&events[1])
            },
            event: Box::new(events[1].clone()),
            times: Times::This,
        };
        let told = merged([moved(11), yes.clone(), moved(12)]);
        assert_eq!(told, [moved(12), yes]);
    }

    fn first(agendas: &BTreeMap<String, Agenda>) -> Event {
        Book::of(agendas.values()).events[0].clone()
    }

    fn titles(agendas: &BTreeMap<String, Agenda>) -> Vec<String> {
        let mut events = Book::of(agendas.values()).events;
        events.sort_by_key(|event| event.start.moment());
        events.into_iter().map(|event| event.title).collect()
    }

    fn update(event: &Event, change: impl FnOnce(&mut Draft)) -> Change {
        let mut draft = Draft::of(event);
        change(&mut draft);
        Change::Update {
            event: Box::new(event.clone()),
            draft,
            times: Times::This,
        }
    }

    fn answer(event: &Event, answer: Answer, times: Times) -> Change {
        Change::Answer {
            event: Box::new(event.clone()),
            answer,
            times,
        }
    }

    fn delete(event: &Event, times: Times) -> Change {
        Change::Delete {
            event: Box::new(event.clone()),
            times,
        }
    }

    #[test]
    fn what_was_left_alone_is_as_the_calendar_has_it_by_then() {
        let before = first(&agendas());
        let written = Draft {
            title: "Standup, shorter".into(),
            ..Draft::of(&before)
        };
        let mut now = before.clone();
        now.title = "Daily".into();
        now.place = "Room 2".into();
        (now.start, now.end) = (
            When::At(at(22, 11, 0).to_utc()),
            When::At(at(22, 11, 30).to_utc()),
        );
        let draft = written_over(&written, &before, &now);
        assert_eq!(draft.title, "Standup, shorter");
        assert_eq!(draft.place, "Room 2");
        assert_eq!((draft.start, draft.end), (now.start, now.end));
        // Moved in the form, its hours are the form's: both of them, never one of each.
        let moved = Draft {
            end: When::At(at(22, 12, 0).to_utc()),
            ..Draft::of(&before)
        };
        let draft = written_over(&moved, &before, &now);
        assert_eq!((draft.start, draft.end), (before.start, moved.end));
        assert_eq!(draft.title, "Daily");
    }

    #[test]
    fn a_change_shows_before_the_provider_has_it() {
        let mut agendas = agendas();
        let later = update(&first(&agendas), |draft| {
            draft.title = "Later".into();
            draft.start = When::At(at(28, 9, 30).to_utc());
            draft.end = When::At(at(28, 10, 0).to_utc());
        });
        later.show(&mut agendas);
        assert_eq!(titles(&agendas), ["two", "Later"]);
        let new = Change::Create {
            account: "work".into(),
            calendar: "team".into(),
            draft: Draft::of(&event(("work", "team"), "New", at(29, 9, 0), at(29, 9, 30))),
        };
        new.show(&mut agendas);
        assert_eq!(titles(&agendas), ["two", "Later", "New"]);
        let shown = Book::of(agendas.values()).events;
        assert_eq!(shown.iter().filter(|e| is_not_made_yet(e)).count(), 1);
    }

    #[test]
    fn an_event_changed_before_it_is_made_is_made_once_as_it_is_by_then() {
        let mut agendas = agendas();
        let written = Draft {
            key: "abc".into(),
            video: true,
            ..Draft::of(&event(("work", "team"), "New", at(29, 9, 0), at(29, 9, 30)))
        };
        let new = Change::Create {
            account: "work".into(),
            calendar: "team".into(),
            draft: written.clone(),
        };
        new.show(&mut agendas);
        let shown = |agendas: &BTreeMap<String, Agenda>| {
            let events = Book::of(agendas.values()).events;
            let mut new = events.into_iter().filter(is_not_made_yet);
            (new.next().unwrap(), new.count())
        };
        let (start, end) = (
            When::At(at(30, 14, 0).to_utc()),
            When::At(at(30, 14, 30).to_utc()),
        );
        let moved = update(&shown(&agendas).0, |draft| {
            (draft.start, draft.end) = (start, end);
        });
        assert!(new.concerns(&moved) && moved.concerns(&new));
        assert!(!moved.concerns(&update(&first(&agendas), |_| {})));
        moved.show(&mut agendas);
        let (event, others) = shown(&agendas);
        assert_eq!((event.start, others), (start, 0));
        let told = merged([new.clone(), moved]);
        let made = Change::Create {
            account: "work".into(),
            calendar: "team".into(),
            draft: Draft {
                start,
                end,
                ..written
            },
        };
        assert_eq!(told, [made]);
        // Deleted before anyone heard of it, there is nothing to tell.
        assert_eq!(merged([new, delete(&event, Times::This)]), []);
    }

    #[test]
    fn deleting_every_time_leaves_none_and_one_time_leaves_the_others() {
        let left = |times| {
            let mut agendas = agendas();
            delete(&first(&agendas), times).show(&mut agendas);
            titles(&agendas)
        };
        assert_eq!(left(Times::This), ["two"]);
        assert!(left(Times::All).is_empty());
    }

    #[test]
    fn an_answer_is_to_one_time_or_to_every_one() {
        let answers = |times| {
            let mut agendas = agendas();
            answer(&first(&agendas), Answer::Yes, times).show(&mut agendas);
            let events = Book::of(agendas.values()).events;
            events.iter().map(|event| event.answer).collect::<Vec<_>>()
        };
        assert_eq!(answers(Times::This), [Some(Answer::Yes), None]);
        assert_eq!(answers(Times::All), [Some(Answer::Yes); 2]);
    }

    #[test]
    fn several_changes_to_one_event_are_told_as_what_they_come_to() {
        let agendas = agendas();
        let one = first(&agendas);
        // Yes then no: the organizer hears of the no alone.
        let said = |answers: &[Answer]| {
            let said = answers.iter().map(|said| answer(&one, *said, Times::This));
            merged(said)
        };
        let no = answer(&one, Answer::No, Times::This);
        assert_eq!(said(&[Answer::Yes, Answer::No]), [no]);
        // Renamed, then moved: one update, from the event as it was.
        let renamed = update(&one, |draft| draft.title = "Renamed".into());
        let Change::Update { draft, .. } = &renamed else {
            unreachable!()
        };
        let as_renamed = rewritten(&one, draft);
        let moved = update(&as_renamed, |draft| {
            draft.end = When::At(at(22, 11, 0).to_utc())
        });
        let both = merged([renamed.clone(), moved]);
        let [Change::Update { event, draft, .. }] = &both[..] else {
            panic!("{both:?}")
        };
        assert_eq!(
            (event.title.as_str(), draft.title.as_str()),
            ("one", "Renamed")
        );
        assert_eq!(draft.end, When::At(at(22, 11, 0).to_utc()));
        // Put back as it was, nobody hears of it; deleted, only that is told.
        let back = update(&as_renamed, |draft| draft.title = one.title.clone());
        assert!(merged([renamed.clone(), back]).is_empty());
        let gone = delete(&one, Times::This);
        assert_eq!(merged([renamed, gone.clone()]), [gone]);
    }

    #[test]
    fn every_time_of_an_event_takes_in_each_and_never_the_other_way() {
        let agendas = agendas();
        let events = Book::of(agendas.values()).events;
        let (one, two) = (&events[0], &events[1]);
        let this = answer(two, Answer::No, Times::This);
        let all = answer(one, Answer::Yes, Times::All);
        assert!(all.concerns(&this) && this.concerns(&all));
        assert_eq!(
            merged([this.clone(), all.clone()]).as_slice(),
            std::slice::from_ref(&all)
        );
        assert_eq!(merged([all.clone(), this.clone()]), [all, this]);
        let elsewhere = answer(one, Answer::Yes, Times::This);
        assert!(!elsewhere.concerns(&answer(two, Answer::Yes, Times::This)));
        let none = delete(one, Times::All);
        let renamed = update(two, |draft| draft.title = "Renamed".into());
        assert_eq!(merged([renamed, none.clone()]), [none]);
    }
}
