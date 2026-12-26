//! The calendar as assistants reach it (`crate::mcp::calendar`), away from the main thread.
//!
//! `Desk` is what the app knows, handed over at once. `Desk::open` keeps the calendars the
//! user allowed and nothing of the others: neither their events nor their names go further.
//! What is missing of the months asked for is read at their providers. A change is only
//! prepared here (`Asking`): the user is shown it whole, and it is done by the same paths as
//! their own (`assistant_sheet`).
//!
//! The errors are in English, as all that assistants are told.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};

use nimbra_core::calendar::anew::planned;
use nimbra_core::calendar::busy::Seen;
use nimbra_core::calendar::moving::{self, Stays};
use nimbra_core::calendar::repeat::{Ends, On, Repeat};
use nimbra_core::calendar::search::{Asked as SearchAsked, Limits, Words, search};
use nimbra_core::calendar::{
    Account, Answer, Changed, Draft, Gone, Guest, Repeats, Service, Times, When, kept, midnight,
    series,
};
use nimbra_core::store::Store;

use super::book::Stretch;
use super::changes::Change;
use super::search::{Hit, results};
use super::*;
use crate::mcp::access::{Access, CalendarLevel};

pub use super::prefs::key_of;

/// How old what the app read may be before it is read again for an assistant.
const FRESH: std::time::Duration = std::time::Duration::from_secs(5 * 60);
/// Months read side by side.
const AT_ONCE: usize = 3;
/// What an assistant is told of a calendar that is off, as of one that does not exist.
pub const NO_CALENDAR: &str =
    "no calendar with that id that assistants may use (list_calendars names them)";
/// And when its level is lower than what is asked for.
pub const NOT_ALLOWED: &str = "this calendar doesn't allow this: the user can change it in Nimbra › Settings › Assistants MCP";
/// And of one that is not the user's to change.
const NOT_THEIRS: &str =
    "the user cannot change this event: it is someone else's, or its calendar is read-only";
/// And of an event that is not there.
const NO_EVENT: &str = "no event with that id in this calendar (list_events and search_events name them; a moved event has a new id)";

/// What the app knows of the calendars, for one call of an assistant's.
pub struct Desk {
    pub accounts: Vec<Account>,
    pub providers: HashMap<String, Arc<dyn Provider>>,
    pub(super) prefs: CalendarPrefs,
    pub agendas: BTreeMap<String, Agenda>,
    /// The months read of each account a moment ago.
    pub fresh: HashSet<(String, Month)>,
    /// What the user did that is not told yet.
    pub(super) changes: Vec<Change>,
    pub store: Option<Arc<Store>>,
    pub now: DateTime<Local>,
    /// The user's own addresses, in lower case.
    pub mine: Vec<String>,
}

/// A calendar the user allowed.
#[derive(Clone)]
pub struct Allowed {
    /// What an assistant names it by.
    pub id: String,
    pub calendar: Calendar,
    pub name: String,
    pub email: String,
    /// Its account as the user knows it, told apart from another at the same address.
    pub(super) label: String,
    pub service: Service,
    pub level: CalendarLevel,
}

/// Time taken in a calendar, and nothing of what takes it.
#[derive(Clone, Debug, PartialEq)]
pub struct Taken {
    pub calendar: String,
    pub start: When,
    pub end: When,
}

/// The calendars that could not be read as they are now, by their ids.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Unread {
    /// Known as they were some time ago.
    pub old: Vec<String>,
    /// Not known at all for some of what was asked.
    pub missing: Vec<String>,
}

/// The calendars allowed, and what was read of them.
pub struct Open {
    desk: Desk,
    pub calendars: Vec<Allowed>,
    /// The addresses of the accounts that could not be asked which calendars they have.
    pub unlisted: Vec<String>,
    /// The user has calendars that assistants may not use.
    pub leaves_out: bool,
    /// How many times a provider was asked for something.
    pub requests: usize,
    /// Whose time is never asked for as a guest's: the user's own addresses, and the calendars
    /// known here that are off. Their provider would say when they are busy all the same.
    closed: HashSet<String>,
    book: Book,
}

/// An address as its provider knows it: written another way, it is still the same person's.
fn same_address(email: &str) -> String {
    let email = email.trim().to_lowercase();
    let Some((name, at)) = email.rsplit_once('@') else {
        return email;
    };
    let name = name.split('+').next().unwrap_or(name);
    match at {
        "gmail.com" | "googlemail.com" => format!("{}@gmail.com", name.replace('.', "")),
        _ => format!("{name}@{at}"),
    }
}

/// What an assistant asks to do to an event, once the user said yes.
#[derive(Clone)]
pub struct Asking {
    /// The calendar it is done in, its name and its account's address, as the user knows them.
    pub(super) calendar: Calendar,
    pub(super) calendar_name: String,
    pub(super) email: String,
    pub(super) account_label: String,
    pub(super) change: Change,
    /// The other calendar it goes to.
    pub(super) to: Option<Allowed>,
    /// The times of its series that were changed one by one: `None` when nobody knows.
    pub(super) alone: Option<Vec<When>>,
}

impl Asking {
    /// The calendar it is in once it is done.
    pub(super) fn is_in(&self) -> &Calendar {
        self.to.as_ref().map_or(&self.calendar, |to| &to.calendar)
    }

    pub fn email(&self) -> &str {
        &self.email
    }

    /// What the activity says of it: which calendar and when, how many guests, and never a
    /// word of the event.
    pub fn logged(&self) -> String {
        let (start, guests) = match &self.change {
            Change::Create { draft, .. }
            | Change::Update { draft, .. }
            | Change::Move { draft, .. } => (draft.start, draft.guests.len()),
            Change::Delete { event, .. } | Change::Answer { event, .. } => {
                (event.start, event.guests.len())
            }
            _ => return self.calendar_name.clone(),
        };
        let day = start.moment().format("%Y-%m-%d");
        let times = match self.change.about() {
            Some((event, times)) if event.series.is_some() => format!(", {}", times_word(times)),
            _ => String::new(),
        };
        let to = match &self.to {
            Some(to) => format!(" → {}", to.name),
            None => String::new(),
        };
        format!("{}{to}, {day}{times}, guests: {guests}", self.calendar_name)
    }
}

/// An assistant's request, for the user to answer in Nimbra. The answer is what the assistant
/// is told: what happens now, or why nothing does. Dropped unanswered: the user said no.
pub struct EventAsked {
    pub client: String,
    pub asking: Asking,
    pub answer: futures::channel::oneshot::Sender<Result<String, String>>,
}

