//! The sample calendar (`NIMBRA_DEMO=1`), for trying it and for screenshots: an account
//! at each provider, and a second at Microsoft with the address of another, whose events are
//! around today. It is a `Provider` like the others,
//! kept in memory, so everything done to it goes the way it does with a real one. Nothing is
//! sent to anyone.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, MutexGuard, PoisonError};

use anyhow::Result;
use chrono::{DateTime, Datelike as _, Duration, Local, NaiveDate, TimeZone as _, Utc};
use nimbra_core::calendar::anew::{Repeats, Series};
use nimbra_core::calendar::busy::Seen;
use nimbra_core::calendar::colors::COLORS;
use nimbra_core::calendar::moving::{Stays, Ways};
use nimbra_core::calendar::repeat::{Ends, On, Repeat};
use nimbra_core::calendar::search::{Asked, Found, Limits};
use nimbra_core::calendar::{
    Account, Answer, Calendar, Changed, Draft, Event, Gone, Guest, NotAllowed, Provider, Reminds,
    Service, Times, When, midnight,
    series::{self, Loses},
};

use super::anew;
use super::changes::is_one_of;
use super::series::{along, given, shifted};

pub const WORK: &str = "sample-work";
pub const HELLO: &str = "sample-hello";
pub const HOME: &str = "sample-home";
pub const OUTLOOK: &str = "sample-outlook";

/// The sample accounts, at the addresses the sample mail has (`data::sample_accounts`).
pub fn accounts() -> Vec<Account> {
    [
        (WORK, Service::Google, "mira@northwind.studio"),
        (HELLO, Service::Microsoft, "hello@northwind.studio"),
        (HOME, Service::Zoho, "mira.kovac@gmail.com"),
        (OUTLOOK, Service::Microsoft, "mira.kovac@gmail.com"),
    ]
    .map(|(id, service, email)| Account {
        id: id.into(),
        service,
        email: email.into(),
        identity: None,
        region: None,
        server: None,
    })
    .to_vec()
}

/// `NIMBRA_CALENDAR_NOW="2026-12-22 10:24"` holds the sample's clock, for screenshots. The
/// tests hold it at that same time.
pub fn held_clock() -> Option<DateTime<Local>> {
    let asked = std::env::var("NIMBRA_CALENDAR_NOW").ok();
    let text = asked.or_else(|| cfg!(test).then(|| "2026-12-22 10:24".into()))?;
    let time = chrono::NaiveDateTime::parse_from_str(&text, "%Y-%m-%d %H:%M").ok()?;
    Local.from_local_datetime(&time).earliest()
}

/// One sample account's calendars, in memory.
pub struct Sample {
    account: String,
    today: NaiveDate,
    events: Mutex<Vec<Event>>,
    calendars: Mutex<Vec<Calendar>>,
    /// How each series repeats, and its first time.
    rules: Mutex<BTreeMap<String, (Repeat, When)>>,
}

/// How long the sample has the times of a series that is made or changed.
const AHEAD: Duration = Duration::days(120);

impl Sample {
    pub fn new(account: &str, now: DateTime<Local>) -> Self {
        Sample {
            account: account.to_string(),
            today: now.date_naive(),
            events: Mutex::new(
                events(now)
                    .into_iter()
                    .filter(|event| event.account == account)
                    .collect(),
            ),
            calendars: Mutex::new(
                calendars()
                    .into_iter()
                    .filter(|calendar| calendar.account == account)
                    .collect(),
            ),
            rules: Mutex::new(rules(now)),
        }
    }

    /// Has this event too, as if it had been made there.
    #[cfg(test)]
    pub fn hold(&self, event: Event) {
        self.events.lock().unwrap().push(event);
    }

    /// Has its events otherwise, as if they had been made so.
    #[cfg(test)]
    pub fn with_events(&self, change: impl Fn(&mut Event)) {
        self.events.lock().unwrap().iter_mut().for_each(change);
    }

    /// A series whose rule has no words here: it is not on the day it starts.
    #[cfg(test)]
    pub fn keep_rule(&self, series: &str) {
        if let Some((_, When::At(first))) = self.rules().get_mut(series) {
            *first += Duration::days(1);
        }
    }

