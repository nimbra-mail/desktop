//! Every connected account's calendars and events as one, and what a view shows of them: a
//! Space's calendars whole, and the time the others take as Busy, without a word of what is
//! in it.

use std::collections::{HashMap, HashSet};

use chrono::{DateTime, Local, NaiveDate};
use nimbra_core::calendar::{Answer, Calendar, Event, When, kept::Agenda, planning};

use super::prefs::{ALL_SPACES, CalendarPrefs};

/// Which event: an id is only its own within its calendar.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct EventKey {
    pub account: String,
    pub calendar: String,
    pub id: String,
}

impl EventKey {
    pub fn of(event: &Event) -> Self {
        EventKey {
            account: event.account.clone(),
            calendar: event.calendar.clone(),
            id: event.id.clone(),
        }
    }

    pub fn is(&self, event: &Event) -> bool {
        self.id == event.id && self.calendar == event.calendar && self.account == event.account
    }
}

/// How the calendar is looked at: every Space's at once, or one Space's.
pub struct View<'a> {
    pub prefs: &'a CalendarPrefs,
    /// `ALL_SPACES`, or the Space's id.
    pub id: &'a str,
    /// The Space each calendar account is in, by account id. Empty without Spaces.
    pub spaces: &'a HashMap<String, String>,
}

impl View<'_> {
    /// Whether the view is about this calendar: the sidebar lists it.
    pub fn lists(&self, calendar: &Calendar) -> bool {
        self.id == ALL_SPACES
            || self
                .spaces
                .get(&calendar.account)
                .is_none_or(|space| space == self.id)
    }

    pub fn shows(&self, calendar: &Calendar) -> bool {
        self.lists(calendar) && self.prefs.shows(self.id, calendar)
    }
}

/// The meetings the user organises, one time of each (`Book::organized`).
pub struct Organized<'a>(HashSet<(&'a str, Option<When>)>);

impl Organized<'_> {
    /// `event` is the copy an account of the user's was sent of one of them. It says nothing
    /// the organizer's does not, and stays at the old time until that account hears of a move.
    pub fn sent(&self, event: &Event) -> bool {
        event.answer.is_some() && !event.uid.is_empty() && self.0.contains(&one_time(event))
    }
}

/// One time of a meeting, moved since or not, the same in every calendar it is in.
pub fn one_time(event: &Event) -> (&str, Option<When>) {
    let is_repeated = event.series.is_some();
    let at = is_repeated.then(|| event.original.unwrap_or(event.start));
    (&event.uid, at)
}

/// A free or taken stretch of time.
pub type Stretch = (DateTime<Local>, DateTime<Local>);

#[derive(Default)]
pub struct Book {
    pub calendars: Vec<Calendar>,
    pub events: Vec<Event>,
}