/// What an assistant wants different in an event. What is `None` stays.
#[derive(Default)]
pub struct Edits {
    /// The id of another calendar it goes to.
    pub to: Option<String>,
    pub repeat: Option<OtherRepeat>,
    pub title: Option<String>,
    pub start: Option<When>,
    pub end: Option<When>,
    pub place: Option<String>,
    pub notes: Option<String>,
    pub invite: Vec<Guest>,
    /// Addresses.
    pub uninvite: Vec<String>,
    /// `Some(None)` for none at all.
    pub reminder: Option<Option<u32>>,
}

/// Another way to repeat, in an event that is there.
pub enum OtherRepeat {
    /// This one is the last.
    Stop,
    /// As it does, until then.
    Ends(Ends),
    /// Another rule whole, for an event on that day.
    Rule(RuleOn),
}

pub type RuleOn = Box<dyn FnOnce(NaiveDate) -> Result<Repeat, String> + Send>;

/// A new event, as an assistant wrote it.
pub struct New {
    pub title: String,
    pub start: When,
    pub end: When,
    pub place: String,
    pub notes: String,
    pub guests: Vec<Guest>,
    pub repeat: Option<Repeat>,
    /// `None` for the calendar's usual one.
    pub reminder: Option<Option<u32>>,
    pub video: bool,
}

pub fn times_word(times: Times) -> &'static str {
    match times {
        Times::This => "this",
        Times::Following => "following",
        Times::All => "all",
    }
}

/// An event's id for an assistant: its provider's, with the day it is on, which says where to
/// look for it.
pub fn id_of(event: &Event) -> String {
    format!("{}/{}", event.start.moment().format("%Y-%m-%d"), event.id)
}

fn parts_of(id: &str) -> Option<(NaiveDate, &str)> {
    let (day, id) = id.split_once('/')?;
    Some((day.parse().ok()?, id))
}

/// Whether the two are one event with the same said of it: what its guests answered since does
/// not make it another.
pub(super) fn is_as_seen(seen: &Event, now: &Event) -> bool {
    let bare = |event: &Event| {
        let mut event = event.clone();
        for guest in event.guests.iter_mut().chain(&mut event.organizer) {
            (guest.answer, guest.unreached) = (Answer::Waiting, false);
        }
        event.guests.sort_by(|a, b| a.email.cmp(&b.email));
        event.changed_alone = false;
        event
    };
    bare(seen) == bare(now)
}