    fn rules(&self) -> MutexGuard<'_, BTreeMap<String, (Repeat, When)>> {
        self.rules.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A series put at another time, or from one of its times on, repeats on its new days.
    fn rule_follows(&self, event: &Event, draft: &Draft, times: Times) {
        let mut rules = self.rules();
        let series = event.series.as_ref().filter(|_| times != Times::This);
        let Some((series, (repeat, first))) =
            series.and_then(|series| Some((series, rules.get(series)?.clone())))
        else {
            return;
        };
        let day = |when: When| when.moment().date_naive();
        let repeat = super::repeat::moved(&repeat, day(event.start), day(draft.start));
        let Some(repeat) = repeat else { return };
        match times {
            Times::Following => {
                rules.insert(format!("{}-new", event.id), (repeat, draft.start));
            }
            _ => {
                let first = shifted(first, event.start, draft).map_or(first, |(start, _)| start);
                rules.insert(series.clone(), (repeat, first));
            }
        }
    }

    fn service(&self) -> Service {
        let mut accounts = accounts().into_iter();
        let own = accounts.find(|account| account.id == self.account);
        own.map_or(Service::Google, |account| account.service)
    }

    fn series(&self, (repeat, first): &(Repeat, When)) -> Repeats {
        let written = format!("{repeat:?}");
        let repeat = Some(repeat.clone());
        Repeats::Series(Series::new(repeat, *first, written, self.service()))
    }

    /// `event` repeats as `draft` says from then on: the times that were there are not anymore,
    /// and those that come are, for some months.
    fn repeat_anew(&self, event: &Event, draft: &Draft, times: Times) -> Result<Event> {
        let service = self.service();
        let is_meant = series::choices(service, event, Some(draft)).contains(&times);
        anyhow::ensure!(is_meant && event.mine, NotAllowed);
        anyhow::ensure!(draft.was == Some(self.repeats(event)?), Changed);
        let first = match &draft.was {
            Some(Repeats::Series(series)) => series.first,
            _ => event.start,
        };
        let is_first = event.original.is_none_or(|at| at == first);
        let given = given(event, draft, times);
        self.change(|events| {
            anyhow::ensure!(events.iter().any(|e| e.id == event.id), Gone);
            events.retain(|e| !is_one_of(e, event, times));
            let within = (NaiveDate::MIN, self.today + AHEAD);
            let Some(all) = anew::times(event, draft, times, service, within) else {
                // This one is the last, or an event of its own.
                let is_alone = is_first || nimbra_core::calendar::anew::is_split(event, draft);
                let one = Event {
                    series: given.series.clone().filter(|_| !is_alone),
                    original: given.original.filter(|_| !is_alone),
                    ..given
                };
                if let Some((repeat, _)) =
                    self.rules().get_mut(event.series.as_deref().unwrap_or(""))
                {
                    repeat.ends = Ends::On(event.start.moment().date_naive());
                }
                events.push(one.clone());
                return Ok(one);
            };
            let planned = nimbra_core::calendar::anew::planned(event, draft, times, service);
            let ((repeat, _), (start, _)) = planned.zip(all.first().copied()).ok_or(NotAllowed)?;
            let known = event.series.clone().unwrap_or_else(|| event.id.clone());
            // Its end alone changes: it stays the same series, whatever times that is for.
            let is_same = event.series.is_none()
                || times == Times::All
                || is_first
                || !nimbra_core::calendar::anew::is_split(event, draft);
            let series = if is_same {
                known
            } else {
                format!("{}-new", event.id)
            };
            self.rules().insert(series.clone(), (repeat, start));
            let own = given.start.moment().date_naive();
            let there: BTreeSet<When> = events
                .iter()
                .filter(|e| e.series.as_ref() == Some(&series))
                .filter_map(|e| e.original)
                .collect();
            let of = |(start, end): (When, When)| {
                let day = start.moment().date_naive();
                Event {
                    id: match day == own {
                        true => event.id.clone(),
                        false => format!("{series}-{day}"),
                    },
                    series: Some(series.clone()),
                    original: Some(start),
                    start,
                    end,
                    ..given.clone()
                }
            };
            let new = all.into_iter().filter(|(start, _)| !there.contains(start));
            let new: Vec<Event> = new.map(of).collect();
            let one = new.iter().find(|e| e.id == event.id).or(new.first());
            let one = one.cloned().unwrap_or(given);
            events.extend(new);
            Ok(one)
        })
    }