impl Book {
    /// The accounts' agendas as one, in the accounts' order.
    pub fn of<'a>(agendas: impl IntoIterator<Item = &'a Agenda>) -> Self {
        let mut book = Book::default();
        for agenda in agendas {
            book.calendars.extend(agenda.calendars.iter().cloned());
            book.events.extend(agenda.events());
        }
        book
    }

    pub fn calendar_of(&self, event: &Event) -> Option<&Calendar> {
        self.calendars
            .iter()
            .find(|c| c.id == event.calendar && c.account == event.account)
    }

    pub fn find(&self, key: &EventKey) -> Option<&Event> {
        self.events.iter().find(|event| key.is(event))
    }

    /// The user's own copies of what an invitation email is about: every time of `uid`, or
    /// the one the series has at `occurrence`.
    pub fn invited_to(&self, uid: &str, occurrence: Option<When>) -> impl Iterator<Item = &Event> {
        self.events
            .iter()
            // Outlook writes its ids in hex, in either case.
            .filter(move |event| !uid.is_empty() && event.uid.eq_ignore_ascii_case(uid))
            .filter(move |event| {
                occurrence.is_none_or(|at| is_same_time(event.original.unwrap_or(event.start), at))
            })
            .filter(|event| self.is_own_time(event))
    }

    /// No time of the repeating meeting `event` is of has an answer yet.
    pub fn is_series_waiting(&self, event: &Event) -> bool {
        let is_of = |other: &&Event| {
            (&other.series, &other.account, &other.calendar)
                == (&event.series, &event.account, &event.calendar)
        };
        event.series.is_some()
            && self
                .events
                .iter()
                .filter(is_of)
                .all(|other| other.answer == Some(Answer::Waiting))
    }

    /// The calendar holds the user's own time. A colleague's calendar or the holidays never
    /// put them in two places.
    fn is_own_time(&self, event: &Event) -> bool {
        self.calendar_of(event).is_some_and(|calendar| calendar.own)
    }

    /// The user's own copy of a meeting they invited others to: the one they can change.
    fn is_organizers(&self, event: &Event) -> bool {
        // Google calls a colleague the organizer of theirs in their calendar, and a copy read
        // from a file has nobody else for one.
        event.mine
            && event.can_change
            && event.answer.is_none()
            && !event.guests.is_empty()
            && self.is_own_time(event)
    }

    /// What the user organises in the calendars that count.
    pub fn organized(&self, counts: impl Fn(&Calendar) -> bool) -> Organized<'_> {
        let own = self.events.iter().filter(|event| self.is_organizers(event));
        let own = own.filter(|event| self.calendar_of(event).is_some_and(&counts));
        Organized(own.map(one_time).collect())
    }

    /// Whether the guests of `event`, one of the user's own, hear of what is done to it: some
    /// servers do not write to them.
    pub fn tells_guests(&self, event: &Event) -> bool {
        self.calendar_of(event)
            .is_none_or(|calendar| calendar.invites)
    }

    /// The meetings among `events` that the user organises, in the calendars a view shows.
    pub fn organized_among<'a>(&self, events: &'a [Event], view: &View) -> Organized<'a> {
        let own = events.iter().filter(|event| self.is_organizers(event));
        let own = own.filter(|event| self.calendar_of(event).is_some_and(|c| view.shows(c)));
        Organized(own.map(one_time).collect())
    }

    /// Of the copies of a meeting, the lowest is the one that stands for it: the organizer's,
    /// then one that can be answered, then the one in the account's own calendar.
    pub fn rank(&self, event: &Event) -> (bool, bool, bool) {
        let primary = self.calendar_of(event).is_some_and(|c| c.primary);
        (!self.is_organizers(event), event.answer.is_none(), !primary)
    }

    /// The copy of `event` a view shows in its place, or itself. `None` when it shows none.
    pub fn shown_copy(&self, view: &View, event: &Event) -> Option<&Event> {
        let is_copy = |other: &&Event| {
            other.is_copy_of(event) || (!event.uid.is_empty() && one_time(other) == one_time(event))
        };
        self.events
            .iter()
            .filter(is_copy)
            .filter(|other| other.answer != Some(Answer::No))
            .filter(|other| self.calendar_of(other).is_some_and(|c| view.shows(c)))
            .min_by_key(|other| self.rank(other))
    }

    /// Every event that takes the user's time, shown or not.
    pub fn taken(&self) -> impl Iterator<Item = &Event> {
        let organized = self.organized(|_| true);
        self.events
            .iter()
            .filter(move |event| event.busy() && self.is_own_time(event) && !organized.sent(event))
    }

    /// What the user has already said yes to over that time, in any calendar. Two
    /// invitations not answered yet are no conflict.
    pub fn clashes(&self, moved: Option<&Event>, start: When, end: When) -> Vec<&Event> {
        let mut settled: Vec<&Event> = self
            .taken()
            .filter(|event| event.answer != Some(Answer::Waiting))
            .collect();
        // Of a meeting in two calendars, the first stands for it.
        settled.sort_by_key(|event| self.rank(event));
        planning::clashes(settled, moved, start, end)
    }

    /// A day that is not worked: the holidays the user follows.
    pub fn is_day_off(&self, day: NaiveDate) -> bool {
        self.events.iter().any(|event| {
            let (When::Day(from), When::Day(to)) = (event.start, event.end) else {
                return false;
            };
            from <= day && day < to && self.calendar_of(event).is_some_and(is_holidays)
        })
    }

    /// The events a view shows between two moments, each once: a meeting that is in two
    /// calendars is the user's own copy of it, the organizer's when that is them.
    pub fn shown<'a>(
        &'a self,
        view: &View,
        from: DateTime<Local>,
        to: DateTime<Local>,
    ) -> Vec<&'a Event> {
        let organized = self.organized(|calendar| view.shows(calendar));
        let mut found: Vec<&Event> = self
            .events
            .iter()
            .filter(|event| event.within(from, to) && event.answer != Some(Answer::No))
            .filter(|event| !organized.sent(event))
            .filter(|event| self.calendar_of(event).is_some_and(|c| view.shows(c)))
            .collect();
        found.sort_by_key(|event| self.rank(event));
        let mut seen = HashSet::new();
        found.retain(|event| event.uid.is_empty() || seen.insert((&event.uid, event.start)));
        found.sort_by_key(|event| (event.start.moment(), std::cmp::Reverse(event.end.moment())));
        found
    }

    /// The time taken by what a view does not show, between two moments: stretches that
    /// touch are one. An invitation still waiting there is not said.
    pub fn busy(&self, view: &View, from: DateTime<Local>, to: DateTime<Local>) -> Vec<Stretch> {
        let hidden = self.hidden(view, from, to);
        let mut hours: Vec<Stretch> = hidden
            .into_iter()
            .filter(|event| !event.start.is_day())
            .map(|event| (event.start.moment(), event.end.moment()))
            .collect();
        hours.sort();
        let mut joined: Vec<Stretch> = Vec::new();
        for (start, end) in hours {
            match joined.last_mut() {
                Some(last) if start <= last.1 => last.1 = last.1.max(end),
                _ => joined.push((start, end)),
            }
        }
        joined
    }

    /// The whole days taken by what a view does not show, between two moments.
    pub fn busy_days(
        &self,
        view: &View,
        from: DateTime<Local>,
        to: DateTime<Local>,
    ) -> HashSet<NaiveDate> {
        let mut days = HashSet::new();
        for event in self.hidden(view, from, to) {
            if let (When::Day(first), When::Day(after)) = (event.start, event.end) {
                let shown = first.max(from.date_naive()).iter_days();
                let last = after.min(to.date_naive());
                days.extend(shown.take_while(|day| *day < last));
            }
        }
        days
    }

    /// What takes the user's time between two moments and a view does not show.
    fn hidden(&self, view: &View, from: DateTime<Local>, to: DateTime<Local>) -> Vec<&Event> {
        let shown: HashSet<_> = self
            .shown(view, from, to)
            .into_iter()
            .map(|event| (&event.uid, event.start))
            .collect();
        self.taken()
            .filter(|event| event.within(from, to))
            .filter(|event| event.answer != Some(Answer::Waiting))
            .filter(|event| !self.calendar_of(event).is_some_and(|c| view.shows(c)))
            .filter(|event| event.uid.is_empty() || !shown.contains(&(&event.uid, event.start)))
            .collect()
    }

    /// Invitations the view shows that wait for the user's answer, those over left out, and
    /// those to a meeting of their own.
    pub fn to_answer(&self, view: &View, now: DateTime<Local>) -> usize {
        let organized = self.organized(|calendar| view.shows(calendar));
        let mut series = HashSet::new();
        self.events
            .iter()
            .filter(|event| event.answer == Some(Answer::Waiting) && event.end.moment() > now)
            .filter(|event| !organized.sent(event))
            .filter(|event| {
                self.calendar_of(event)
                    .is_some_and(|calendar| calendar.own && view.shows(calendar))
            })
            // Each time of a repeating one is the same question.
            .filter(|event| series.insert(event.series.as_ref().unwrap_or(&event.id)))
            .count()
    }
}