/// Stretches in order, those that touch made one.
fn joined(mut hours: Vec<Stretch>) -> Vec<Stretch> {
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

impl Desk {
    /// Keeps the calendars that `access` allows. Blocking (network) for an account whose
    /// calendars are not known yet; one with none allowed is left alone.
    pub fn open(mut self, access: &Access) -> Open {
        let is_some_allowed = |account: &Account| {
            let of_account = key_of(&account.id, "");
            let mut allowed = access.calendars.iter();
            allowed.any(|(key, level)| key.starts_with(&of_account) && *level > CalendarLevel::Off)
        };
        let (mut calendars, mut unlisted) = (Vec::new(), Vec::new());
        let mut leaves_out = false;
        let mut closed: HashSet<String> = self.mine.iter().map(|m| same_address(m)).collect();
        for account in &self.accounts {
            closed.insert(same_address(&account.email));
            closed.extend(account.identity.as_deref().map(same_address));
        }
        let is_off = |calendar: &&Calendar| {
            let id = key_of(&calendar.account, &calendar.id);
            access.calendar_level(&id) == CalendarLevel::Off
        };
        let known = self.agendas.values().flat_map(|agenda| &agenda.calendars);
        closed.extend(known.filter(is_off).map(|c| same_address(&c.id)));
        for account in self.accounts.clone() {
            if !is_some_allowed(&account) {
                leaves_out = true;
                self.agendas.remove(&account.id);
                continue;
            }
            let known = self.agendas.get(&account.id);
            let mut listed = known.map(|a| a.calendars.clone()).unwrap_or_default();
            if listed.is_empty() {
                match self.provider(&account).and_then(|p| p.calendars()) {
                    Ok(calendars) => listed = calendars,
                    Err(error) => {
                        eprintln!("nimbra: assistants: calendar: {error:#}");
                        unlisted.push(account.email.clone());
                    }
                }
            }
            closed.extend(listed.iter().filter(is_off).map(|c| same_address(&c.id)));
            let label = self.prefs.account_label_anywhere(&account);
            for calendar in &listed {
                let id = key_of(&calendar.account, &calendar.id);
                let level = access.calendar_level(&id);
                if level == CalendarLevel::Off {
                    leaves_out |= calendar.own;
                    continue;
                }
                calendars.push(Allowed {
                    id,
                    name: self.prefs.calendar_name(calendar).to_string(),
                    calendar: calendar.clone(),
                    email: account.email.clone(),
                    label: label.clone(),
                    service: account.service,
                    level,
                });
            }
            self.agendas.entry(account.id).or_default().calendars = listed;
        }
        let mut open = Open {
            desk: self,
            calendars,
            unlisted,
            leaves_out,
            requests: 0,
            closed,
            book: Book::default(),
        };
        open.rebuild();
        open
    }

    fn provider(&mut self, account: &Account) -> anyhow::Result<Arc<dyn Provider>> {
        if let Some(provider) = self.providers.get(&account.id) {
            return Ok(provider.clone());
        }
        let provider = sync::connect(account)?;
        self.providers.insert(account.id.clone(), provider.clone());
        Ok(provider)
    }
}

impl Open {
    pub fn now(&self) -> DateTime<Local> {
        self.desk.now
    }

    /// The calendar an assistant names, when it allows `needed`. One that is off is as one
    /// that does not exist.
    pub fn calendar(&self, id: &str, needed: CalendarLevel) -> Result<&Allowed, String> {
        let known = self
            .calendars
            .iter()
            .find(|allowed| allowed.id == id.trim());
        match known {
            Some(allowed) if allowed.level >= needed => Ok(allowed),
            Some(_) => Err(NOT_ALLOWED.into()),
            None => Err(NO_CALENDAR.into()),
        }
    }

    pub fn allowed_of(&self, event: &Event) -> Option<&Allowed> {
        let id = key_of(&event.account, &event.calendar);
        self.calendars.iter().find(|allowed| allowed.id == id)
    }

    fn account(&self, id: &str) -> Option<Account> {
        let mut accounts = self.desk.accounts.iter();
        accounts.find(|account| account.id == id).cloned()
    }

    fn provider(&mut self, account: &str) -> Result<Arc<dyn Provider>, String> {
        let account = self.account(account).ok_or(NO_CALENDAR)?;
        self.desk
            .provider(&account)
            .map_err(|error| error.to_string())
    }

    /// What is on the calendars allowed: as the app shows it, with what the user did since.
    fn rebuild(&mut self) {
        let mut agendas = self.desk.agendas.clone();
        // What comes from a calendar that may not be read is there once it has left it: until
        // then it can still go back, and is that one's.
        let changes = self.desk.changes.iter().filter(|change| match change {
            Change::Move { event, .. } => {
                let from = self.allowed_of(event);
                from.is_some_and(|from| from.level >= CalendarLevel::Read)
            }
            _ => true,
        });
        sync::show_done(&self.desk.prefs, changes, &mut agendas);
        let accounts = self.desk.accounts.iter();
        let mut book = Book::of(accounts.filter_map(|account| agendas.get(&account.id)));
        let allowed: HashSet<&str> = self.calendars.iter().map(|a| a.id.as_str()).collect();
        let is_allowed =
            |account: &str, calendar: &str| allowed.contains(key_of(account, calendar).as_str());
        book.calendars.retain(|c| is_allowed(&c.account, &c.id));
        book.events.retain(|e| is_allowed(&e.account, &e.calendar));
        self.book = book;
    }

    /// Reads what is missing, or was read some time ago, of the calendars allowed between two
    /// days, the last one in: of all of them, or of `only` this one. Blocking (network).
    pub fn read(&mut self, only: Option<&str>, from: NaiveDate, to: NaiveDate) -> Unread {
        let months = Month::between(from, to);
        let mut work = Vec::new();
        let mut unread = Unread::default();
        for allowed in &self.calendars {
            if only.is_some_and(|only| only != allowed.id) {
                continue;
            }
            let calendar = &allowed.calendar;
            let agenda = self.desk.agendas.get(&calendar.account);
            for month in &months {
                let of = (*month, calendar.id.clone());
                let is_fresh = agenda.is_some_and(|agenda| agenda.read.contains(&of))
                    && (self.desk.fresh).contains(&(calendar.account.clone(), *month));
                if !is_fresh {
                    work.push((allowed.id.clone(), calendar.clone(), *month));
                }
            }
        }
        let accounts: BTreeSet<String> = work.iter().map(|(_, c, _)| c.account.clone()).collect();
        let mut providers = HashMap::new();
        for id in accounts {
            match self.provider(&id) {
                Ok(provider) => drop(providers.insert(id, provider)),
                Err(error) => eprintln!("nimbra: assistants: calendar: {error}"),
            }
        }
        self.requests += work.len();
        let next = AtomicUsize::new(0);
        let answers = Mutex::new(Vec::new());
        std::thread::scope(|scope| {
            for _ in 0..AT_ONCE.min(work.len()) {
                scope.spawn(|| {
                    while let Some((_, calendar, month)) =
                        work.get(next.fetch_add(1, Ordering::Relaxed))
                    {
                        let start = |month: Month| midnight(month.first_day()).to_utc();
                        let read = providers.get(&calendar.account).map(|provider| {
                            provider.events(&calendar.id, start(*month), start(month.next()))
                        });
                        let mut answers = answers.lock().unwrap_or_else(PoisonError::into_inner);
                        answers.push((calendar, *month, read));
                    }
                });
            }
        });
        let answers = answers.into_inner().unwrap_or_else(PoisonError::into_inner);
        for (calendar, month, read) in answers {
            let agenda = self
                .desk
                .agendas
                .entry(calendar.account.clone())
                .or_default();
            let of = (month, calendar.id.clone());
            match read {
                Some(Ok(events)) => {
                    let kept = agenda.months.entry(month).or_default();
                    kept.retain(|event| event.calendar != calendar.id);
                    kept.extend(events);
                    agenda.read.insert(of);
                }
                failed => {
                    if let Some(Err(error)) = failed {
                        eprintln!("nimbra: assistants: calendar: {error:#}");
                    }
                    let id = key_of(&calendar.account, &calendar.id);
                    let list = match agenda.read.contains(&of) {
                        true => &mut unread.old,
                        false => &mut unread.missing,
                    };
                    if !list.contains(&id) {
                        list.push(id);
                    }
                }
            }
        }
        self.rebuild();
        unread
    }

    /// `with` a view that shows the calendars that may be read, or `only` one of them.
    fn viewed<T>(&self, only: Option<&str>, with: impl FnOnce(&Book, &View) -> T) -> T {
        let shown = self.calendars.iter().map(|allowed| {
            let is_asked = only.is_none_or(|only| only == allowed.id);
            (
                allowed.id.clone(),
                is_asked && allowed.level >= CalendarLevel::Read,
            )
        });
        let prefs = CalendarPrefs {
            shown: [(ALL_SPACES.to_string(), shown.collect())].into(),
            ..CalendarPrefs::default()
        };
        let view = View {
            prefs: &prefs,
            id: ALL_SPACES,
            spaces: &HashMap::new(),
        };
        with(&self.book, &view)
    }

    /// The events between two moments in the calendars that may be read, each meeting once.
    pub fn events(
        &self,
        only: Option<&str>,
        from: DateTime<Local>,
        to: DateTime<Local>,
    ) -> Vec<Event> {
        self.viewed(only, |book, view| {
            let mut events: Vec<Event> = book.shown(view, from, to).into_iter().cloned().collect();
            // The same order whenever it is asked, for the pages to follow each other.
            events.sort_by_cached_key(|event| {
                let key = key_of(&event.account, &event.calendar);
                (event.start.moment(), key, event.id.clone())
            });
            events
        })
    }

    /// The time taken between two moments in each calendar that only says when it is busy. An
    /// invitation still waiting is not said, as in the app.
    pub fn taken(
        &self,
        only: Option<&str>,
        from: DateTime<Local>,
        to: DateTime<Local>,
    ) -> Vec<Taken> {
        let mut taken = Vec::new();
        for allowed in &self.calendars {
            if allowed.level != CalendarLevel::Busy || only.is_some_and(|only| only != allowed.id) {
                continue;
            }
            let events = self.book.events.iter().filter(|event| {
                let is_there = event.calendar == allowed.calendar.id
                    && event.account == allowed.calendar.account;
                is_there
                    && event.busy()
                    && event.answer != Some(Answer::Waiting)
                    && event.within(from, to)
            });
            let (days, hours): (Vec<&Event>, Vec<&Event>) =
                events.partition(|event| event.start.is_day());
            let stretch = |event: &&Event| (event.start.moment(), event.end.moment());
            let day = |at: DateTime<Local>| When::Day(at.date_naive());
            let hour = |at: DateTime<Local>| When::At(at.to_utc());
            let of = |(start, end)| Taken {
                calendar: allowed.id.clone(),
                start,
                end,
            };
            let days = joined(days.iter().map(stretch).collect());
            let hours = joined(hours.iter().map(stretch).collect());
            taken.extend(days.into_iter().map(|(a, b)| of((day(a), day(b)))));
            taken.extend(hours.into_iter().map(|(a, b)| of((hour(a), hour(b)))));
        }
        taken.sort_by_key(|taken| taken.start.moment());
        taken
    }

    /// When the user is taken between two moments, in all of their own calendars allowed, and
    /// the days they do not work.
    pub fn own_time(&self, from: DateTime<Local>, to: DateTime<Local>) -> Vec<Stretch> {
        let taken = self.book.taken().filter(|event| event.within(from, to));
        joined(taken.map(|e| (e.start.moment(), e.end.moment())).collect())
    }

    pub fn is_day_off(&self, day: NaiveDate) -> bool {
        self.book.is_day_off(day)
    }

    /// When `guests` are busy, as the provider of `calendar` says it, in their order. Blocking
    /// (network).
    pub fn guests_time(
        &mut self,
        calendar: &str,
        guests: &[String],
        (from, to): Stretch,
    ) -> Result<Vec<Seen>, String> {
        let account = self.calendar(calendar, CalendarLevel::Read)?;
        let account = account.calendar.account.clone();
        let is_asked = |guest: &str| !self.closed.contains(&same_address(guest));
        let asks: Vec<bool> = guests.iter().map(|guest| is_asked(guest)).collect();
        let asked = guests.iter().zip(&asks).filter(|(_, asks)| **asks);
        let asked: Vec<String> = asked.map(|(guest, _)| guest.clone()).collect();
        if asked.is_empty() {
            return Ok(vec![Seen::Unread; guests.len()]);
        }
        // Some providers are asked for each.
        self.requests += asked.len();
        let provider = self.provider(&account)?;
        let seen = provider
            .busy(&asked, from.to_utc(), to.to_utc())
            .unwrap_or_else(|error| {
                eprintln!("nimbra: assistants: calendar: {error:#}");
                Vec::new()
            });
        let mut seen = seen.into_iter();
        // What was not said, or not asked, is not known.
        let said = asks.into_iter().map(|is_asked| match is_asked {
            true => seen.next().unwrap_or(Seen::Unread),
            false => Seen::Unread,
        });
        Ok(said.collect())
    }

    /// Finds events by their words, as the calendar's own search does: in what is kept here
    /// and at the providers. With what was not searched, by provider. Blocking (network).
    pub fn search(
        &mut self,
        only: Option<&str>,
        words: &Words,
    ) -> (Vec<Hit>, Vec<(Service, Option<Limits>)>) {
        let now = self.desk.now;
        let mut events: Vec<Event> = self.book.events.clone();
        let mut limits = Vec::new();
        let holds = |agendas: &BTreeMap<String, Agenda>, event: &Event| {
            let month = Month::of(event.start.moment().date_naive());
            let agenda = agendas.get(&event.account);
            agenda.is_some_and(|agenda| agenda.read.contains(&(month, event.calendar.clone())))
        };
        for account in self.desk.accounts.clone() {
            let calendars: Vec<String> = self
                .calendars
                .iter()
                .filter(|a| a.calendar.account == account.id && a.level >= CalendarLevel::Read)
                .filter(|allowed| only.is_none_or(|only| only == allowed.id))
                .map(|allowed| allowed.calendar.id.clone())
                .collect();
            if calendars.is_empty() {
                continue;
            }
            self.requests += calendars.len();
            let mut elsewhere = Vec::new();
            if let Some(store) = &self.desk.store {
                elsewhere.extend(kept::load_all(store, &account).events());
            }
            match self.desk.provider(&account) {
                Ok(provider) => {
                    let asked = SearchAsked {
                        words,
                        now: now.to_utc(),
                        wanted: &|| true,
                    };
                    let (found, failed) = search(account.service, &*provider, &calendars, &asked);
                    elsewhere.extend(found.events);
                    limits.push((account.service, Some(found.limits)));
                    if failed.is_some() {
                        limits.push((account.service, None));
                    }
                }
                Err(_) => limits.push((account.service, None)),
            }
            // For the months held here, what is here alone says what there is.
            elsewhere.retain(|event| !holds(&self.desk.agendas, event));
            events.extend(elsewhere);
        }
        events.retain(|event| words.find(event));
        let hits = self.viewed(only, |book, view| results(book, view, events, now));
        (hits, limits)
    }

    /// The event of an id given before. Blocking (network) when its month is not here.
    pub fn event(&mut self, calendar: &str, id: &str) -> Result<Event, String> {
        let (day, own) = parts_of(id.trim()).ok_or(NO_EVENT)?;
        let unread = self.read(Some(calendar), day, day);
        let allowed = self.calendar(calendar, CalendarLevel::Read)?;
        let key = EventKey {
            account: allowed.calendar.account.clone(),
            calendar: allowed.calendar.id.clone(),
            id: own.to_string(),
        };
        match self.book.find(&key) {
            Some(event) => Ok(event.clone()),
            None if !unread.missing.is_empty() => {
                Err("that calendar could not be read right now: try again in a moment".into())
            }
            None => Err(NO_EVENT.into()),
        }
    }

    /// Whether the user can change `event`, and answer it, from Nimbra.
    pub fn can(&self, event: &Event) -> (bool, bool) {
        let Some(allowed) = self.allowed_of(event) else {
            return (false, false);
        };
        let calendar = &allowed.calendar;
        let is_invitation = event.answer.is_some() && !event.mine && calendar.own;
        let is_over = event.end.moment() <= self.desk.now;
        (
            event.editable(calendar),
            is_invitation && calendar.answers && !is_over,
        )
    }

    fn asking(&self, allowed: &Allowed, change: Change, alone: Option<Vec<When>>) -> Asking {
        Asking {
            calendar: allowed.calendar.clone(),
            calendar_name: allowed.name.clone(),
            email: allowed.email.clone(),
            account_label: allowed.label.clone(),
            change,
            to: None,
            alone,
        }
    }

    fn invitable(&self, allowed: &Allowed, guests: &[Guest]) -> Result<(), String> {
        if guests.is_empty() {
            return Ok(());
        }
        if !allowed.calendar.invites {
            return Err(
                "guests cannot be invited from this calendar: its server does not write to them"
                    .into(),
            );
        }
        let is_mine = |guest: &Guest| self.desk.mine.contains(&guest.email.to_lowercase());
        match guests.iter().any(is_mine) {
            true => Err("the user is on their own event already: leave their address out".into()),
            false => Ok(()),
        }
    }

    /// A new event, for the user to be asked about.
    pub fn add(&self, calendar: &str, new: New) -> Result<Asking, String> {
        let allowed = self.calendar(calendar, CalendarLevel::Change)?;
        if !allowed.calendar.writable {
            return Err("this calendar takes no events: the user can only read it".into());
        }
        self.invitable(allowed, &new.guests)?;
        if new.video && !allowed.calendar.video {
            return Err("this calendar cannot make a video link".into());
        }
        let (mut start, mut end) = (new.start, new.end);
        if let Some(repeat) = &new.repeat {
            (start, end) = on_its_first((start, end), repeat, allowed.service)?;
        }
        let reminder = new.reminder.unwrap_or_else(|| {
            remind::Chosen::default().of(start.is_day(), None, allowed.calendar.reminds)
        });
        let draft = Draft {
            key: Draft::new_key(),
            title: new.title,
            start,
            end,
            place: new.place,
            notes: new.notes,
            guests: new.guests,
            repeat: new.repeat,
            was: None,
            reminder,
            color: None,
            free: false,
            marked_private: false,
            video: new.video,
            agreed: 0,
        };
        let change = Change::Create {
            account: allowed.calendar.account.clone(),
            calendar: allowed.calendar.id.clone(),
            draft,
        };
        Ok(self.asking(allowed, change, None))
    }

    /// Which times are meant, when the event has several: said, and one of those `offered`.
    fn times(event: &Event, times: Option<Times>, offered: &[Times]) -> Result<Times, String> {
        if event.series.is_none() {
            return Ok(Times::This);
        }
        match times {
            Some(times) if offered.contains(&times) => Ok(times),
            _ => {
                let words: Vec<_> = offered.iter().map(|times| times_word(*times)).collect();
                Err(format!(
                    "this event repeats, so say which of its times you mean (times: this one, this and the following, or all). Here it can be: {}",
                    words.join(", ")
                ))
            }
        }
    }

    /// Other values in an event that is there. Blocking (network).
    pub fn change(
        &mut self,
        calendar: &str,
        id: &str,
        times: Option<Times>,
        edits: Edits,
    ) -> Result<Asking, String> {
        let allowed = self.calendar(calendar, CalendarLevel::Change)?.clone();
        let to = match edits.to.as_deref().map(str::trim) {
            Some(to) if to != calendar => Some(self.calendar(to, CalendarLevel::Change)?.clone()),
            _ => None,
        };
        if to.as_ref().is_some_and(|to| !to.calendar.writable) {
            return Err("the other calendar takes no events: the user can only read it".into());
        }
        if to.is_some() && edits.repeat.is_some() {
            return Err("an event goes to another calendar as it repeats: ask for one, then for the other once it is done".into());
        }
        let event = self.event(calendar, id)?;
        self.is_settled(&event)?;
        let mut draft = Draft::of(&event);
        draft.title = edits.title.unwrap_or(draft.title);
        draft.place = edits.place.unwrap_or(draft.place);
        draft.reminder = edits.reminder.unwrap_or(draft.reminder);
        (draft.start, draft.end) = moved(&event, edits.start, edits.end)?;
        let known = |guests: &[Guest], email: &str| {
            let mut guests = guests.iter();
            guests.any(|guest| guest.email.trim().eq_ignore_ascii_case(email.trim()))
        };
        if let Some(gone) = (edits.uninvite.iter()).find(|email| !known(&event.guests, email)) {
            return Err(format!("{gone} is not a guest of this event"));
        }
        let mut invited = edits.invite;
        invited.retain(|guest| !known(&event.guests, &guest.email));
        self.invitable(to.as_ref().unwrap_or(&allowed), &invited)?;
        let is_kept = |guest: &Guest| {
            let mut gone = edits.uninvite.iter();
            !gone.any(|email| email.trim().eq_ignore_ascii_case(guest.email.trim()))
        };
        draft.guests.retain(is_kept);
        draft.guests.extend(invited);
        if let Some(notes) = edits.notes.filter(|notes| *notes != event.notes) {
            let provider = self.provider(&event.account)?;
            if !event.notes.is_empty() && !matches!(provider.notes_are_text(&event), Ok(true)) {
                return Err(
                    "this event's description has links or styles that would be lost: the user can change it at its provider".into(),
                );
            }
            draft.notes = notes;
        }
        if let Some(repeat) = edits.repeat {
            self.repeat_anew(allowed.service, &event, &mut draft, repeat)?;
        }
        if to.is_none() && draft == Draft::of(&event) {
            return Err("nothing in that is different from the event as it is".into());
        }
        let is_editable = event.editable(&allowed.calendar);
        let is_reminder = draft
            == Draft {
                reminder: draft.reminder,
                ..Draft::of(&event)
            };
        let can_remind = to.is_none()
            && is_reminder
            && event.remindable(&allowed.calendar)
            && event.start.moment() > self.now();
        if !is_editable && !can_remind {
            return Err(NOT_THEIRS.into());
        }
        if let Some(to) = to {
            return self.elsewhere(&allowed, to, event, times, draft);
        }
        let offered = series::choices(allowed.service, &event, Some(&draft));
        let times = Self::times(&event, times, offered)?;
        if times != Times::This {
            let is_moved = (draft.start, draft.end) != (event.start, event.end);
            if draft.start.is_day() != event.start.is_day() {
                return Err(
                    "a whole series cannot go between hours and whole days: change one time of it"
                        .into(),
                );
            }
            if is_moved && event.original.is_some_and(|at| at != event.start) {
                return Err("this time was moved by itself: to move the whole series, start from another of its times".into());
            }
        }
        let is_unknown =
            draft.repeat.is_some() && planned(&event, &draft, times, allowed.service).is_none();
        if is_unknown {
            return Err("how it would repeat then is not certain: start from another of its times, or give the whole rule in repeat".into());
        }
        let alone = match series::lost(None, &event, &draft, times) {
            Some(_) => None,
            None => {
                let provider = self.provider(&event.account)?;
                provider.changed_alone(&event).unwrap_or_default()
            }
        };
        let change = Change::Update {
            event: Box::new(event),
            draft,
            times,
        };
        Ok(self.asking(&allowed, change, alone))
    }

    /// How `event` repeats, for one whose repeat the user can change. `None` when it could not
    /// be read. Blocking (network).
    pub fn repeats(&mut self, event: &Event) -> Option<Repeats> {
        if event.series.is_none() {
            return Some(Repeats::Once);
        }
        if !event.mine || event.original.is_none() {
            return None;
        }
        self.requests += 1;
        let read = self.provider(&event.account).ok()?.repeats(event);
        match read {
            Ok(repeats @ Repeats::Series(_)) => Some(repeats),
            Ok(Repeats::Once) => None,
            Err(error) => {
                eprintln!("nimbra: assistants: calendar: {error:#}");
                None
            }
        }
    }

    /// Writes another way to repeat in `draft`, as the form does: on the first day it is on.
    /// Blocking (network).
    fn repeat_anew(
        &mut self,
        service: Service,
        event: &Event,
        draft: &mut Draft,
        asked: OtherRepeat,
    ) -> Result<(), String> {
        if !event.mine {
            return Err(NOT_THEIRS.into());
        }
        let was = self
            .repeats(event)
            .ok_or("how this event repeats could not be read right now: try again in a moment")?;
        let day = |when: When| when.moment().date_naive();
        let in_rule = day(event.original.unwrap_or(event.start));
        // One moved by itself says nothing of the others' day.
        let is_moved_alone = event.original.is_some_and(|at| at != event.start);
        let on = match is_moved_alone {
            true => in_rule,
            false => day(draft.start),
        };
        let repeat = match (asked, &was) {
            (OtherRepeat::Stop, _) => None,
            (OtherRepeat::Rule(rule), _) => Some(rule(on)?),
            (OtherRepeat::Ends(_), Repeats::Once) => {
                return Err("this event does not repeat: say how in repeat".into());
            }
            (OtherRepeat::Ends(ends), Repeats::Series(series)) => {
                let known = series.repeat.as_ref().ok_or(
                    "this event repeats by a rule Nimbra has no words for, so it is kept as it is: only a whole new repeat, or stop_repeating, can take its place",
                )?;
                let known = repeat::moved(known, in_rule, on).ok_or(NO_EVENT)?;
                Some(Repeat { ends, ..known })
            }
        };
        if let Some(repeat) = &repeat {
            let times = on_its_first((draft.start, draft.end), repeat, service)?;
            if !is_moved_alone {
                (draft.start, draft.end) = times;
            }
        }
        if anew::is_other(&was, repeat.as_ref()) {
            (draft.repeat, draft.was) = (repeat, Some(was));
        }
        Ok(())
    }

    /// `event` put on the calendar `to`, by the rules of the form (`elsewhere`). Blocking
    /// (network).
    fn elsewhere(
        &mut self,
        from: &Allowed,
        to: Allowed,
        event: Event,
        times: Option<Times>,
        draft: Draft,
    ) -> Result<Asking, String> {
        if let Some(why) = moving::stays(from.service, &event) {
            return Err(stays_said(why).into());
        }
        if event.series.is_some() {
            if times != Some(Times::All) {
                return Err("this event repeats, and every time of it goes to the other calendar: give times all once the user means that".into());
            }
            if draft != Draft::of(&event) {
                return Err("an event that repeats goes to another calendar as it is: ask for its other changes once it is there".into());
            }
        }
        let way = moving::way(from.service, &from.calendar, &to.calendar);
        self.requests += 1;
        let ways = self.provider(&event.account)?.ways(&event).map_err(|error| {
            eprintln!("nimbra: assistants: calendar: {error:#}");
            match error.is::<Changed>() || error.is::<Gone>() {
                true => "this event is not as it was read anymore: read it again in a moment",
                false => "its provider could not say whether something of it would be lost, so it stays: try again in a moment",
            }
        })?;
        if let Some(why) = ways
            .stays(way)
            .or_else(|| moving::left_out(&event, &to.calendar))
        {
            return Err(stays_said(why).into());
        }
        let change = super::elsewhere::saved(event, &to.calendar, Some(way), draft);
        Ok(Asking {
            to: Some(to),
            ..self.asking(from, change, None)
        })
    }

    /// Its calendar has heard of all that was done to `event`. What would be done to one that
    /// waits goes with what waits: into a whole series, or in the calendar it leaves.
    fn is_settled(&self, event: &Event) -> Result<(), String> {
        let key = EventKey::of(event);
        let is_waiting = changes::is_not_made_yet(event)
            || self.desk.changes.iter().any(|change| change.is_of(&key));
        match is_waiting {
            true => Err(
                "this event has a change its calendar has not heard of yet: try again in a moment"
                    .into(),
            ),
            false => Ok(()),
        }
    }

    pub fn delete(
        &mut self,
        calendar: &str,
        id: &str,
        times: Option<Times>,
    ) -> Result<Asking, String> {
        let allowed = self.calendar(calendar, CalendarLevel::Change)?.clone();
        let event = self.event(calendar, id)?;
        self.is_settled(&event)?;
        if !event.editable(&allowed.calendar) {
            return Err("the user cannot delete this event: it is someone else's (answer_invitation can decline it), or its calendar is read-only".into());
        }
        let offered = series::choices(allowed.service, &event, None);
        let times = Self::times(&event, times, offered)?;
        let change = Change::Delete {
            event: Box::new(event),
            times,
        };
        Ok(self.asking(&allowed, change, None))
    }

    pub fn answer(
        &mut self,
        calendar: &str,
        id: &str,
        answer: Answer,
        times: Option<Times>,
    ) -> Result<Asking, String> {
        let allowed = self.calendar(calendar, CalendarLevel::Change)?.clone();
        let event = self.event(calendar, id)?;
        self.is_settled(&event)?;
        if !self.can(&event).1 {
            return Err("this event cannot be answered from Nimbra: it is no invitation of the user's, it is over, or its provider only takes the answer on its own page".into());
        }
        let times = Self::times(&event, times, &[Times::This, Times::All])?;
        if event.answer == Some(answer) {
            return Err("the user already gave that answer".into());
        }
        let change = Change::Answer {
            event: Box::new(event),
            answer,
            times,
        };
        Ok(self.asking(&allowed, change, None))
    }
}

/// Why an event stays in its calendar, as the form says it.
fn stays_said(why: Stays) -> &'static str {
    match why {
        Stays::Guests => {
            "an event with guests stays in its calendar: they would get a cancellation and another invitation"
        }
        Stays::Repeats => {
            "an event that repeats cannot go to that calendar: its times would not all follow"
        }
        Stays::Kind => "this kind of event stays in its calendar",
        Stays::Files => "it stays in its calendar: its attachments would be lost in the other one",
        Stays::Color => "it stays in its calendar: its color would be lost in the other one",
        Stays::Video => "it stays in its calendar: its video call would be lost in the other one",
        Stays::Notes => {
            "it stays in its calendar: the formatting of its description would be lost in the other one"
        }
        Stays::Details => {
            "it stays in its calendar: some of its details would be lost in the other one"
        }
    }
}