    fn change<T>(&self, change: impl FnOnce(&mut Vec<Event>) -> Result<T>) -> Result<T> {
        change(&mut self.events.lock().unwrap_or_else(PoisonError::into_inner))
    }

    fn kept(&self) -> MutexGuard<'_, Vec<Calendar>> {
        self.calendars
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

fn written(event: Event, draft: &Draft) -> Event {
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
        ..event
    }
}

impl Provider for Sample {
    fn calendars(&self) -> Result<Vec<Calendar>> {
        Ok(self.kept().clone())
    }

    fn events(&self, calendar: &str, from: DateTime<Utc>, to: DateTime<Utc>) -> Result<Vec<Event>> {
        self.change(|events| {
            Ok(events
                .iter()
                .filter(|event| event.calendar == calendar)
                .filter(|event| event.within(from.with_timezone(&Local), to.with_timezone(&Local)))
                .cloned()
                .collect())
        })
    }

    /// As the provider each account is at can search: Microsoft the titles alone, Zoho what is
    /// around today.
    fn search(&self, calendar: &str, asked: &Asked) -> Result<Found> {
        let away = |days| asked.now + Duration::days(days);
        let limits = Limits {
            titles_only: self.account == HELLO,
            between: (self.account == HOME).then(|| (away(-186), away(372))),
            ..Limits::default()
        };
        self.change(|events| {
            let of = events.iter().filter(|event| event.calendar == calendar);
            Ok(Found {
                events: of.filter(|e| asked.words.find(e)).cloned().collect(),
                limits,
            })
        })
    }

    fn create(&self, calendar: &str, draft: &Draft) -> Result<Event> {
        self.change(|events| {
            let id = format!("made-{}", events.len());
            let mut event = written(blank(&self.account, calendar, &id), draft);
            event.join = draft
                .video
                .then(|| "https://meet.google.com/new-smpl-evt".into());
            events.push(event.clone());
            Ok(event)
        })
        .and_then(|event| {
            // One that repeats has all its times at once, as at a provider.
            let was = draft.repeat.as_ref().map(|_| Repeats::Once);
            let Some(was) = was else { return Ok(event) };
            let draft = Draft {
                was: Some(was),
                ..draft.clone()
            };
            self.repeat_anew(&event, &draft, Times::This)
        })
    }

    fn repeats(&self, event: &Event) -> Result<Repeats> {
        let Some(series) = &event.series else {
            return Ok(Repeats::Once);
        };
        let rules = self.rules();
        Ok(self.series(rules.get(series).ok_or(Gone)?))
    }

    fn update(&self, event: &Event, draft: &Draft, times: Times) -> Result<Event> {
        let alone = self.changed_alone(event)?;
        let lost = series::lost(alone.as_deref(), event, draft, times);
        anyhow::ensure!(lost.is_some_and(|lost| lost <= draft.agreed), Loses(lost));
        if draft.was.is_some() {
            return self.repeat_anew(event, draft, times);
        }
        self.change(|events| {
            let kept = events.iter().find(|e| e.id == event.id).ok_or(Gone)?;
            let is_own = kept.account != HOME && series::is_own(kept, draft);
            anyhow::ensure!(kept.can_change || is_own, NotAllowed);
            let made = given(kept, draft, times);
            let meant = events.iter_mut().filter(|e| is_one_of(e, event, times));
            for other in meant {
                *other = match other.id == event.id {
                    true => made.clone(),
                    false => along(other, event, draft),
                };
                if times == Times::Following {
                    other.series = Some(format!("{}-new", event.id));
                }
            }
            self.rule_follows(event, draft, times);
            Ok(events
                .iter()
                .find(|e| e.id == event.id)
                .ok_or(Gone)?
                .clone())
        })
    }

    fn changed_alone(&self, event: &Event) -> Result<Option<Vec<When>>> {
        self.change(|events| {
            let times = events.iter().filter(|e| is_one_of(e, event, Times::All));
            let alone = times.filter_map(|e| e.original.filter(|original| *original != e.start));
            Ok(Some(alone.collect()))
        })
    }