/// Whether the time a series has for one of its events is the one an email names. A whole
/// day may be told as its midnight.
fn is_same_time(has: When, named: When) -> bool {
    match (has, named) {
        (When::Day(day), When::At(at)) | (When::At(at), When::Day(day)) => {
            at.date_naive() == day || at.with_timezone(&Local).date_naive() == day
        }
        (has, named) => has == named,
    }
}

/// A public holidays calendar, as Google names it in every language.
fn is_holidays(calendar: &Calendar) -> bool {
    calendar.id.contains("#holiday@")
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use chrono::TimeZone as _;

    pub fn at(day: u32, hour: u32, minute: u32) -> DateTime<Local> {
        Local
            .with_ymd_and_hms(2026, 12, day, hour, minute, 0)
            .unwrap()
    }

    pub fn calendar(account: &str, id: &str) -> Calendar {
        Calendar {
            id: id.into(),
            account: account.into(),
            name: id.into(),
            color: None,
            writable: true,
            primary: false,
            shown: true,
            video: false,
            own: true,
            answers: true,
            reminds: Default::default(),
            own_reminders: true,
            deletable: true,
            keeps_private: true,
            keeps_free: true,
            invites: true,
        }
    }

    pub fn event(
        (account, calendar): (&str, &str),
        id: &str,
        start: DateTime<Local>,
        end: DateTime<Local>,
    ) -> Event {
        Event {
            id: id.into(),
            account: account.into(),
            calendar: calendar.into(),
            uid: id.into(),
            series: None,
            original: None,
            changed_alone: false,
            title: id.into(),
            start: When::At(start.to_utc()),
            end: When::At(end.to_utc()),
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
        }
    }

    fn book() -> Book {
        Book {
            calendars: vec![calendar("work", "team"), calendar("home", "personal")],
            events: vec![
                event(("work", "team"), "review", at(22, 11, 0), at(22, 12, 0)),
                event(
                    ("home", "personal"),
                    "dentist",
                    at(22, 14, 0),
                    at(22, 15, 0),
                ),
                event(
                    ("home", "personal"),
                    "pharmacy",
                    at(22, 15, 0),
                    at(22, 15, 30),
                ),
            ],
        }
    }

    fn spaces() -> HashMap<String, String> {
        [("work", "w"), ("home", "h")]
            .map(|(account, space)| (account.to_string(), space.to_string()))
            .into()
    }

    fn titles(events: Vec<&Event>) -> Vec<&str> {
        events.into_iter().map(|e| e.title.as_str()).collect()
    }

    #[test]
    fn a_space_shows_its_own_and_the_rest_only_as_busy() {
        let (book, spaces, prefs) = (book(), spaces(), CalendarPrefs::default());
        let (from, to) = (at(22, 0, 0), at(23, 0, 0));
        let all = View {
            prefs: &prefs,
            id: ALL_SPACES,
            spaces: &spaces,
        };
        assert_eq!(
            titles(book.shown(&all, from, to)),
            ["review", "dentist", "pharmacy"]
        );
        assert!(book.busy(&all, from, to).is_empty());
        let work = View {
            prefs: &prefs,
            id: "w",
            spaces: &spaces,
        };
        assert_eq!(titles(book.shown(&work, from, to)), ["review"]);
        // One stretch: that there are two events there is not said either.
        assert_eq!(
            book.busy(&work, from, to),
            [(at(22, 14, 0), at(22, 15, 30))]
        );
    }

    #[test]
    fn a_hidden_calendar_still_takes_its_time() {
        let (book, spaces) = (book(), spaces());
        let mut prefs = CalendarPrefs::default();
        prefs.show(ALL_SPACES, &book.calendars[1], false);
        let all = View {
            prefs: &prefs,
            id: ALL_SPACES,
            spaces: &spaces,
        };
        let (from, to) = (at(22, 0, 0), at(23, 0, 0));
        assert_eq!(titles(book.shown(&all, from, to)), ["review"]);
        assert_eq!(book.busy(&all, from, to).len(), 1);
        let (start, end) = (
            When::At(at(22, 14, 30).to_utc()),
            When::At(at(22, 16, 0).to_utc()),
        );
        assert_eq!(
            titles(book.clashes(None, start, end)),
            ["dentist", "pharmacy"]
        );
    }

    #[test]
    fn a_colleagues_calendar_is_not_the_users_time() {
        let mut book = book();
        book.calendars[1].own = false;
        let (start, end) = (
            When::At(at(22, 14, 0).to_utc()),
            When::At(at(22, 15, 0).to_utc()),
        );
        assert!(book.clashes(None, start, end).is_empty());
        // Nor is an invitation not answered yet in the way.
        let mut book = self::book();
        book.events[1].answer = Some(Answer::Waiting);
        assert!(book.clashes(None, start, end).is_empty());
    }

    #[test]
    fn a_meeting_in_two_calendars_shows_once_as_the_copy_to_answer() {
        let mut book = book();
        let mut invited = event(("home", "personal"), "copy", at(22, 11, 0), at(22, 12, 0));
        invited.uid = "review".into();
        invited.answer = Some(Answer::Waiting);
        book.events.push(invited);
        let (spaces, prefs) = (spaces(), CalendarPrefs::default());
        let all = View {
            prefs: &prefs,
            id: ALL_SPACES,
            spaces: &spaces,
        };
        let shown = book.shown(&all, at(22, 0, 0), at(22, 13, 0));
        assert_eq!(titles(shown), ["copy"]);
        assert_eq!(book.to_answer(&all, at(22, 10, 0)), 1);
        assert_eq!(book.to_answer(&all, at(22, 13, 0)), 0);
        assert_eq!(book.invited_to("review", None).count(), 2);
        assert_eq!(book.invited_to("", None).count(), 0);
        // Seen in a colleague's calendar, it is theirs to answer.
        book.calendars[1].own = false;
        assert_eq!(book.to_answer(&all, at(22, 10, 0)), 0);
        assert_eq!(book.invited_to("review", None).count(), 1);
        book.calendars[1].own = true;
        // In Work alone, the copy that is there: the time is not said to be busy twice.
        let work = View {
            prefs: &prefs,
            id: "w",
            spaces: &spaces,
        };
        assert_eq!(
            titles(book.shown(&work, at(22, 0, 0), at(22, 13, 0))),
            ["review"]
        );
        assert!(book.busy(&work, at(22, 0, 0), at(22, 13, 0)).is_empty());
    }

    #[test]
    fn a_refused_event_is_gone() {
        let mut book = book();
        book.events[0].answer = Some(Answer::No);
        let (spaces, prefs) = (spaces(), CalendarPrefs::default());
        let all = View {
            prefs: &prefs,
            id: ALL_SPACES,
            spaces: &spaces,
        };
        assert_eq!(
            titles(book.shown(&all, at(22, 0, 0), at(22, 13, 0))),
            Vec::<&str>::new()
        );
        assert!(book.busy(&all, at(22, 0, 0), at(22, 13, 0)).is_empty());
    }

    #[test]
    fn outlooks_email_is_known_with_its_id_in_small_letters() {
        let mut book = book();
        let outlook = format!("040000008200E00074C5B7101A82E008{}AB", "0".repeat(50));
        book.events[0].uid = outlook.clone();
        assert_eq!(book.invited_to(&outlook.to_lowercase(), None).count(), 1);
    }

    #[test]
    fn an_email_about_one_time_of_a_series_is_about_that_time_moved_since_or_not() {
        let mut book = book();
        for (event, day) in book.events.iter_mut().zip([22, 23, 24]) {
            event.uid = "standup".into();
            event.series = Some("standup".into());
            event.original = Some(When::At(at(day, 9, 0).to_utc()));
        }
        let about = |occurrence| {
            let events = book.invited_to("standup", occurrence);
            events.map(|event| event.id.as_str()).collect::<Vec<_>>()
        };
        assert_eq!(about(None), ["review", "dentist", "pharmacy"]);
        let on = |day| Some(When::At(at(day, 9, 0).to_utc()));
        assert_eq!(about(on(23)), ["dentist"]);
        assert!(about(on(25)).is_empty());
        let day = When::Day(at(24, 0, 0).date_naive());
        assert_eq!(about(Some(day)), ["pharmacy"]);
    }

    #[test]
    fn a_day_away_in_a_hidden_calendar_is_a_busy_day() {
        let mut book = book();
        let day = |day| When::Day(at(day, 0, 0).date_naive());
        (book.events[1].start, book.events[1].end) = (day(22), day(24));
        let (spaces, prefs) = (spaces(), CalendarPrefs::default());
        let work = View {
            prefs: &prefs,
            id: "w",
            spaces: &spaces,
        };
        let days = book.busy_days(&work, at(23, 0, 0), at(25, 0, 0));
        assert_eq!(days, [at(23, 0, 0).date_naive()].into());
        assert!(book.busy(&work, at(23, 0, 0), at(25, 0, 0)).is_empty());
        let (start, end) = (at(23, 9, 0).to_utc(), at(23, 10, 0).to_utc());
        let met = book.clashes(None, When::At(start), When::At(end));
        assert_eq!(titles(met), ["dentist"]);
    }
}