/// `times` on the first day `repeat` is on from there, as the form puts it. Refused for what
/// `service` cannot keep, and why.
fn on_its_first(
    (start, end): (When, When),
    repeat: &Repeat,
    service: Service,
) -> Result<(When, When), String> {
    if !repeat.fits(service) {
        let name = service.name();
        return Err(match &repeat.on {
            On::MonthDates(dates) if dates.len() == 1 => {
                format!("{name} cannot keep an event on the last day of every month: choose a date")
            }
            _ => format!(
                "{name} keeps only one day a month for an event that repeats every month: choose one"
            ),
        });
    }
    let day = start.moment().date_naive();
    let forever = Repeat {
        ends: Ends::Never,
        ..repeat.clone()
    };
    let first = forever
        .days(day, service)
        .next()
        .ok_or("there is no day it would be on")?;
    if matches!(repeat.ends, Ends::On(last) if last < first) {
        return Err(format!("it would end before its first time, on {first}"));
    }
    let away = (first - day).num_days();
    Ok((days_later(start, away), days_later(end, away)))
}

/// An event's title, without its links' addresses.
pub fn title_bare(event: &Event) -> String {
    without_links(&links::Linked::plain(&event.title))
}

/// Where an event is, without its links' addresses.
pub fn place_of(event: &Event) -> String {
    without_links(&links::Linked::plain(&event.place))
}