    fn delete(&self, event: &Event, times: Times) -> Result<()> {
        self.change(|events| {
            events.retain(|e| !is_one_of(e, event, times));
            Ok(())
        })
    }

    fn answer(&self, event: &Event, answer: Answer, times: Times) -> Result<()> {
        self.change(|events| {
            anyhow::ensure!(events.iter().any(|e| e.id == event.id), Gone);
            for kept in events {
                let another = times == Times::All && event.series.is_some();
                if kept.id == event.id || (another && kept.series == event.series) {
                    kept.answer = Some(answer);
                }
            }
            Ok(())
        })
    }

    fn ways(&self, event: &Event) -> Result<Ways> {
        self.change(|events| {
            let kept = events.iter().find(|e| e.id == event.id).ok_or(Gone)?;
            Ok(Ways {
                moved: (!kept.guests.is_empty()).then_some(Stays::Guests),
                copied: match kept {
                    _ if !kept.guests.is_empty() => Some(Stays::Guests),
                    _ if kept.series.is_some() => Some(Stays::Repeats),
                    _ => kept.join.as_ref().map(|_| Stays::Video),
                },
            })
        })
    }

    /// Whatever is written in the sample is.
    fn notes_are_text(&self, _: &Event) -> Result<bool> {
        Ok(true)
    }

    fn move_to(&self, event: &Event, calendar: &str) -> Result<Event> {
        self.change(|events| {
            anyhow::ensure!(events.iter().any(|e| e.id == event.id), Gone);
            for kept in events {
                let is_time = event.series.is_some() && kept.series == event.series;
                if kept.id == event.id || is_time {
                    kept.calendar = calendar.into();
                }
            }
            Ok(Event {
                calendar: calendar.into(),
                ..event.clone()
            })
        })
    }

    fn copy(&self, _: &Event, calendar: &str, draft: &Draft) -> Result<Event> {
        self.create(calendar, draft)
    }

    /// The colleagues' hours are those of `hours_taken`; anyone else's are not seen.
    fn busy(&self, people: &[String], from: DateTime<Utc>, to: DateTime<Utc>) -> Result<Vec<Seen>> {
        let days = |email: &str| {
            let around = (-8..=30).map(|day| self.today + Duration::days(day));
            let hours = |day| Some((day, hours_taken(email, day)?));
            around.map(hours).collect::<Option<Vec<_>>>()
        };
        let seen = |email: &String| match days(email) {
            None => Seen::Hidden,
            Some(days) => Seen::Busy(
                days.into_iter()
                    .flat_map(|(day, hours)| hours.iter().map(move |hours| (day, *hours)))
                    .map(|(day, (start, end))| (moment(day, start), moment(day, end)))
                    .filter(|(start, end)| *start < to && *end > from)
                    .collect(),
            ),
        };
        Ok(people.iter().map(seen).collect())
    }

    fn create_calendar(&self, name: &str) -> Result<Calendar> {
        let mut calendars = self.kept();
        let made = Calendar {
            id: format!("made-calendar-{}", calendars.len()),
            name: name.into(),
            color: Some(0x3aa6a0),
            primary: false,
            // As at Google, where a new one is not ticked.
            shown: false,
            deletable: true,
            ..calendars.first().ok_or(Gone)?.clone()
        };
        calendars.push(made.clone());
        Ok(made)
    }

    fn delete_calendar(&self, calendar: &str) -> Result<()> {
        let mut calendars = self.kept();
        let known = calendars.iter().position(|known| known.id == calendar);
        let at = known.ok_or(Gone)?;
        anyhow::ensure!(calendars[at].deletable, NotAllowed);
        calendars.remove(at);
        Ok(())
    }
}