/// Where an event is, with the address of each link its card opens.
pub fn place_whole(event: &Event) -> String {
    let place = &links::Linked::plain(&event.place);
    with_links(place, usize::MAX).0
}

/// What is written of an event, as text, with the address of each link its card opens: of
/// `most` characters, and whether some is left out. A link is there whole or not at all, as
/// what is left of its address could be another one.
pub fn notes_whole(event: &Event, most: usize) -> (String, bool) {
    with_links(&links::Linked::notes(&event.notes), most)
}

/// The address of an event's video call: only where it goes for one that is no page the app
/// opens.
pub fn call_of(event: &Event) -> Option<String> {
    let link = event.join.as_deref()?;
    let page = links::destination(link);
    Some(page.unwrap_or_else(|| crate::mcp::text::destination(link)))
}

/// The text, each link of the card followed by its address, or in its place when its words are
/// that address. Any other address says only where it goes.
fn with_links(linked: &links::Linked, most: usize) -> (String, bool) {
    let said = |text: &str| crate::mcp::text::clean(&without_addresses(text));
    let mut out = String::new();
    let mut left = most;
    // The rest of the text, once a part does not fit.
    let mut add = |part: &str, is_whole: bool| {
        let (kept, is_cut) = crate::mcp::text::cut(part, left);
        if !(is_cut && is_whole) {
            out.push_str(&kept);
        }
        left -= kept.chars().count();
        !is_cut
    };
    let mut at = 0;
    let mut fits = true;
    for (range, link) in &linked.links {
        let (Some(before), Some(words)) = (
            linked.text.get(at..range.start),
            linked.text.get(range.clone()),
        ) else {
            continue;
        };
        // Words that are another address have theirs after them already (`links`).
        let shown = format!("({link})");
        let words = words.strip_suffix(&shown).unwrap_or(words).trim();
        let is_address = links::destination(words).is_some_and(|to| to == *link);
        let whole = match is_address || words.is_empty() {
            true => link.clone(),
            false => format!("{} {shown}", said(words)),
        };
        fits = add(&said(before), false) && add(&whole, true);
        if !fits {
            break;
        }
        at = range.end;
    }
    if fits {
        fits = add(&said(linked.text.get(at..).unwrap_or_default()), false);
    }
    (out, !fits)
}

/// The text, each link in it saying only where it goes, as in a message
/// (`mcp::text::destination`): some of these addresses let in whoever has them.
fn without_links(linked: &links::Linked) -> String {
    let mut out = String::new();
    let mut at = 0;
    for (range, link) in &linked.links {
        let (Some(before), Some(words)) = (
            linked.text.get(at..range.start),
            linked.text.get(range.clone()),
        ) else {
            continue;
        };
        out.push_str(before);
        let to = crate::mcp::text::destination(link);
        if words.contains("://") || link.ends_with(words) {
            out.push_str(&format!("[{to}]"));
        } else {
            out.push_str(&format!("{words} ({to})"));
        }
        at = range.end;
    }
    out.push_str(linked.text.get(at..).unwrap_or_default());
    crate::mcp::text::clean(&without_addresses(&out))
}

/// `text` with any other address written out in it, of whatever kind, as where it goes.
fn without_addresses(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("://") {
        let scheme = rest[..at]
            .rfind(|c: char| !c.is_ascii_alphanumeric() && !"+-.".contains(c))
            .map_or(0, |before| {
                before + rest[before..].chars().next().map_or(1, char::len_utf8)
            });
        let after = &rest[at..];
        let len = after
            .find(|c: char| c.is_whitespace() || "<>\"'()[]".contains(c))
            .unwrap_or(after.len());
        let address = rest[scheme..at + len].trim_end_matches(['.', ',', ';', '!', '?']);
        out.push_str(&rest[..scheme]);
        out.push_str(&format!("[{}]", crate::mcp::text::destination(address)));
        rest = &rest[(scheme + address.len()).max(at + 3)..];
    }
    out.push_str(rest);
    out
}