fn calendars() -> Vec<Calendar> {
    let calendar = |account: &str, id: &str, name: String, color, primary| Calendar {
        id: id.into(),
        account: account.into(),
        name,
        color: Some(color),
        writable: true,
        primary,
        shown: true,
        // As Zoho has it: no video link, and invitations answered on its own page.
        video: account != HOME,
        own: true,
        answers: account != HOME,
        // Google alone says it, for each calendar.
        reminds: match (account, id) {
            (WORK, "launches") => Reminds::Before(30),
            (WORK, _) => Reminds::Before(10),
            _ => Reminds::Unsaid,
        },
        own_reminders: account != HOME,
        deletable: !primary,
        keeps_private: true,
        keeps_free: true,
        invites: true,
    };
    let holidays = Calendar {
        writable: false,
        own: false,
        deletable: false,
        ..calendar(
            HOME,
            "si#holiday@sample",
            t!("calendar-sample-holidays").to_string(),
            0x85818f,
            false,
        )
    };
    vec![
        calendar(WORK, "mira", "Mira Kovač".into(), 0x6e5cf6, true),
        calendar(
            WORK,
            "team",
            t!("calendar-sample-team").to_string(),
            0x2f8fd8,
            false,
        ),
        calendar(
            WORK,
            "launches",
            t!("calendar-sample-launches").to_string(),
            0xe0508c,
            false,
        ),
        calendar(
            HELLO,
            "studio",
            t!("calendar-sample-studio").to_string(),
            0x1fa97a,
            true,
        ),
        calendar(
            HOME,
            "personal",
            t!("calendar-sample-personal").to_string(),
            0xe0852b,
            true,
        ),
        holidays,
        calendar(
            OUTLOOK,
            "outlook",
            t!("calendar-calendar").to_string(),
            0x8b7cff,
            true,
        ),
        // Outlook writes it from the contacts.
        Calendar {
            writable: false,
            deletable: false,
            ..calendar(
                OUTLOOK,
                "birthdays",
                t!("calendar-sample-birthdays").to_string(),
                0x3aa0c9,
                false,
            )
        },
    ]
}