fn days_later(when: When, days: i64) -> When {
    match when {
        When::Day(day) => When::Day(days_away(day, days)),
        // On the clock: the hour stays when it changes on the way.
        When::At(at) => {
            let at = at.with_timezone(&Local);
            let moved = at.naive_local() + chrono::Duration::days(days);
            match moved.and_local_timezone(Local).earliest() {
                Some(moved) => When::At(moved.to_utc()),
                None => When::At((at + chrono::Duration::days(days)).to_utc()),
            }
        }
    }
}

/// When `event` is once given another start or end. With another start alone, it lasts as
/// long as it did.
fn moved(event: &Event, start: Option<When>, end: Option<When>) -> Result<(When, When), String> {
    let (start, end) = match (start, end) {
        (None, None) => return Ok((event.start, event.end)),
        (Some(start), Some(end)) => (start, end),
        (None, Some(end)) => (event.start, end),
        (Some(start), None) => {
            let end = match (start, event.start, event.end) {
                (When::At(at), When::At(from), When::At(to)) => When::At(at + (to - from)),
                (When::Day(day), When::Day(from), When::Day(to)) => When::Day(day + (to - from)),
                _ => return Err("give its end too: it goes between hours and whole days".into()),
            };
            (start, end)
        }
    };
    checked(start, end)
}

/// A start and an end that can be.
pub fn checked(start: When, end: When) -> Result<(When, When), String> {
    match (start, end) {
        (When::At(from), When::At(to)) if from <= to => Ok((start, end)),
        (When::Day(first), When::Day(after)) if first < after => Ok((start, end)),
        (When::At(_), When::At(_)) | (When::Day(_), When::Day(_)) => {
            Err("it would end before it starts".into())
        }
        _ => Err("give both its start and its end as days, or both with an hour".into()),
    }
}

impl CalendarState {
    /// What the app knows, for an assistant's call.
    pub(super) fn desk(&self, mine: Vec<String>) -> Desk {
        let fresh = self.sync.read_at.iter();
        let fresh = fresh.filter(|(_, at)| at.elapsed() < FRESH);
        Desk {
            accounts: self.prefs.accounts.clone(),
            providers: self.sync.providers.clone(),
            prefs: self.prefs.clone(),
            agendas: self.agendas.clone(),
            fresh: fresh.map(|(of, _)| of.clone()).collect(),
            changes: self.sync.outbox.changes().cloned().collect(),
            store: self.sync.store().cloned(),
            now: self.now(),
            mine,
        }
    }
}

/// A calendar in Settings › Assistants MCP.
pub struct Listed {
    /// What its level is kept by.
    pub key: String,
    pub name: String,
    /// Its events can be changed, or its invitations answered.
    pub takes_changes: bool,
}

impl Nimbra {
    /// The calendars of each account, by the account's name, for the user to choose what
    /// assistants may do with each.
    pub(in crate::app) fn calendars_for_assistants(&self) -> Vec<(String, Vec<Listed>)> {
        let prefs = &self.calendar.prefs;
        let accounts = prefs.accounts.iter().map(|account| {
            let all = self.calendar.book.calendars.iter();
            let of = all.filter(|calendar| calendar.account == account.id);
            let listed = of.map(|calendar| Listed {
                key: key_of(&calendar.account, &calendar.id),
                name: prefs.calendar_name(calendar).to_string(),
                takes_changes: calendar.writable || (calendar.own && calendar.answers),
            });
            (prefs.account_label_anywhere(account), listed.collect())
        });
        accounts
            .filter(|(_, calendars): &(_, Vec<_>)| !calendars.is_empty())
            .collect()
    }
}

/// Every calendar of the sample at one level, for its screens and the tests.
pub fn sample_access(level: CalendarLevel) -> Access {
    let mut access = Access::default();
    let now = Local::now();
    for account in sample::accounts() {
        let calendars = sample::Sample::new(&account.id, now).calendars();
        for calendar in calendars.unwrap_or_default() {
            access.set_calendar(key_of(&account.id, &calendar.id), level);
        }
    }
    access
}

/// The levels the sample's Settings show (`NIMBRA_SCREEN=settings-assistants`).
pub fn sample_levels() -> Vec<(String, CalendarLevel)> {
    [
        (sample::WORK, "mira", CalendarLevel::Change),
        (sample::WORK, "team", CalendarLevel::Read),
        (sample::HELLO, "studio", CalendarLevel::Busy),
    ]
    .map(|(account, calendar, level)| (key_of(account, calendar), level))
    .into()
}

#[cfg(test)]
pub fn sample_accounts() -> Vec<Account> {
    sample::accounts()
}

/// The sample's calendars, for the tests of the tools.
#[cfg(test)]
pub fn sample_desk() -> Desk {
    sample_desk_but(|_| {})
}

/// The same, its events changed as if their providers had them so.
#[cfg(test)]
pub fn sample_desk_but(change: fn(&mut Event)) -> Desk {
    let now = sample::held_clock().expect("the tests' clock");
    let accounts = sample::accounts();
    let provider = |account: &Account| {
        let sample = sample::Sample::new(&account.id, now);
        sample.with_events(change);
        (account.id.clone(), Arc::new(sample) as Arc<dyn Provider>)
    };
    Desk {
        providers: accounts.iter().map(provider).collect(),
        accounts,
        prefs: CalendarPrefs::default(),
        agendas: BTreeMap::new(),
        fresh: HashSet::new(),
        changes: Vec::new(),
        store: None,
        now,
        mine: sample::accounts().into_iter().map(|a| a.email).collect(),
    }
}

/// The same, the user's own series by a rule that has no words here.
#[cfg(test)]
pub fn sample_desk_kept() -> Desk {
    let mut desk = sample_desk();
    let sample = sample::Sample::new(sample::WORK, desk.now);
    sample.keep_rule("weekly");
    desk.providers.insert(sample::WORK.into(), Arc::new(sample));
    desk
}

/// The same, one account's January 2027 not to be read.
#[cfg(test)]
pub fn sample_desk_unread() -> Desk {
    let mut desk = sample_desk();
    let january = NaiveDate::from_ymd_opt(2027, 1, 1).unwrap();
    let sample = desk.providers[sample::WORK].clone();
    let broken = elsewhere::tests::Breaks::unreadable_in(sample, january);
    desk.providers.insert(sample::WORK.into(), Arc::new(broken));
    desk
}

/// The same, and `meanwhile` happens when that provider is asked how an event can move.
#[cfg(test)]
pub fn sample_desk_asked(meanwhile: fn(&str) -> anyhow::Result<()>) -> Desk {
    let mut desk = sample_desk();
    let sample = desk.providers[sample::WORK].clone();
    let slow = elsewhere::tests::Breaks::that(sample, meanwhile);
    desk.providers.insert(sample::WORK.into(), Arc::new(slow));
    desk
}

/// The same, an event of another account's on its way to the user's own calendar.
#[cfg(test)]
pub fn sample_desk_moving() -> Desk {
    let mut desk = sample_desk();
    let (from, to) = (
        desk.now.to_utc(),
        desk.now.to_utc() + chrono::Duration::days(20),
    );
    let events = desk.providers[sample::HOME].events("personal", from, to);
    let mut events = events.unwrap().into_iter();
    let event = events.find(|event| event.id == "dentist").unwrap();
    desk.changes.push(Change::Move {
        to: (sample::WORK.into(), "mira".into()),
        way: nimbra_core::calendar::moving::Way::Copied,
        draft: Draft::of(&event),
        event: Box::new(event),
    });
    desk
}

/// The same, Jonah's hours being those of another address of the user's.
#[cfg(test)]
pub fn sample_desk_with_jonahs() -> Desk {
    let mut desk = sample_desk();
    desk.mine.push("jonah@northwind.studio".into());
    desk
}

/// The same, Jonah's calendar being one the user has here.
#[cfg(test)]
pub fn sample_desk_shared_by_jonah() -> Desk {
    let mut desk = sample_desk();
    let calendars = desk.providers[sample::HELLO].calendars().unwrap();
    let mut shared = calendars[0].clone();
    shared.id = "jonah@northwind.studio".into();
    let agenda = Agenda {
        calendars: vec![shared],
        ..Agenda::default()
    };
    desk.agendas.insert(sample::HELLO.into(), agenda);
    desk
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_is_the_same_however_it_is_written() {
        for (one, other) in [
            ("Mira.Kovac+x@googlemail.com", "mirakovac@gmail.com"),
            (" Mira+a@Northwind.studio", "mira@northwind.studio"),
        ] {
            assert_eq!(same_address(one), same_address(other));
        }
        assert_ne!(same_address("m.k@a.example"), same_address("mk@a.example"));
    }

    #[test]
    fn a_link_is_never_cut() {
        let notes = "<p>Read <a href=\"https://a.example/one\">bank.example/pay</a> now</p>";
        let linked = links::Linked::notes(notes);
        let whole = "Read bank.example/pay (https://a.example/one) now";
        assert_eq!(with_links(&linked, usize::MAX), (whole.to_string(), false));
        for most in 0..whole.len() {
            let (kept, is_cut) = with_links(&linked, most);
            assert!(is_cut && kept.chars().count() <= most, "{most}: {kept}");
            // Its words do not go without where it leads.
            let has_all = kept.contains("(https://a.example/one)");
            assert!(has_all || kept.trim_end().len() <= "Read".len(), "{kept}");
        }
    }
}