fn blank(account: &str, calendar: &str, id: &str) -> Event {
    Event {
        id: id.into(),
        account: account.into(),
        calendar: calendar.into(),
        uid: format!("{id}@sample.nimbra.me"),
        series: None,
        original: None,
        changed_alone: false,
        title: String::new(),
        start: When::At(Utc::now()),
        end: When::At(Utc::now()),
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

/// Notes as a provider keeps them, longer than a card shows at once: a link by its name, one
/// written out, and one whose words are another address than its own.
const LAUNCH_NOTES: &str = "<p>The <a href=\"https://northwind.example/q4/plan\">launch \
    plan</a> is final, please read it before we meet.</p><p>Numbers: \
    https://northwind.example/q4/numbers.</p><p>Press kit: <a \
    href=\"https://files.northwind.example/press-kit\">northwind.example/press</a></p><p>We go \
    through the open points one by one: the embargo, the pricing page, the emails to customers \
    and who answers the press on the day. Bring what is still missing on your side, with a date \
    and a name.</p><p>Last year’s review: https://northwind.example/2025/review</p>";

/// Who the sample's mailbox is, as they sign.
pub const ME: &str = "Mira";
const JONAH: (&str, &str) = ("Jonah Reyes", "jonah@northwind.studio");
const ANA: (&str, &str) = ("Ana Petrović", "ana@northwind.studio");
const ELENA: (&str, &str) = ("Elena Brooks", "elena@northwind.studio");
const DANIEL: (&str, &str) = ("Daniel Osei", "daniel@osei.legal");
const SOFIA: (&str, &str) = ("Sofia Marin", "sofia@northwind.studio");
const TOM: (&str, &str) = ("Tom Weller", "tom@northwind.studio");

/// People the sample invites, for the form's suggestions.
pub fn people() -> Vec<Guest> {
    [JONAH, ANA, ELENA, DANIEL, SOFIA, TOM]
        .map(|person| guest(person, Answer::Waiting))
        .to_vec()
}

/// When a colleague is busy on a day, or `None` for someone of another company.
fn hours_taken(email: &str, day: NaiveDate) -> Option<&'static [(f64, f64)]> {
    use chrono::Weekday::{Fri, Mon, Sat, Sun, Thu, Tue, Wed};
    let is = |who: (&str, &str)| who.1.eq_ignore_ascii_case(email);
    if !email.ends_with("@northwind.studio") {
        return None;
    }
    Some(match day.weekday() {
        Sat | Sun => &[],
        Mon if is(JONAH) => &[(9.5, 10.), (11., 12.)],
        Tue if is(JONAH) => &[(9.5, 10.), (11., 12.5), (16., 17.)],
        Wed if is(JONAH) => &[(9.5, 10.), (12.5, 13.5), (16.5, 17.25)],
        Thu if is(JONAH) => &[(9.5, 10.), (14., 16.)],
        Fri if is(JONAH) => &[(9., 11.)],
        Mon if is(ANA) => &[(9.5, 10.), (13., 15.)],
        Tue if is(ANA) => &[(9.5, 10.), (11., 12.), (13., 16.)],
        Wed if is(ANA) => &[(9., 10.), (10.5, 11.5), (16., 17.)],
        Thu if is(ANA) => &[(9.5, 11.), (17., 19.)],
        Fri if is(ANA) => &[(11., 12.), (16., 18.)],
        _ => &[(9.5, 10.)],
    })
}

/// `hours` into a day (`11.5` is half past eleven).
fn moment(day: NaiveDate, hours: f64) -> DateTime<Utc> {
    (midnight(day) + Duration::minutes((hours * 60.) as i64)).to_utc()
}

fn guest((name, email): (&str, &str), answer: Answer) -> Guest {
    Guest {
        email: email.into(),
        name: name.into(),
        answer,
        optional: false,
        unreached: false,
    }
}

/// An event on its way to the sample: `day` days from today, between two hours (`11.5` is
/// half past eleven).
struct Sketch {
    event: Event,
    today: NaiveDate,
}

impl Sketch {
    fn at(mut self, day: i64, from: f64, to: f64) -> Self {
        let day = self.today + Duration::days(day);
        let hour = |hours: f64| When::At(moment(day, hours));
        (self.event.start, self.event.end) = (hour(from), hour(to));
        self.event.reminder = Some(10);
        self
    }

    fn days(mut self, first: NaiveDate, days: i64) -> Self {
        self.event.start = When::Day(first);
        self.event.end = When::Day(first + Duration::days(days));
        self.event.free = true;
        self
    }

    fn place(mut self, place: &str) -> Self {
        self.event.place = place.into();
        self
    }

    fn notes(mut self, notes: &str) -> Self {
        self.event.notes = notes.into();
        self
    }

    fn video(mut self, code: &str) -> Self {
        self.event.join = Some(format!("https://meet.google.com/{code}"));
        self
    }

    fn guests(mut self, guests: &[((&str, &str), Answer)]) -> Self {
        self.event.guests = guests
            .iter()
            .map(|(who, said)| guest(*who, *said))
            .collect();
        self
    }

    fn invited_by(mut self, organizer: (&str, &str), answer: Answer) -> Self {
        self.event.organizer = Some(guest(organizer, Answer::Yes));
        self.event.mine = false;
        self.event.can_change = false;
        self.event.answer = Some(answer);
        self
    }

    /// Of its guests, who may come or not.
    fn optional(mut self, who: (&str, &str)) -> Self {
        for guest in &mut self.event.guests {
            guest.optional |= guest.email == who.1;
        }
        self
    }

    fn color(mut self, color: u32) -> Self {
        self.event.color = Some(color);
        self
    }

    fn uid(mut self, uid: &str) -> Self {
        self.event.uid = uid.into();
        self
    }
}

/// How the sample's series repeat, and when each first is.
fn rules(now: DateTime<Local>) -> BTreeMap<String, (Repeat, When)> {
    let today = now.date_naive();
    let days = |days: &[u8]| Repeat::new(1, On::Weeks(days.iter().copied().collect()));
    let first = today - Duration::days(6);
    let weekly = days(&[first.weekday().num_days_from_monday() as u8]);
    let standup = (-8..)
        .map(|day| today + Duration::days(day))
        .find(|day| day.weekday().num_days_from_monday() < 5)
        .unwrap_or(today);
    [
        ("weekly", weekly, moment(first, 16.5)),
        ("standup", days(&[0, 1, 2, 3, 4]), moment(standup, 9.5)),
    ]
    .map(|(series, repeat, first)| (series.to_string(), (repeat, When::At(first))))
    .into()
}

fn events(now: DateTime<Local>) -> Vec<Event> {
    let today = now.date_naive();
    let sketch = |account: &str, calendar: &str, id: &str, title: &str| Sketch {
        event: Event {
            title: title.into(),
            ..blank(account, calendar, id)
        },
        today,
    };
    use Answer::{Maybe, Waiting, Yes};
    let mut sketches = vec![
        sketch(WORK, "team", "freeze", "Code freeze").days(today - Duration::days(1), 3),
        sketch(WORK, "mira", "jonah", "1:1 with Jonah")
            .at(-1, 11., 12.)
            .place("Google Meet")
            .guests(&[(JONAH, Yes)]),
        sketch(WORK, "mira", "pricing", "Pricing tiers, slide 14").at(-1, 14., 15.5),
        sketch(WORK, "mira", "launch", "Q4 launch review")
            .at(0, 11., 12.)
            .place("Studio A, https://northwind.example/map")
            .notes(LAUNCH_NOTES)
            .video("kpr-xwqt-maz")
            .invited_by(JONAH, Yes)
            .guests(&[(ANA, Yes), (ELENA, Waiting)]),
        sketch(HELLO, "studio", "lunch", "Lunch with Ana")
            .at(0, 13., 14.)
            .place("Kavarna Rog")
            .guests(&[(ANA, Yes)]),
        sketch(WORK, "launches", "embargo", "Press embargo call")
            .at(0, 16., 16.75)
            .video("prs-emb-rgo")
            .invited_by(ELENA, Yes)
            .guests(&[(JONAH, Yes)]),
        sketch(HOME, "personal", "luka", "Pick up Luka").at(0, 17.5, 18.),
        sketch(
            WORK,
            "launches",
            "onboarding",
            "Onboarding flow, last tweaks",
        )
        .at(1, 10., 11.5)
        .invited_by(ELENA, Yes)
        .guests(&[(TOM, Yes)]),
        sketch(HOME, "personal", "dentist", "Dentist")
            .at(1, 12., 13.)
            .place("Dr. Zupan"),
        sketch(WORK, "mira", "budget", "Budget sync")
            .at(1, 12.5, 13.)
            .place("Phone")
            .invited_by(DANIEL, Waiting),
        sketch(WORK, "mira", "contract", "Contract v3 sign-off")
            .at(1, 15., 16.)
            .guests(&[(DANIEL, Yes)])
            .color(COLORS[4].1),
        // The invitation the sample mail has (`data::SAMPLE_INVITE`).
        sketch(HELLO, "studio", "crit", "Design crit")
            .at(2, 14., 15.)
            .place("Studio B")
            .invited_by(ELENA, Waiting)
            .guests(&[(ANA, Yes), (JONAH, Waiting), (SOFIA, Yes), (TOM, Waiting)])
            .optional(TOM)
            .uid("design-crit-sample@nimbra.me"),
        sketch(WORK, "mira", "pricing-review", "Pricing review")
            .at(2, 14.5, 15.)
            .video("prc-rvw-nws")
            .invited_by(JONAH, Yes),
        sketch(WORK, "team", "drinks", "Team drinks")
            .at(2, 17., 19.)
            .place("Kavarna Rog")
            .invited_by(ELENA, Maybe)
            .guests(&[(JONAH, Yes), (ANA, Yes)]),
        sketch(HOME, "personal", "family", "Family lunch")
            .at(3, 12., 15.)
            .place("Mum’s"),
        sketch(HOME, "personal", "skating", "Skating with Luka").at(4, 10., 12.),
        sketch(WORK, "mira", "plan", "Plan 2027")
            .at(6, 11., 12.)
            .guests(&[(JONAH, Yes)]),
        // Far from today: only a search finds these.
        sketch(HOME, "personal", "dentist-before", "Dentist")
            .at(-167, 9., 9.5)
            .place("Dr. Zupan"),
        sketch(WORK, "mira", "offsite", "Studio offsite with Ana")
            .at(-251, 10., 17.)
            .place("Bled")
            .guests(&[(ANA, Yes), (JONAH, Yes)]),
        sketch(
            HELLO,
            "studio",
            "exhibition",
            "Exhibition opening, Ana’s prints",
        )
        .at(143, 18., 20.)
        .place("Galerija Kapelica"),
    ];
    for day in (-8..=15).filter(|day| {
        !matches!(
            (today + Duration::days(*day)).weekday(),
            chrono::Weekday::Sat | chrono::Weekday::Sun
        )
    }) {
        let mut standup = sketch(WORK, "team", &format!("standup-{day}"), "Standup")
            .at(day, 9.5, 10.)
            .video("std-nrth-wnd")
            .invited_by(JONAH, Yes)
            .guests(&[(ANA, Yes), (ELENA, Yes)])
            .uid("standup@sample.nimbra.me");
        standup.event.series = Some("standup".into());
        standup.event.original = Some(standup.event.start);
        sketches.push(standup);
    }
    // The user's own that repeats: one of its times was moved by itself.
    for day in [-6, 1, 8, 15] {
        let mut weekly = sketch(WORK, "mira", &format!("weekly-{day}"), "Weekly with Jonah")
            .at(day, 16.5, 17.25)
            .guests(&[(JONAH, Yes)])
            .uid("weekly@sample.nimbra.me");
        weekly.event.series = Some("weekly".into());
        weekly.event.original = Some(weekly.event.start);
        if day == 8 {
            weekly = weekly.at(9, 10., 10.75);
        }
        sketches.push(weekly);
    }
    let year = today.year();
    for (id, month, day, name) in [
        ("christmas", 12, 25, "Christmas Day"),
        ("unity", 12, 26, "Independence and Unity Day"),
        ("new-year", 1, 1, "New Year’s Day"),
    ] {
        for year in [year, year + 1] {
            if let Some(date) = NaiveDate::from_ymd_opt(year, month, day) {
                let id = format!("{id}-{year}");
                sketches.push(sketch(HOME, "si#holiday@sample", &id, name).days(date, 1));
            }
        }
    }
    sketches.into_iter().map(|sketch| sketch.event).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_done_to_the_sample_stays_in_it() {
        let now = Local.with_ymd_and_hms(2026, 12, 22, 10, 24, 0).unwrap();
        let sample = Sample::new(HELLO, now);
        assert_eq!(sample.calendars().unwrap().len(), 1);
        let (from, to) = (now.to_utc(), now.to_utc() + Duration::days(30));
        let events = sample.events("studio", from, to).unwrap();
        let crit = events.iter().find(|event| event.id == "crit").unwrap();
        // The sample mail's invitation.
        assert_eq!(crit.uid, "design-crit-sample@nimbra.me");
        assert_eq!(crit.answer, Some(Answer::Waiting));
        sample.answer(crit, Answer::Yes, Times::This).unwrap();
        let events = sample.events("studio", from, to).unwrap();
        assert!(
            events
                .iter()
                .any(|e| e.id == crit.id && e.answer == Some(Answer::Yes))
        );
        // Someone else's meeting is not the user's to move, their own reminder is theirs.
        let mut draft = Draft::of(crit);
        draft.reminder = Some(30);
        assert!(sample.update(crit, &draft, Times::This).is_ok());
        draft.end = When::At(to);
        assert!(sample.update(crit, &draft, Times::This).is_err());
        let made = sample.create("studio", &Draft::of(crit)).unwrap();
        assert!(made.mine && made.id != crit.id);
        sample.delete(&made, Times::This).unwrap();
        assert_eq!(
            sample.events("studio", from, to).unwrap().len(),
            events.len()
        );
    }

    #[test]
    fn a_repeating_meeting_is_answered_once_or_every_time() {
        let now = Local.with_ymd_and_hms(2026, 12, 22, 10, 24, 0).unwrap();
        let sample = Sample::new(WORK, now);
        let (from, to) = (now.to_utc(), now.to_utc() + Duration::days(7));
        let answers = || {
            let mut events = sample.events("team", from, to).unwrap();
            events.retain(|event| event.series.is_some());
            let said: Vec<_> = events.iter().map(|event| event.answer).collect();
            (events[0].clone(), said)
        };
        let (first, said) = answers();
        assert!(said.iter().all(|answer| *answer == Some(Answer::Yes)));
        sample.answer(&first, Answer::No, Times::This).unwrap();
        let no = |said: Vec<_>| said.iter().filter(|a| **a == Some(Answer::No)).count();
        assert_eq!(no(answers().1), 1);
        sample.answer(&first, Answer::No, Times::All).unwrap();
        let said = answers().1;
        assert_eq!(no(said.clone()), said.len());
    }
}
