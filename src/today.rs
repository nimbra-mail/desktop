//! Today: the day's brief, made once a morning by the user's own model (`crate::ai::brief`)
//! from the emails of the last two days and those they still wait on. It is prepared the
//! first time the computer is awake and online after five, and then opens by itself.
//!
//! The page is drawn over the mailbox shown, which stays as it was; an email opened from it
//! shows in the reader beside it. What it does to an email goes through the same code as a
//! notification's buttons, and can be undone.
//!
//! The choice of when, and the day last prepared, are in `today.json`. The brief itself
//! names people and says what they want: it is kept in an encrypted store, with which
//! conversations the user took off the page.

use std::time::{Duration, Instant};

use chrono::{Local, NaiveDate, Timelike};
use futures::StreamExt as _;
use futures::channel::mpsc;
use gpui::{Role, ScrollHandle, StyledText, Task};
use serde::{Deserialize, Serialize};

use super::list::{AURORA, HORIZON, SKY, body_at_rest, horizon_line};
use super::*;
use crate::ai::{
    StopOnDrop,
    brief::{self, Candidate, Kind},
    context::Thread,
    model::{AiError, Cancel, Ending},
    settings::{self as ai_settings},
};
use crate::store::Store;
use nimbra_core::listing::{Earlier, Row};
use nimbra_core::mailstore::MailStore;
use settings_window::settings_ai;

const FILE: &str = "today.json";
const RECORD: &str = "today";
/// The hour the day starts at: nothing is prepared for it before.
const MORNING: u32 = 5;
/// How often it is tried by itself in a day, and how long after a failure.
const TRIES: u8 = 2;
const TRY_AGAIN: Duration = Duration::from_secs(5 * 60);
/// How long the accounts have to connect before the day is prepared without the others.
const CONNECTING: Duration = Duration::from_secs(120);
/// How long an email has to open beside the page before it opens in a window of its own.
const OPENING: Duration = Duration::from_secs(6);
const UNDO: Duration = Duration::from_secs(9);
const SKY_MOVES: Duration = Duration::from_millis(900);

const HOUR: i64 = 3_600_000;
const DAY: i64 = 24 * HOUR;
/// How long an email sent is waited on, and a line taken off the page stays off.
const WAITED: i64 = 14 * DAY;
/// How much of a conversation the model reads, in characters.
const EXCERPT: usize = 1_500;
const READ_AT_ONCE: usize = 6;
/// After so many requests in a row that read nothing, an account's other mail is only counted.
const GIVE_UP: usize = 3;

/// A day in a file, as "2026-12-28".
mod day {
    use chrono::NaiveDate;
    use serde::{Deserialize as _, Deserializer, Serializer, de::Error as _};

    pub fn serialize<S: Serializer>(day: &NaiveDate, to: S) -> Result<S::Ok, S::Error> {
        to.collect_str(day)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<NaiveDate, D::Error> {
        String::deserialize(from)?.parse().map_err(D::Error::custom)
    }
}

/// When the user said the day may be prepared.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(super) enum Mode {
    EveryMorning,
    WhenOpened,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Plan {
    mode: Option<Mode>,
    /// Who the user agreed to send their mail to (`whom`): another one is asked about again.
    whom: String,
    /// The last day prepared; the first of 1970 before any was.
    #[serde(with = "day")]
    day: NaiveDate,
}

impl Plan {
    fn load() -> Self {
        crate::folders::data_file(FILE)
            .and_then(|path| std::fs::read(path).ok())
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    fn agreed(&self, settings: &ai_settings::Settings) -> Option<Mode> {
        self.mode.filter(|_| self.whom == whom(settings))
    }
}

/// Who a request goes to, to know when that changes.
fn whom(settings: &ai_settings::Settings) -> String {
    let base = match settings.provider {
        ai_settings::Provider::Custom => settings.custom_base.trim(),
        _ => "",
    };
    format!("{} {base}", settings.provider.id())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Part {
    Needs,
    Waiting,
    Know,
}

/// Why a line is no longer on the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Gone {
    /// Its row left the list (done, snoozed, moved); back if that is undone.
    Listed,
    /// Said on the page: done where no list has it, answered, or not important.
    Said,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Item {
    section: Part,
    account: String,
    thread: String,
    who: String,
    address: String,
    line: String,
    subject: String,
    at_ms: i64,
    gone: Option<Gone>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
struct Brief {
    #[serde(with = "day")]
    day: NaiveDate,
    ready_ms: i64,
    items: Vec<Item>,
    newsletters: usize,
    others: usize,
    /// The accounts that could not be read.
    missing: Vec<String>,
    /// What was taken off the pages before this one.
    #[serde(default)]
    put_away: Vec<PutAway>,
}

/// A conversation the user took off the page: not asked about again until a message comes
/// or goes in it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct PutAway {
    account: String,
    thread: String,
    /// Its latest message then.
    at_ms: i64,
}

impl Brief {
    /// What the next page leaves out: what this one did, and the lines taken off it. An email
    /// that left the inbox is not among them, as it may come back (snoozed, say); one the user
    /// waits on was never there.
    fn put_away(&self, now: i64) -> Vec<PutAway> {
        let taken_off = self
            .items
            .iter()
            .filter(|item| match item.gone {
                Some(Gone::Said) => true,
                Some(Gone::Listed) => item.section == Part::Waiting,
                None => false,
            })
            .map(|item| PutAway {
                account: item.account.clone(),
                thread: item.thread.clone(),
                at_ms: item.at_ms,
            });
        self.put_away
            .iter()
            .cloned()
            .chain(taken_off)
            // A day more than it could still be asked about.
            .filter(|away| away.at_ms >= now - WAITED - DAY)
            .collect()
    }

    fn left(&self, section: Part) -> impl Iterator<Item = (usize, &Item)> {
        self.items
            .iter()
            .enumerate()
            .filter(move |(_, item)| item.section == section && item.gone.is_none())
    }

    /// How many people still need something.
    fn people(&self) -> usize {
        let who: std::collections::BTreeSet<String> = self
            .left(Part::Needs)
            .map(|(_, item)| item.address.to_lowercase())
            .collect();
        who.len()
    }

    /// How many of the emails that needed the user are dealt with.
    fn dealt_with(&self) -> usize {
        self.items
            .iter()
            .filter(|item| item.section == Part::Needs && item.gone.is_some())
            .count()
    }

    /// Whether no line is left, of any kind: only then the sky has the whole page.
    fn is_through(&self) -> bool {
        self.items.iter().all(|item| item.gone.is_some())
    }

    /// The lines in the order the page has them.
    fn order(&self) -> Vec<usize> {
        [Part::Needs, Part::Waiting, Part::Know]
            .into_iter()
            .flat_map(|section| self.left(section).map(|(i, _)| i))
            .collect()
    }
}

enum State {
    Rest,
    Asking,
    Preparing {
        read: Vec<SharedString>,
        /// The mail is read: the model has it now.
        thinking: bool,
        started: Instant,
        /// By the morning's watch: the page opens once it is ready.
        by_itself: bool,
        _stop: StopOnDrop,
        _hearing: Task<()>,
    },
    Failed(AiError),
}

/// What to do with an email once it is open beside the page.
#[derive(Clone, Copy, PartialEq)]
enum Then {
    Read,
    Reply,
    Snooze,
}

struct Opened {
    item: usize,
    then: Then,
    /// It is in the reader.
    shown: bool,
    asked: Instant,
}

struct Undone {
    item: usize,
    /// The email itself was archived, not only its line taken off.
    archived: bool,
    /// How many changes the list could undo once it was: its own undo is used if it still is
    /// the last one.
    history: Option<usize>,
    at: Instant,
}

pub(super) struct Today {
    open: bool,
    plan: Plan,
    state: State,
    brief: Option<Brief>,
    store: Option<Arc<Store>>,
    /// The kept brief was looked for: only then is one prepared by itself.
    read: bool,
    began: Instant,
    tries: (Option<NaiveDate>, u8, Option<Instant>),
    /// Prepared by itself, and not shown yet (a message was being written, say).
    to_show: bool,
    mail: Option<Opened>,
    undo: Option<Undone>,
    cursor: Option<usize>,
    /// The sky was opened up to the rest of the page after the last one was dealt with.
    more: bool,
    scroll: ScrollHandle,
    /// The sky's height last drawn, and the one it grew from.
    sky: std::cell::Cell<(f32, f32, usize)>,
    /// Changing mailbox for an email of the page: not a reason to leave it.
    going: bool,
}

impl Today {
    pub(super) fn new() -> Self {
        Self {
            open: false,
            plan: Plan::load(),
            state: State::Rest,
            brief: None,
            store: None,
            read: false,
            began: Instant::now(),
            tries: (None, 0, None),
            to_show: false,
            mail: None,
            undo: None,
            cursor: None,
            more: false,
            scroll: ScrollHandle::new(),
            sky: Default::default(),
            going: false,
        }
    }

    pub(super) fn is_open(&self) -> bool {
        self.open
    }

    /// What the next page leaves out.
    fn put_away(&self) -> Vec<PutAway> {
        self.brief.as_ref().map_or_else(Vec::new, |brief| {
            brief.put_away(chrono::Utc::now().timestamp_millis())
        })
    }

    fn beside(&self) -> bool {
        self.open && self.mail.as_ref().is_some_and(|mail| mail.shown)
    }

    /// The page has the window: no email is open, and the list is out of sight.
    pub(super) fn covers(&self) -> bool {
        self.open && !self.beside()
    }
}

/// The day it is for the page: until the morning, still the one before.
fn day_of(now: chrono::NaiveDateTime) -> NaiveDate {
    (now - chrono::Duration::hours(i64::from(MORNING))).date()
}

/// Whether the morning's brief is to be prepared now.
fn is_due(
    now: chrono::NaiveDateTime,
    last: NaiveDate,
    (tried, times, failed): (Option<NaiveDate>, u8, Option<Duration>),
) -> bool {
    let today = day_of(now);
    now.hour() >= MORNING
        && last != today
        && (tried != Some(today)
            || (times < TRIES && failed.is_none_or(|since| since >= TRY_AGAIN)))
}

/// An account to read, and the addresses that are the user's in it.
struct Source {
    account: String,
    email: String,
    client: Option<Arc<mail::Client>>,
    /// Who the account blocks, and whose mail waits in Gatekeeper: neither is read.
    store: Option<Arc<Store>>,
    /// The mail kept on this computer: what is there and still current isn't downloaded.
    db: Option<Arc<MailStore>>,
    /// Over IMAP, only the background reads several conversations in a few requests, and
    /// leaves their large files on the server (`Provider::threads`).
    imap: bool,
    own: Vec<String>,
    /// The account's conversations taken off the page.
    put_away: Vec<PutAway>,
}

impl Source {
    fn owns(&self, address: &str) -> bool {
        self.own
            .iter()
            .any(|own| own.trim().eq_ignore_ascii_case(address.trim()))
    }

    fn is_put_away(&self, thread: &str, at_ms: i64) -> bool {
        self.put_away.iter().any(|away| {
            mail::thread_of_row(&away.thread) == mail::thread_of_row(thread) && at_ms <= away.at_ms
        })
    }
}

enum Heard {
    Read(String),
    /// All the mail is read, and the model is asked.
    Thinking,
    Over(Result<Brief, AiError>),
}

/// An email the model may be asked about, with what its line needs.
struct Found {
    account: String,
    thread: String,
    address: String,
    at_ms: i64,
    candidate: Candidate,
}

#[derive(Default)]
struct Gathered {
    found: Vec<Found>,
    /// How many conversations were read from the mail kept on this computer.
    kept: usize,
    newsletters: usize,
    others: usize,
    missing: Vec<String>,
}

/// A newsletter is only counted: the inbox's own sorting says so, or it can be unsubscribed
/// from and is not a notification about something of the user's.
fn is_newsletter(labels: &[String], unsubscribe: bool) -> bool {
    let has = |label: &str| labels.iter().any(|l| l == label);
    has("CATEGORY_PROMOTIONS") || (unsubscribe && !has("CATEGORY_UPDATES"))
}

/// Discussions and social networks: counted too, among the others.
fn is_chatter(labels: &[String]) -> bool {
    labels
        .iter()
        .any(|l| l == "CATEGORY_FORUMS" || l == "CATEGORY_SOCIAL")
}

/// The last message someone sent in the conversation, a draft being no message.
fn last_sent(row: &Row) -> Option<Earlier> {
    row.messages().into_iter().rfind(|m| !m.header.draft)
}

fn name_of(person: &mail::Person) -> String {
    let name = person.name.trim();
    if name.is_empty() {
        person.address.trim()
    } else {
        name
    }
    .to_string()
}

/// Reads the accounts' recent mail, all of them at once. Blocking (network). Fails when none
/// could be read.
fn gather(
    sources: &[Source],
    now: i64,
    room: usize,
    cancel: &Cancel,
    mut on_read: impl FnMut(&str),
) -> Result<Gathered, AiError> {
    let (said, heard) = std::sync::mpsc::channel::<String>();
    let each: Vec<Option<Gathered>> = std::thread::scope(|scope| {
        let reading: Vec<_> = sources
            .iter()
            .map(|source| {
                let said = said.clone();
                scope.spawn(move || {
                    gather_one(source, now, room, cancel, |subject| {
                        let _ = said.send(subject.to_string());
                    })
                })
            })
            .collect();
        // Over once every account has let go of its end.
        drop(said);
        for subject in heard {
            on_read(&subject);
        }
        reading
            .into_iter()
            .map(|one| one.join().unwrap_or_default())
            .collect()
    });
    if cancel.is_cancelled() {
        return Err(AiError::Cancelled);
    }
    if each.iter().all(Option::is_none) {
        return Err(AiError::Unreachable);
    }
    let mut all = Gathered::default();
    for (source, one) in sources.iter().zip(each) {
        let Some(one) = one else {
            all.missing.push(source.email.clone());
            continue;
        };
        all.found.extend(one.found);
        all.kept += one.kept;
        all.newsletters += one.newsletters;
        all.others += one.others;
        all.missing.extend(one.missing);
    }
    // Several accounts share the room there is, newest first.
    all.found
        .sort_by_key(|found| std::cmp::Reverse(found.at_ms));
    let (mut received, mut sent) = (0, 0);
    let mut left_out = 0;
    all.found.retain(|found| match found.candidate.kind {
        Kind::Received => {
            received += 1;
            left_out += usize::from(received > room);
            received <= room
        }
        Kind::Sent => {
            sent += 1;
            sent <= room / 2
        }
    });
    all.others += left_out;
    Ok(all)
}

/// One account's recent mail, `None` when nothing of it could be read. Blocking (network).
fn gather_one(
    source: &Source,
    now: i64,
    room: usize,
    cancel: &Cancel,
    mut on_read: impl FnMut(&str),
) -> Option<Gathered> {
    // Without its store nobody could say whom it blocks.
    let (client, store) = (source.client.as_ref()?, source.store.as_ref()?);
    let mut all = Gathered::default();
    let mut answered = false;
    // After a weekend, from Friday.
    let monday = Local::now().format("%u").to_string() == "1";
    let since = now - if monday { 3 * DAY } else { 2 * DAY };
    for kind in [Kind::Received, Kind::Sent] {
        let (view, count) = match kind {
            Kind::Received => (mail::View::Inbox, 60),
            Kind::Sent => (mail::View::Sent, 40),
        };
        if cancel.is_cancelled() {
            return None;
        }
        let Ok((mut threads, _)) = client.threads_page(view, None, count, None) else {
            if all.missing.is_empty() {
                all.missing.push(source.email.clone());
            }
            continue;
        };
        answered = true;
        // As the inbox itself shows it (`mailbox::screened_new`).
        if kind == Kind::Received {
            nimbra_core::screener::judge(client.as_ref(), store, &threads);
            crate::blocking::Screen::load(store).drop_threads(view, &mut threads);
        }
        let mut to_read = Vec::new();
        for thread in threads {
            let at = thread.shown_ms(view);
            match kind {
                Kind::Received if at < since => {}
                Kind::Received if is_newsletter(&thread.labels, false) => all.newsletters += 1,
                Kind::Received if is_chatter(&thread.labels) => all.others += 1,
                Kind::Sent if !(now - WAITED..now - 2 * DAY).contains(&at) => {}
                _ => to_read.push(thread),
            }
        }
        // The newest, as many as the model has room for; the rest are counted.
        let most = match kind {
            Kind::Received => room,
            Kind::Sent => room / 2,
        };
        // Those taken off the page don't use it up; `gather` keeps to it.
        let most = most + source.put_away.len();
        if kind == Kind::Received {
            all.others += to_read.len().saturating_sub(most);
        }
        to_read.truncate(most);
        let mut take = |all: &mut Gathered, row: &Row| match read_one(source, kind, row) {
            Read::Asked(found) => {
                on_read(&found.candidate.subject);
                all.found.push(*found);
            }
            Read::Newsletter => all.newsletters += 1,
            Read::PutAway => all.others += usize::from(kind == Kind::Received),
            Read::Nothing => {}
        };
        let mut to_fetch = Vec::new();
        for thread in to_read {
            let row = Row::listed(thread, view);
            match mailbox::read_kept(source.db.as_deref(), &row) {
                Some(kept) => {
                    all.kept += 1;
                    take(&mut all, &kept);
                }
                None => to_fetch.push(row),
            }
        }
        let mut failed = 0;
        while !to_fetch.is_empty() {
            if cancel.is_cancelled() {
                return None;
            }
            let ids: Vec<String> = to_fetch
                .iter()
                .take(READ_AT_ONCE)
                .filter_map(|row| row.id.clone())
                .collect();
            let fetched = if source.imap {
                nimbra_core::quota::background(|| client.threads(&ids))
            } else {
                client.threads(&ids)
            };
            // It may answer for the first few only: the others are asked for again, unless
            // none can be read any more, the server being away.
            if fetched.iter().any(Result::is_ok) {
                failed = 0;
            } else {
                failed += 1;
            }
            let answers = fetched.len().min(to_fetch.len());
            for (mut row, messages) in to_fetch.drain(..answers).zip(fetched) {
                let Ok(messages) = messages else {
                    all.others += usize::from(kind == Kind::Received);
                    continue;
                };
                row.fill(messages);
                take(&mut all, &row);
                // Tried again, it is there.
                if let Some(db) = &source.db {
                    db.keep_content_soon(row);
                }
            }
            if failed == GIVE_UP {
                if kind == Kind::Received {
                    all.others += to_fetch.len();
                }
                break;
            }
        }
    }
    answered.then_some(all)
}

enum Read {
    Asked(Box<Found>),
    Newsletter,
    /// The user took it off the page, and nothing happened in it since.
    PutAway,
    /// Nothing to ask: the user answered it, or someone answered them.
    Nothing,
}

fn read_one(source: &Source, kind: Kind, row: &Row) -> Read {
    let (Some(last), Some(thread)) = (last_sent(row), row.id.clone()) else {
        return Read::Nothing;
    };
    let mine = source.owns(&last.header.from.address);
    let with = match kind {
        Kind::Received if mine => return Read::Nothing,
        Kind::Received if is_newsletter(&row.labels, last.header.unsubscribe.is_some()) => {
            return Read::Newsletter;
        }
        Kind::Received => last.header.from.clone(),
        Kind::Sent if !mine => return Read::Nothing,
        Kind::Sent => match last.header.to.iter().find(|to| !source.owns(&to.address)) {
            Some(to) => to.clone(),
            None => return Read::Nothing,
        },
    };
    if source.is_put_away(&thread, last.header.date_ms) {
        return Read::PutAway;
    }
    let words = Thread::from_row(row);
    let (text, _) = words.render(EXCERPT);
    Read::Asked(Box::new(Found {
        account: source.account.clone(),
        thread,
        address: with.address.clone(),
        at_ms: last.header.date_ms,
        candidate: Candidate {
            kind,
            who: name_of(&with),
            subject: words.subject,
            text,
        },
    }))
}

/// One request to the model, its answer read. Blocking.
fn ask(
    settings: &ai_settings::Settings,
    request: &crate::ai::model::Request,
    candidates: &[Candidate],
    cancel: &Cancel,
) -> Result<brief::Sorted, AiError> {
    let mut answer = String::new();
    let ending = settings
        .model()?
        .run(request, cancel, &mut |text| answer.push_str(text))?;
    brief::read(&answer, candidates).ok_or(match ending {
        Ending::Whole => AiError::BadAnswer,
        Ending::Cut => AiError::TooLong,
    })
}

/// What `ask` answers to `request`. A model on this computer (`local`) that misses the form is
/// asked once more: small ones do now and then. An online one is not: it would get the mail,
/// and charge for it, twice.
fn ask_again(
    mut request: crate::ai::model::Request,
    local: bool,
    mut ask: impl FnMut(&crate::ai::model::Request) -> Result<brief::Sorted, AiError>,
) -> Result<brief::Sorted, AiError> {
    let sorted = ask(&request);
    if !local || sorted != Err(AiError::BadAnswer) {
        return sorted;
    }
    log::info!("ai: today: the answer couldn't be read, asking once more");
    // Free to answer differently this time.
    request.steady = false;
    ask(&request)
}

/// Reads the mail, asks the model and puts its answer in order. Blocking.
fn prepare(
    sources: &[Source],
    settings: &ai_settings::Settings,
    cancel: &Cancel,
    mut say: impl FnMut(Heard),
) -> Result<Brief, AiError> {
    let now = Local::now();
    let room = if settings.stays_local() { 10 } else { 24 };
    let started = Instant::now();
    let gathered = gather(sources, now.timestamp_millis(), room, cancel, |subject| {
        say(Heard::Read(subject.to_string()));
    })?;
    // Counts only; never log subjects or addresses.
    eprintln!(
        "nimbra: today: mail read in {} ms ({} conversations to sort, {} were already here)",
        started.elapsed().as_millis(),
        gathered.found.len(),
        gathered.kept
    );
    say(Heard::Thinking);
    let candidates: Vec<Candidate> = gathered.found.iter().map(|f| f.candidate.clone()).collect();
    let sorted = if candidates.is_empty() {
        brief::Sorted::default()
    } else {
        let request = brief::request(
            &candidates,
            // To the hour: asked again soon, it is the same question.
            &now.format("%A %-d %B %Y, around %H:00").to_string(),
            crate::i18n::language().english(),
            settings.answer_limit(),
        );
        let started = Instant::now();
        let sorted = ask_again(request, settings.stays_local(), |request| {
            ask(settings, request, &candidates, cancel)
        });
        eprintln!(
            "nimbra: today: sorted with {} in {} ms: {}",
            settings.provider.id(),
            started.elapsed().as_millis(),
            sorted.as_ref().err().map_or("done", |e| e.message_key())
        );
        sorted?
    };
    Ok(brief_of(gathered, sorted, now))
}

fn brief_of(gathered: Gathered, sorted: brief::Sorted, now: chrono::DateTime<Local>) -> Brief {
    let items: Vec<Item> = [
        (Part::Needs, sorted.needs),
        (Part::Waiting, sorted.waiting),
        (Part::Know, sorted.know),
    ]
    .into_iter()
    .flat_map(|(section, lines)| lines.into_iter().map(move |line| (section, line)))
    .filter_map(|(section, line)| {
        let found = gathered.found.get(line.at)?;
        Some(Item {
            section,
            account: found.account.clone(),
            thread: found.thread.clone(),
            who: found.candidate.who.clone(),
            address: found.address.clone(),
            line: line.text,
            subject: found.candidate.subject.clone(),
            at_ms: found.at_ms,
            gone: None,
        })
    })
    .collect();
    let received = gathered
        .found
        .iter()
        .filter(|f| f.candidate.kind == Kind::Received)
        .count();
    let shown = items
        .iter()
        .filter(|item| item.section != Part::Waiting)
        .count();
    Brief {
        day: day_of(now.naive_local()),
        ready_ms: now.timestamp_millis(),
        items,
        newsletters: gathered.newsletters,
        others: gathered.others + received.saturating_sub(shown),
        missing: gathered.missing,
        put_away: Vec::new(),
    }
}

impl Nimbra {
    /// The day the page is for: the sample inbox keeps the day its mail is from.
    fn today_date(&self) -> NaiveDate {
        if self.is_demo() {
            NaiveDate::from_ymd_opt(2025, 11, 20).unwrap_or_default()
        } else {
            day_of(Local::now().naive_local())
        }
    }

    /// The brief, when it is this day's.
    fn todays_brief(&self) -> Option<&Brief> {
        let day = self.today_date();
        self.today.brief.as_ref().filter(|brief| brief.day == day)
    }

    /// Whether the sidebar has its row: writing help is on and can answer.
    pub(super) fn has_today(&self) -> bool {
        self.today.open
            || if self.is_demo() || cfg!(test) {
                self.today.brief.is_some()
            } else {
                ai_settings::load().ready()
            }
    }

    /// How many people need something, for the sidebar's row.
    pub(super) fn today_count(&self) -> usize {
        self.todays_brief().map_or(0, Brief::people)
    }

    /// Reads the brief kept from earlier today, once the app is up. The keychain is only
    /// asked when there is one.
    pub(super) fn load_today(&mut self, cx: &mut Context<Self>) {
        if self.is_demo() || cfg!(test) || self.today.plan.day == NaiveDate::default() {
            self.today.read = true;
            return;
        }
        let read = cx.background_spawn(async {
            let store = Store::open_shared(RECORD).ok().map(Arc::new)?;
            let brief = store.load::<Brief>(RECORD);
            Some((store, brief))
        });
        cx.spawn(async move |this, cx| {
            let kept = read.await;
            this.update(cx, |this, cx| {
                this.today.read = true;
                if let Some((store, brief)) = kept {
                    this.today.store = Some(store);
                    match (&mut this.today.brief, brief) {
                        (Some(newer), Some(kept)) => newer
                            .put_away
                            .extend(kept.put_away(chrono::Utc::now().timestamp_millis())),
                        (none, kept) => *none = none.take().or(kept),
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn keep_today(&mut self, cx: &mut Context<Self>) {
        if self.is_demo() || cfg!(test) {
            return;
        }
        let Some(brief) = self.today.brief.clone() else {
            return;
        };
        if let Some(store) = &self.today.store {
            store.save_soon(RECORD, brief);
            return;
        }
        let opened = cx.background_spawn(async move {
            let store = Arc::new(Store::open_shared(RECORD).ok()?);
            store.save_soon(RECORD, brief);
            Some(store)
        });
        cx.spawn(async move |this, cx| {
            let store = opened.await;
            this.update(cx, |this, _| this.today.store = store).ok();
        })
        .detach();
    }

    fn keep_today_plan(&self, cx: &mut Context<Self>) {
        if self.is_demo() || cfg!(test) {
            return;
        }
        let plan = self.today.plan.clone();
        cx.background_spawn(async move {
            let written = crate::folders::data_file(FILE)
                .zip(serde_json::to_vec_pretty(&plan).ok())
                .map(|(path, bytes)| crate::folders::write_whole(&path, &bytes));
            if let Some(Err(error)) = written {
                eprintln!("nimbra: today: {error}");
            }
        })
        .detach();
    }

    /// Looked at every 20 seconds (`watch_schedule`): prepares the day the first time the
    /// computer is awake and online in the morning, and shows it once it is ready.
    pub(super) fn watch_today(&mut self, cx: &mut Context<Self>) {
        self.show_prepared(cx);
        if self.is_demo()
            || !self.today.read
            || !matches!(self.today.state, State::Rest | State::Failed(_))
        {
            return;
        }
        let (tried, times, failed) = self.today.tries;
        let due = is_due(
            Local::now().naive_local(),
            self.today.plan.day,
            (tried, times, failed.map(|at| at.elapsed())),
        );
        if !due || self.offline || self.no_network {
            return;
        }
        let settings = ai_settings::load();
        if !settings.ready() || self.today.plan.agreed(&settings) != Some(Mode::EveryMorning) {
            return;
        }
        let (mut some, mut all) = (false, true);
        for account in self.settings.on_accounts() {
            let connected = self.client_for(Some(&account.id)).is_some();
            some |= connected;
            all &= connected;
        }
        if some && (all || self.today.began.elapsed() >= CONNECTING) {
            self.prepare_today(true, cx);
        }
    }

    /// The day was prepared by itself: the app comes forward on it, once, and not over a
    /// message being written.
    fn show_prepared(&mut self, cx: &mut Context<Self>) {
        if !self.today.to_show {
            return;
        }
        // Writing help may have been turned off since.
        if self.todays_brief().is_none() || !self.has_today() {
            self.today.to_show = false;
            return;
        }
        if self.compose.is_some() || self.modal_open() {
            return;
        }
        self.today.to_show = false;
        self.show_today(cx);
        cx.defer(|cx| {
            crate::show_main_window(cx);
            cx.activate(true);
        });
    }

    /// The sidebar's row and the command bar. Prepares the day when it is not yet, once the
    /// user has said it may be.
    pub(super) fn show_today(&mut self, cx: &mut Context<Self>) {
        if !self.has_today() {
            return self.open_settings_on(Some(settings_window::Tab::Ai), None, cx);
        }
        if self.compose.is_some() && self.compose_docked() {
            // The reply being written is beside the conversation it answers.
            return;
        }
        self.leave_sidebar(cx);
        self.leave_subscriptions();
        self.today.open = true;
        self.today.mail = None;
        self.today.more = false;
        self.today.cursor = None;
        self.reader_idle = true;
        self.show_list(true, cx);
        self.pending_focus = Some(self.focus.clone());
        if self.todays_brief().is_none() && matches!(self.today.state, State::Rest) {
            if self.today.plan.agreed(&ai_settings::load()).is_some() {
                self.prepare_today(false, cx);
            } else {
                self.today.state = State::Asking;
            }
        }
        cx.notify();
    }

    /// Another place was asked for: the page goes, and what it was preparing goes on.
    pub(super) fn leave_today(&mut self) {
        if self.today.open && !self.today.going {
            self.today.open = false;
            self.today.mail = None;
            if matches!(self.today.state, State::Asking) {
                self.today.state = State::Rest;
            }
        }
    }

    /// While the app itself changes the mailbox under the page.
    pub(super) fn today_stays(&mut self, stays: bool) {
        self.today.going = stays;
    }

    fn agree_today(&mut self, mode: Option<Mode>, cx: &mut Context<Self>) {
        let settings = ai_settings::load();
        // Asked by Again or Try again, before a new provider: the page is still to prepare.
        let new = self.today.plan.agreed(&settings).is_none();
        self.today.plan.mode = mode;
        self.today.plan.whom = whom(&settings);
        self.keep_today_plan(cx);
        self.today.state = State::Rest;
        if mode.is_some() && (new || self.todays_brief().is_none()) {
            self.prepare_today(false, cx);
        }
        cx.notify();
    }

    fn prepare_today(&mut self, by_itself: bool, cx: &mut Context<Self>) {
        if self.today.mail.is_some() {
            if self.compose.is_some() && self.compose_docked() {
                // The reply being written is beside the conversation it answers.
                return;
            }
            // The page takes the window again: the email beside it, or on its way, closes.
            self.today.mail = None;
            self.open_when_listed = None;
            self.close_todays(cx);
        }
        if self.is_demo() {
            self.today.brief = Some(sample());
            self.today.state = State::Rest;
            return cx.notify();
        }
        let settings = ai_settings::load();
        // Again and Try again too: to a provider the user has not agreed to, nothing goes.
        if self.today.plan.agreed(&settings).is_none() {
            self.today.state = State::Asking;
            return cx.notify();
        }
        let put_away = self.today.put_away();
        let sources: Vec<Source> = self
            .settings
            .on_accounts()
            .map(|account| Source {
                account: account.id.clone(),
                email: account.email.clone(),
                client: self.client_for(Some(&account.id)),
                store: self.store_of(&account.id),
                db: self.db_of(&account.id),
                imap: self.kind_of(&account.id) == Some(AccountKind::Imap),
                own: self.own_addresses(&account.id),
                put_away: put_away
                    .iter()
                    .filter(|away| away.account == account.id)
                    .cloned()
                    .collect(),
            })
            .collect();
        let cancel = Cancel::new();
        let stop = cancel.clone();
        let (said, mut heard) = mpsc::unbounded();
        let spawned = std::thread::Builder::new()
            .name("nimbra-today".into())
            .spawn(move || {
                let brief = prepare(&sources, &settings, &stop, |heard| {
                    let _ = said.unbounded_send(heard);
                });
                let _ = said.unbounded_send(Heard::Over(brief));
            });
        if spawned.is_err() {
            self.today.state = State::Failed(AiError::Provider);
            return cx.notify();
        }
        let hearing = cx.spawn(async move |this, cx| {
            while let Some(heard) = heard.next().await {
                if this
                    .update(cx, |this, cx| this.hear_today(heard, cx))
                    .is_err()
                {
                    break;
                }
            }
        });
        self.today.mail = None;
        self.today.undo = None;
        self.today.state = State::Preparing {
            read: Vec::new(),
            thinking: false,
            started: Instant::now(),
            by_itself,
            _stop: StopOnDrop(cancel),
            _hearing: hearing,
        };
        cx.notify();
    }

    fn hear_today(&mut self, heard: Heard, cx: &mut Context<Self>) {
        let State::Preparing {
            read,
            thinking,
            by_itself,
            ..
        } = &mut self.today.state
        else {
            return;
        };
        let by_itself = *by_itself;
        match heard {
            Heard::Read(subject) => read.push(subject.into()),
            Heard::Thinking => *thinking = true,
            Heard::Over(Ok(mut brief)) => {
                brief.put_away = self.today.put_away();
                self.today.plan.day = brief.day;
                self.today.brief = Some(brief);
                self.today.more = false;
                self.today.cursor = None;
                self.today.state = State::Rest;
                self.keep_today_plan(cx);
                self.keep_today(cx);
                self.today.to_show = by_itself;
                self.show_prepared(cx);
            }
            Heard::Over(Err(error)) => {
                self.today.state = State::Failed(error);
                let day = self.today_date();
                let times = match self.today.tries {
                    (Some(tried), times, _) if tried == day => times + 1,
                    _ => 1,
                };
                self.today.tries = (Some(day), times, Some(Instant::now()));
            }
        }
        cx.notify();
    }

    /// Whether `mail` is the email `item` is about. The sample's have no ids.
    fn is_todays(&self, mail: &Mail, item: &Item) -> bool {
        match mail.id.as_deref() {
            Some(id) => {
                self.account_of(mail) == item.account
                    && mail::thread_of_row(id) == mail::thread_of_row(&item.thread)
            }
            None => self.is_demo() && mail.subject == item.subject,
        }
    }

    fn todays_row(&self, item: &Item) -> Option<usize> {
        self.mails
            .iter()
            .position(|mail| self.is_todays(mail, item))
    }

    /// Before each frame: follows what happened to the open email and to those the list
    /// took away, so the page always says what is left.
    pub(super) fn settle_today(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self
            .today
            .undo
            .as_ref()
            .is_some_and(|undo| undo.at.elapsed() >= UNDO)
        {
            self.today.undo = None;
        }
        if !self.today.open {
            return;
        }
        let Some(mut brief) = self.today.brief.take() else {
            return;
        };
        let mut changed = false;
        // Undone in the list: back on the page.
        for item in &mut brief.items {
            if item.gone == Some(Gone::Listed)
                && self.todays_row(item).is_some_and(|row| !self.done[row])
            {
                item.gone = None;
                changed = true;
            }
        }
        if let Some(mut mail) = self.today.mail.take()
            && let Some(item) = brief.items.get_mut(mail.item)
        {
            let here = !self.reader_idle
                && !self.list_fills()
                && self
                    .mails
                    .get(self.selected)
                    .is_some_and(|m| self.is_todays(m, item))
                && !self.done[self.selected];
            if here {
                if !mail.shown {
                    mail.shown = true;
                    match mail.then {
                        Then::Read => {}
                        Then::Reply => cx.defer_in(window, |this, _, cx| {
                            this.open_compose(ComposeKind::Reply, cx)
                        }),
                        Then::Snooze => cx.defer_in(window, |this, window, cx| {
                            this.open_snooze(None, window, cx)
                        }),
                    }
                }
                // Answered: its latest message is the user's own now.
                let answered = item.section == Part::Needs
                    && self.mails.get(self.selected).is_some_and(|m| {
                        m.loaded
                            && m.header.date_ms > item.at_ms
                            && !m.header.draft
                            && self
                                .own_addresses(&item.account)
                                .iter()
                                .any(|own| own.eq_ignore_ascii_case(&m.header.from.address))
                    });
                if answered && item.gone.is_none() {
                    item.gone = Some(Gone::Said);
                    changed = true;
                }
                self.today.mail = Some(mail);
            } else if !mail.shown {
                self.today.mail = Some(mail);
            } else {
                if self.todays_row(item).is_some_and(|row| self.done[row]) {
                    item.gone = Some(Gone::Listed);
                    changed = true;
                }
                self.reader_idle = true;
                self.show_list(true, cx);
            }
        }
        self.today.brief = Some(brief);
        if changed {
            self.keep_today(cx);
        }
    }

    /// Opens the email a line is about beside the page. One its mailbox does not list opens
    /// in a window of its own.
    fn open_todays(&mut self, index: usize, then: Then, cx: &mut Context<Self>) {
        let Some(item) = self
            .today
            .brief
            .as_ref()
            .and_then(|brief| brief.items.get(index))
            .cloned()
        else {
            return;
        };
        self.today.cursor = Some(index);
        if self.compose.is_some() {
            return self.open_todays_window(item, cx);
        }
        let asked = Instant::now();
        self.today.mail = Some(Opened {
            item: index,
            then,
            shown: false,
            asked,
        });
        self.reader_idle = true;
        self.today.going = true;
        if self.is_demo() {
            if let Some(row) = self.todays_row(&item) {
                self.open(row);
                self.open_selected(cx);
                self.show_list(false, cx);
            }
        } else if item.section == Part::Waiting {
            self.show_space_of(&item.account, cx);
            let view = if item.account == self.account_id {
                View::Sent
            } else {
                View::every(View::Sent)
            };
            if self.mailbox != view {
                self.select_mailbox_now(view, cx);
            }
            if !self.open_listed(&item.account, &item.thread, cx) {
                self.open_when_listed = Some(mailbox::Wanted {
                    account: item.account.clone(),
                    id: item.thread.clone(),
                    listings: mailbox::Wanted::LISTINGS,
                });
                if !self.fetching() {
                    self.refresh(cx);
                }
            }
        } else {
            self.open_thread(format!("acct:{}:{}", item.account, item.thread), cx);
        }
        self.today.going = false;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(OPENING).await;
            this.update(cx, |this, cx| {
                let waits = this
                    .today
                    .mail
                    .as_ref()
                    .is_some_and(|mail| mail.asked == asked && !mail.shown);
                if waits && this.today.open {
                    this.today.mail = None;
                    this.open_when_listed = None;
                    this.open_todays_window(item, cx);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    fn open_todays_window(&mut self, item: Item, cx: &mut Context<Self>) {
        let Some(client) = self.client_for(Some(&item.account)) else {
            self.say_failure(t!("actions-account-offline"));
            return cx.notify();
        };
        let found = cx.background_spawn(async move {
            let summary = client.summary(&item.thread, false).ok()?;
            let mut row = Row::from_summary(summary);
            row.account = Some(item.account);
            Some(row)
        });
        cx.spawn(async move |this, cx| {
            let found = found.await;
            this.update(cx, |this, cx| {
                match found {
                    Some(row) => this.open_mail_window(Mail::from(row), cx),
                    None => this.say_failure(t!("system-link-not-found")),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn close_todays(&mut self, cx: &mut Context<Self>) {
        self.reader_idle = true;
        self.show_list(true, cx);
        cx.notify();
    }

    /// Takes a line off the page, and with `archive` its email out of the inbox. An email
    /// the user waits on is in no inbox: only its line goes.
    fn put_away_todays(&mut self, index: usize, archive: bool, cx: &mut Context<Self>) {
        let order = self.todays_brief().map(Brief::order).unwrap_or_default();
        let Some(item) = self
            .today
            .brief
            .as_ref()
            .and_then(|brief| brief.items.get(index))
            .filter(|item| item.gone.is_none())
            .cloned()
        else {
            return;
        };
        let archived = archive && item.section != Part::Waiting && !self.is_demo();
        if archived && self.client_for(Some(&item.account)).is_none() {
            self.say_failure(t!("actions-account-offline"));
            return cx.notify();
        }
        if self.today.mail.as_ref().is_some_and(|m| m.item == index) {
            self.today.mail = None;
            self.close_todays(cx);
        }
        let mut history = None;
        if archived {
            let before = self.history.len();
            self.answer_notification(
                Some(item.account.clone()),
                item.thread.clone(),
                crate::integration::NoteAction::Archive,
                cx,
            );
            history = Some(self.history.len()).filter(|now| *now > before);
        }
        if let Some(item) = self
            .today
            .brief
            .as_mut()
            .and_then(|brief| brief.items.get_mut(index))
        {
            item.gone = Some(if history.is_some() {
                Gone::Listed
            } else {
                Gone::Said
            });
        }
        // The keys go on to the next line.
        if self.today.cursor == Some(index) {
            self.today.cursor = order
                .iter()
                .position(|i| *i == index)
                .and_then(|at| order.get(at + 1).or(order.get(at.checked_sub(1)?)))
                .copied();
        }
        self.today.undo = Some(Undone {
            item: index,
            archived,
            history,
            at: Instant::now(),
        });
        self.keep_today(cx);
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(UNDO + Duration::from_millis(50))
                .await;
            this.update(cx, |_, cx| cx.notify()).ok();
        })
        .detach();
    }

    /// Puts back the line last taken off, and its email. Whether there was one.
    pub(super) fn undo_today(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.today.open {
            return false;
        }
        let Some(undo) = self.today.undo.take() else {
            return false;
        };
        let Some(item) = self
            .today
            .brief
            .as_mut()
            .and_then(|brief| brief.items.get_mut(undo.item))
        else {
            return false;
        };
        item.gone = None;
        let (account, thread) = (item.account.clone(), item.thread.clone());
        if undo.archived {
            if undo.history == Some(self.history.len()) {
                self.undo(cx);
            } else if let Some(client) = self.client_for(Some(&account)) {
                self.sync_thread(client, account, thread, mail::Change::Unarchive, false, cx);
            }
        }
        self.keep_today(cx);
        cx.notify();
        true
    }

    /// J and K on the page: the next line lit, or opened when one is open beside it.
    /// Whether the page had the keys.
    pub(super) fn step_today(&mut self, delta: isize, cx: &mut Context<Self>) -> bool {
        if !self.today.open {
            return false;
        }
        let order = self.todays_brief().map(Brief::order).unwrap_or_default();
        if order.is_empty() || !matches!(self.today.state, State::Rest) {
            return true;
        }
        let next = match self
            .today
            .cursor
            .and_then(|cursor| order.iter().position(|i| *i == cursor))
        {
            Some(at) => keyboard::step(at, delta, order.len()),
            None => 0,
        };
        if self.today.beside() {
            if self.today.cursor != Some(order[next]) {
                self.open_todays(order[next], Then::Read, cx);
            }
        } else {
            self.today.cursor = Some(order[next]);
        }
        true
    }

    /// A key for the line lit, on the page alone. Whether the page had the keys; beside an
    /// open email they are the email's.
    pub(super) fn act_on_today(&mut self, act: Act, cx: &mut Context<Self>) -> bool {
        if !self.today.covers() || self.palette || self.pane == Pane::Sidebar {
            return false;
        }
        if let Some(index) = self
            .today
            .cursor
            .filter(|i| self.todays_brief().is_some_and(|b| b.order().contains(i)))
        {
            match act {
                Act::Open => self.open_todays(index, Then::Read, cx),
                Act::Reply => self.open_todays(index, Then::Reply, cx),
                Act::Snooze => self.open_todays(index, Then::Snooze, cx),
                Act::Done => self.put_away_todays(index, true, cx),
            }
        }
        true
    }

    /// The page, and beside it the email opened from it.
    pub(super) fn today_view(
        &mut self,
        t: &Theme,
        reader: AnyElement,
        cx: &mut Context<Self>,
    ) -> Div {
        let beside = self.today.beside();
        let whole = div().flex().flex_1().min_w(dp(0.)).h_full().bg(t.surface);
        if beside && self.no_split() {
            return whole.child(reader);
        }
        let page = self.today_page(t, beside, cx);
        whole
            .child(
                div()
                    .h_full()
                    .map(|d| {
                        if beside {
                            d.flex_none()
                                .w(dp(self.list_shown()))
                                .border_r_1()
                                .border_color(t.border)
                        } else {
                            d.flex_1().min_w(dp(0.))
                        }
                    })
                    .child(page),
            )
            .when(beside, |d| {
                d.child(div().flex_1().min_w(dp(0.)).h_full().child(reader))
            })
    }

    fn today_page(&self, t: &Theme, half: bool, cx: &mut Context<Self>) -> AnyElement {
        let (window_w, height) = self.frame.map_or((1200., 800.), |f| {
            (from_screen(f.size.width), from_screen(f.size.height))
        });
        let width = if half {
            self.list_shown()
        } else {
            window_w - self.sidebar_width(0.)
        };
        // One column where two would be too narrow.
        let one = half || width < 860.;
        let brief = self
            .todays_brief()
            .filter(|_| matches!(self.today.state, State::Rest));
        let over = brief.is_some_and(|b| b.left(Part::Needs).next().is_none());
        let full = brief.is_some_and(Brief::is_through) && !half && !self.today.more;
        div()
            .id("today")
            .role(Role::Main)
            .aria_label(t!("today-title"))
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .bg(t.surface)
            .child(self.today_sky(t, brief, over, full, half, one, width, height, cx))
            .when(!full, |d| {
                d.child(
                    div()
                        .id("today-page")
                        .flex_1()
                        .min_h(dp(0.))
                        .overflow_y_scroll()
                        .track_scroll(&self.today.scroll)
                        .child(self.today_body(t, brief, one, half, cx)),
                )
            })
            .children(self.today_undo_pill(t, cx))
            .into_any_element()
    }

    #[allow(clippy::too_many_arguments)]
    fn today_sky(
        &self,
        t: &Theme,
        brief: Option<&Brief>,
        over: bool,
        full: bool,
        half: bool,
        one: bool,
        width: f32,
        height: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let people = brief.map_or(0, Brief::people);
        // It opens a little with each email dealt with, and with none left makes room for the
        // rest: the lines are what the page is for.
        let dealt = brief.map_or(0, Brief::dealt_with).min(3) as f32;
        let tall = if full {
            height
        } else if over {
            (height * 0.15).clamp(112., 140.).round()
        } else {
            ((height * 0.2).clamp(150., 190.) + 8. * dealt).round()
        };
        // Grows from the height it had, but at once when the window or the panes change.
        let (from, to, moves) = self.today.sky.get();
        let key = (tall, height);
        let (from, moves) = if to == key.0 {
            (from, moves)
        } else if brief.is_some() && to > 0. && !half && !crate::system::reduces_motion() {
            (to, moves + 1)
        } else {
            (tall, moves)
        };
        self.today.sky.set((from, tall, moves));

        let mut seed = 7u32;
        let mut rnd = move || {
            seed = (seed.wrapping_mul(9301).wrapping_add(49297)) % 233280;
            seed as f32 / 233280.
        };
        let stars = (0..48).map(|_| {
            let (x, y, a) = (
                rnd(),
                rnd() * if full { 0.42 } else { 0.84 },
                0.2 + rnd() * 0.6,
            );
            div()
                .absolute()
                .left(relative(x))
                .top(relative(y))
                .size(dp(if a > 0.7 { 2.5 } else { 1.5 }))
                .rounded_full()
                .bg(c(0xffffff, a * 0.45))
        });
        let size = if one { 72. } else { 104. };
        let across = if full {
            0.5
        } else if half {
            0.82
        } else {
            0.8
        };
        // Under the horizon until there is a day to show; it comes up as the mail is read.
        let low = tall + 60. + size / 2.;
        let up = if full {
            height * HORIZON * 0.5 + 12.
        } else {
            tall * 0.5
        };
        let sun =
            |top: f32| {
                div()
                    .absolute()
                    .left(relative(across))
                    .top(dp(top - size / 2.))
                    .child(div().absolute().left(dp(-size / 2.)).size(dp(size)).child(
                        body_at_rest(crate::daylight::Body::Sun, 1., c(0xffffff, 1.)),
                    ))
            };
        let sun = match &self.today.state {
            State::Preparing { started, .. } if !crate::system::reduces_motion() => {
                let _ = started;
                sun(low)
                    .with_animation(
                        "today-sunrise",
                        Animation::new(Duration::from_secs(20))
                            .with_easing(|x| 1. - (1. - x).powi(3)),
                        move |d, x| d.top(dp(low + (up - low) * x - size / 2.)),
                    )
                    .into_any_element()
            }
            _ if brief.is_some() => sun(up).into_any_element(),
            _ => sun(low).into_any_element(),
        };

        let date = overline(
            crate::i18n::upper(&crate::when::day(self.today_date(), crate::when::FULL_DAY)),
            c(0xffffff, 0.62),
        );
        let nothing = brief.is_some_and(|b| b.items.iter().all(|i| i.section != Part::Needs));
        let words = match (&self.today.state, brief) {
            (State::Preparing { .. }, _) => t!("today-headline-reading"),
            (State::Failed(_), _) => t!("today-headline-failed"),
            (_, Some(_)) if people > 0 => t!("today-headline", count = people),
            (_, Some(_)) if full && nothing => t!("today-nothing"),
            (_, Some(_)) if full => t!("today-all-done"),
            (_, Some(_)) if nothing => t!("today-nothing"),
            (_, Some(_)) => t!("today-headline-over"),
            _ => t!("today-headline-home"),
        };
        let headline = |words: SharedString, size: f32, line: f32| {
            div()
                .id("today-headline")
                .role(Role::Heading)
                .aria_level(1)
                .aria_label(words.clone())
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(dp(size))
                .line_height(dp(line))
                .text_color(c(0xffffff, 1.))
                .child(words)
        };
        let sky = div()
            .relative()
            .flex_none()
            .w_full()
            .overflow_hidden()
            .bg(c(SKY, 1.))
            .children(AURORA.map(|(_, angle, color, alpha, end)| {
                div()
                    .absolute()
                    .inset_0()
                    .bg(fade(angle, color, alpha, end))
            }))
            .children(stars)
            .child(sun)
            .map(|d| {
                if full {
                    d.child(
                        horizon_line()
                            .absolute()
                            .left_0()
                            .right_0()
                            .top(relative(HORIZON)),
                    )
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .right_0()
                            .top(dp(112.))
                            .flex()
                            .justify_center()
                            .child(date),
                    )
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .right_0()
                            .top(dp(height * HORIZON + 44.))
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(dp(8.))
                            .child(headline(words, 20., 26.))
                            .child(
                                div()
                                    .id("today-more")
                                    .a11y_button(t!("today-rest"))
                                    .cursor_pointer()
                                    .press_soft()
                                    .text_size(dp(13.))
                                    .line_height(dp(20.))
                                    .border_b_1()
                                    .border_color(c(0xffffff, 0.4))
                                    .text_color(c(0xffffff, 1.))
                                    .child(t!("today-rest"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.today.more = true;
                                        cx.notify();
                                    })),
                            ),
                    )
                } else {
                    let (side, foot, size, line) = if one {
                        (24., 22., 23., 29.)
                    } else {
                        (48., 30., 32., 39.)
                    };
                    let most = if one { width * 0.64 } else { 460. };
                    d.child(horizon_line().absolute().left_0().right_0().bottom_0())
                        .child(
                            div()
                                .absolute()
                                .left(dp(side))
                                .bottom(dp(foot))
                                .max_w(dp(most))
                                .flex()
                                .flex_col()
                                .gap(dp(10.))
                                .child(date)
                                .child(headline(words, size, line)),
                        )
                }
            })
            .child(self.today_bar(t, brief, cx));
        if from == tall {
            sky.h(dp(tall)).into_any_element()
        } else {
            sky.with_animation(
                ("today-sky", moves),
                Animation::new(SKY_MOVES).with_easing(|x| 1. - (1. - x).powi(4)),
                move |d, x| d.h(dp(from + (tall - from) * x)),
            )
            .into_any_element()
        }
    }

    /// The top right of the sky: when the day was prepared, again, and the question panel.
    fn today_bar(&self, t: &Theme, brief: Option<&Brief>, cx: &mut Context<Self>) -> Div {
        let tool = |id: &'static str, name: &'static str, tip: SharedString, key: SharedString| {
            div()
                .id(id)
                .role(Role::Button)
                .labelled_tip(t.dark, tip, key)
                .flex()
                .items_center()
                .justify_center()
                .size(dp(30.))
                .rounded(dp(8.))
                .cursor_pointer()
                .hover(|s| s.bg(c(0xffffff, 0.14)))
                .active(|s| s.bg(c(0xffffff, 0.2)))
                .child(icon(name, 16., c(0xffffff, 0.8)))
        };
        div()
            .absolute()
            .top(dp(10.))
            .right(dp(12.))
            .flex()
            .items_center()
            .gap(dp(2.))
            .children(brief.map(|brief| {
                let ready = crate::when::millis(brief.ready_ms, crate::when::TIME);
                let time = if self.is_demo() {
                    crate::when::clock(9, 48, crate::when::TIME)
                } else {
                    ready
                };
                meta(t!("today-ready-at", time = time), c(0xffffff, 0.62)).pr(dp(4.))
            }))
            .when(brief.is_some(), |d| {
                d.child(
                    tool("today-again", "reload", t!("today-again"), "".into())
                        .on_click(cx.listener(|this, _, _, cx| this.prepare_today(false, cx))),
                )
            })
    }

    fn today_body(
        &self,
        t: &Theme,
        brief: Option<&Brief>,
        one: bool,
        half: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let frame = |d: Div| {
            if one {
                d.flex().flex_col().gap(dp(22.)).px(dp(24.)).py(dp(20.))
            } else {
                d.flex()
                    .items_start()
                    .gap(dp(56.))
                    .px(dp(48.))
                    .pt(dp(26.))
                    .pb(dp(30.))
                    .max_w(dp(1180.))
            }
        };
        let Some(brief) = brief else {
            return frame(div()).child(
                div()
                    .w_full()
                    .max_w(dp(620.))
                    .child(self.today_before(t, cx)),
            );
        };
        let needs = self.today_section(t, brief, Part::Needs, !half, cx);
        let waiting = self.today_section(t, brief, Part::Waiting, false, cx);
        let know = self.today_section(t, brief, Part::Know, false, cx);
        let rest = self.today_rest(t, brief, cx);
        if one {
            return frame(div())
                .children(needs)
                .children(waiting)
                .children(know)
                .child(rest);
        }
        let column = || div().flex().flex_col().gap(dp(24.)).min_w(dp(0.));
        // With nothing left to do, what is waited for takes the wide column.
        let (wide, narrow) = if needs.is_some() {
            (needs, vec![waiting, know])
        } else {
            (waiting, vec![know])
        };
        frame(div())
            .child(
                column()
                    .flex_basis(relative(0.6))
                    .flex_grow(1.)
                    .flex_shrink(1.)
                    .children(wide)
                    .child(rest),
            )
            .child(
                column()
                    .flex_basis(relative(0.4))
                    .flex_grow(1.)
                    .flex_shrink(1.)
                    .children(narrow.into_iter().flatten()),
            )
    }

    fn today_heading(&self, t: &Theme, words: SharedString) -> Div {
        div()
            .text_size(dp(13.))
            .line_height(dp(18.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(t.text3)
            .child(words)
    }

    fn today_section(
        &self,
        t: &Theme,
        brief: &Brief,
        section: Part,
        big: bool,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let title = match section {
            Part::Needs => t!("today-needs"),
            Part::Waiting => t!("today-waiting"),
            Part::Know => t!("today-know"),
        };
        let rows: Vec<AnyElement> = brief
            .left(section)
            .map(|(index, item)| self.today_row(t, index, item, big, cx))
            .collect();
        (!rows.is_empty()).then(|| {
            div()
                .flex()
                .flex_col()
                .child(self.today_heading(t, title).pb(dp(4.)))
                .children(rows)
        })
    }

    fn today_row(
        &self,
        t: &Theme,
        index: usize,
        item: &Item,
        big: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let open = self.today.mail.as_ref().is_some_and(|m| m.item == index);
        let lit = open || self.today.cursor == Some(index);
        let face = Mail {
            initials: crate::data::initials(&item.who).into(),
            tone: crate::data::tone_of(&item.address, &item.who),
            row: Row {
                sender: item.who.clone(),
                sender_address: item.address.clone(),
                ..Row::default()
            }
            .into(),
            ..Mail::default()
        };
        // The person first, in bold, where the line starts with them.
        let named = item.line.starts_with(&item.who);
        let bold = named.then(|| {
            (
                0..item.who.len(),
                HighlightStyle {
                    font_weight: Some(FontWeight::SEMIBOLD),
                    ..Default::default()
                },
            )
        });
        let line = StyledText::new(item.line.clone()).with_highlights(bold);
        let time: SharedString = if item.section == Part::Waiting {
            let now = if self.is_demo() {
                sample_now()
            } else {
                chrono::Utc::now().timestamp_millis()
            };
            t!("today-days", count = ((now - item.at_ms) / DAY).max(1))
        } else if self.is_demo() {
            self.todays_row(item)
                .map(|row| self.mails[row].time.clone())
                .unwrap_or_default()
        } else {
            crate::data::format_time(item.at_ms).0.into()
        };
        let group: SharedString = format!("today-line-{index}").into();
        let tool = |id: &'static str, name: &'static str, tip: SharedString| {
            icon_button(t, name)
                .id((id, index))
                .press(t)
                .role(Role::Button)
                .labelled_tip(t.dark, tip, "")
        };
        let tools = div()
            .absolute()
            .right(dp(-6.))
            .top_0()
            .bottom_0()
            .flex()
            .items_center()
            .child(
                tool("today-reply", "reply", t!("today-action-reply")).on_click(cx.listener(
                    move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.open_todays(index, Then::Reply, cx)
                    },
                )),
            )
            .when(item.section != Part::Waiting, |d| {
                d.child(
                    tool("today-snooze", "clock", t!("today-action-snooze")).on_click(cx.listener(
                        move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.open_todays(index, Then::Snooze, cx)
                        },
                    )),
                )
            })
            .child(
                tool("today-done", "done", t!("today-action-done")).on_click(cx.listener(
                    move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.put_away_todays(index, true, cx)
                    },
                )),
            )
            .child(
                tool("today-hide", "eye-off", t!("today-action-hide")).on_click(cx.listener(
                    move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.put_away_todays(index, false, cx)
                    },
                )),
            );
        div()
            .id(("today-line", index))
            .group(group.clone())
            .role(Role::Button)
            .aria_label(item.line.clone())
            .flex()
            .gap(dp(14.))
            .px(dp(12.))
            .py(dp(11.))
            .mx(dp(-12.))
            .rounded(dp(12.))
            .cursor_pointer()
            .map(|d| {
                if lit {
                    d.bg(t.selected)
                } else {
                    d.hover(|s| s.bg(t.hover))
                }
            })
            .child(self.sender_avatar(&face, false, 30.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(dp(0.))
                    .child(
                        div()
                            .text_size(dp(if big { 16. } else { 14. }))
                            .line_height(dp(if big { 24. } else { 21. }))
                            .text_color(t.text)
                            .child(line),
                    )
                    .child(
                        div()
                            .relative()
                            .flex()
                            .items_center()
                            .gap(dp(8.))
                            .h(dp(26.))
                            .mb(dp(-4.))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(dp(0.))
                                    .truncate()
                                    .text_size(dp(13.))
                                    .text_color(t.text3)
                                    .child(item.subject.clone()),
                            )
                            // The time, or under the pointer what can be done: both in the
                            // room the buttons take, so nothing moves.
                            .child(
                                div()
                                    .relative()
                                    .flex_none()
                                    .h_full()
                                    .min_w(dp(if item.section == Part::Waiting {
                                        90.
                                    } else {
                                        120.
                                    }))
                                    .flex()
                                    .items_center()
                                    .justify_end()
                                    .child(
                                        mono(time, t.text3)
                                            .when(lit, |d| d.invisible())
                                            .group_hover(group.clone(), |s| s.invisible()),
                                    )
                                    .child(tools.map(|d| {
                                        if lit {
                                            d
                                        } else {
                                            d.invisible().group_hover(group, |s| s.visible())
                                        }
                                    })),
                            ),
                    ),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.open_todays(index, Then::Read, cx);
            }))
            .into_any_element()
    }

    /// What is only counted, what could not be read, and when it is prepared.
    fn today_rest(&self, t: &Theme, brief: &Brief, cx: &mut Context<Self>) -> Div {
        let mut lines: Vec<SharedString> = Vec::new();
        if brief.newsletters > 0 {
            lines.push(t!("today-newsletters", count = brief.newsletters));
        }
        if brief.others > 0 {
            lines.push(t!("today-others", count = brief.others));
        }
        if lines.is_empty() {
            lines.push(t!("today-rest-none"));
        }
        lines.extend(
            brief
                .missing
                .iter()
                .map(|account| t!("today-missing", account = account.as_str())),
        );
        let mode = match self.today.plan.mode {
            Some(Mode::EveryMorning) => Some(t!("today-mode-morning")),
            Some(Mode::WhenOpened) => Some(t!("today-mode-opened")),
            None => None,
        };
        let small = |words: SharedString| {
            div()
                .text_size(dp(13.))
                .line_height(dp(20.))
                .text_color(t.text2)
                .child(words)
        };
        div()
            .flex()
            .flex_col()
            .child(self.today_heading(t, t!("today-rest")).pb(dp(4.)))
            .children(lines.into_iter().map(small))
            .children(mode.map(|mode| {
                div()
                    .flex()
                    .flex_wrap()
                    .gap(dp(5.))
                    .pt(dp(10.))
                    .child(small(mode).text_color(t.text3))
                    .child(
                        small(t!("today-change"))
                            .id("today-change")
                            .a11y_button(t!("today-change"))
                            .cursor_pointer()
                            .press_soft()
                            .text_color(t.violet)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.today.state = State::Asking;
                                cx.notify();
                            })),
                    )
            }))
    }

    /// The page before there is a day to show: the question, the wait, what went wrong.
    fn today_before(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let settings = ai_settings::load();
        let words = |text: SharedString, color: Hsla| {
            div()
                .text_size(dp(14.))
                .line_height(dp(22.))
                .text_color(color)
                .child(text)
        };
        match &self.today.state {
            State::Asking => {
                let agreed = self.today.plan.agreed(&settings).is_some();
                let what = if settings.stays_local() {
                    t!("today-notice-local")
                } else {
                    t!("today-notice", provider = settings_ai::where_to(&settings))
                };
                let answer = |id: &'static str, kind, label: SharedString| {
                    button(t, kind, &label, None)
                        .id(id)
                        .a11y_button(label.clone())
                        .press_soft()
                };
                let off = if agreed {
                    answer("today-off", ButtonKind::Ghost, t!("today-turn-off")).on_click(
                        cx.listener(|this, _, _, cx| {
                            this.today.brief = None;
                            this.today.plan.day = NaiveDate::default();
                            if let Some(store) = this.today.store.clone() {
                                cx.background_spawn(async move { store.remove(RECORD) })
                                    .detach();
                            }
                            this.agree_today(None, cx)
                        }),
                    )
                } else {
                    answer("today-cancel", ButtonKind::Ghost, t!("today-cancel")).on_click(
                        cx.listener(|this, _, _, cx| {
                            this.today.state = State::Rest;
                            cx.notify();
                        }),
                    )
                };
                ai_ui::consent(
                    t,
                    "today",
                    format!("{what}\n{}", t!("today-notice-when")).into(),
                    vec![
                        answer(
                            "today-every-morning",
                            ButtonKind::Primary,
                            t!("today-every-morning"),
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.agree_today(Some(Mode::EveryMorning), cx)
                        })),
                        answer(
                            "today-when-opened",
                            ButtonKind::Secondary,
                            t!("today-when-opened"),
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.agree_today(Some(Mode::WhenOpened), cx)
                        })),
                        off,
                    ],
                )
                .into_any_element()
            }
            State::Preparing { read, thinking, .. } => {
                let now = if *thinking {
                    t!("today-thinking")
                } else {
                    t!("today-starting")
                };
                let from = read.len().saturating_sub(5);
                div()
                    .flex()
                    .flex_col()
                    .gap(dp(12.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(dp(10.))
                            .child(crate::ui::ai_working(
                                t,
                                words(now.clone(), t.text2)
                                    .id("today-working")
                                    .role(Role::Status)
                                    .aria_label(now),
                            ))
                            .child(
                                button(t, ButtonKind::Ghost, &t!("today-stop"), None)
                                    .id("today-stop")
                                    .a11y_button(t!("today-stop"))
                                    .press_soft()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.today.state = State::Rest;
                                        // Not started again by itself today.
                                        this.today.tries = (Some(this.today_date()), TRIES, None);
                                        cx.notify();
                                    })),
                            ),
                    )
                    .children(read[from..].iter().map(|subject| {
                        div()
                            .flex()
                            .items_center()
                            .gap(dp(8.))
                            .child(icon("mail-open", 14., t.text3))
                            .child(
                                meta(t!("today-read", subject = subject.as_ref()), t.text2)
                                    .flex_1()
                                    .min_w(dp(0.))
                                    .truncate(),
                            )
                    }))
                    .into_any_element()
            }
            State::Failed(error) => crate::ui::error_callout(
                t,
                &settings_ai::error_text(*error),
                Some(
                    button(t, ButtonKind::Secondary, &t!("today-try-again"), None)
                        .id("today-try-again")
                        .a11y_button(t!("today-try-again"))
                        .press_soft()
                        .on_click(cx.listener(|this, _, _, cx| this.prepare_today(false, cx)))
                        .into_any_element(),
                ),
            ),
            State::Rest => div()
                .flex()
                .child(
                    button(t, ButtonKind::Primary, &t!("today-prepare"), None)
                        .id("today-prepare")
                        .a11y_button(t!("today-prepare"))
                        .press_soft()
                        .on_click(cx.listener(|this, _, _, cx| {
                            if this.today.plan.agreed(&ai_settings::load()).is_some() {
                                this.prepare_today(false, cx);
                            } else {
                                this.today.state = State::Asking;
                                cx.notify();
                            }
                        })),
                )
                .into_any_element(),
        }
    }

    fn today_undo_pill(&self, t: &Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        let undo = self.today.undo.as_ref()?;
        let words = if undo.archived || self.is_demo() {
            t!("today-said-done")
        } else {
            t!("today-said-hidden")
        };
        Some(
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom(dp(20.))
                .flex()
                .justify_center()
                .child(
                    div()
                        .id("today-undo-pill")
                        .role(Role::Status)
                        .aria_label(words.clone())
                        .occlude()
                        .flex()
                        .items_center()
                        .gap(dp(12.))
                        .pl(dp(16.))
                        .pr(dp(6.))
                        .py(dp(6.))
                        .rounded(dp(12.))
                        .bg(t.raised)
                        .border_1()
                        .border_color(t.border_strong)
                        .shadow(vec![shadow(t.shadow, 12., 32., 0.)])
                        .child(words)
                        .child(
                            button(t, ButtonKind::Ghost, &t!("today-undo"), None)
                                .id("today-undo")
                                .a11y_button(t!("today-undo"))
                                .press_soft()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.undo_today(cx);
                                })),
                        ),
                )
                .into_any_element(),
        )
    }

    /// Closes the email open beside the page: the reader toolbar's last button.
    pub(super) fn today_close_button(
        &self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        self.today.beside().then(|| {
            icon_button(t, "x")
                .id("today-close")
                .press(t)
                .role(Role::Button)
                .labelled_tip(t.dark, t!("today-close-email"), "")
                .on_click(cx.listener(|this, _, _, cx| this.close_todays(cx)))
                .into_any_element()
        })
    }

    /// Screenshots: `NIMBRA_SCREEN=today`, and `today-ask`, `today-wait`, `today-failed`,
    /// `today-home`, `today-done` (one dealt with), `today-over` or `today-mail`.
    pub(super) fn show_sample_today(&mut self, screen: &str, cx: &mut Context<Self>) {
        let Some(step) = screen.strip_prefix("today") else {
            return;
        };
        self.today.brief = Some(sample());
        self.today.plan.mode = Some(Mode::EveryMorning);
        self.show_today(cx);
        match step {
            "-ask" => {
                self.today.plan = Plan::default();
                self.today.state = State::Asking;
            }
            "-home" => self.today.brief = None,
            "-failed" => self.today.state = State::Failed(AiError::Unreachable),
            "-wait" => {
                self.today.state = State::Preparing {
                    read: [
                        "Q4 launch plan, final review",
                        "Component audit",
                        "November payout",
                    ]
                    .map(SharedString::from)
                    .into(),
                    thinking: true,
                    started: Instant::now(),
                    by_itself: false,
                    _stop: StopOnDrop(Cancel::new()),
                    _hearing: Task::ready(()),
                }
            }
            "-done" => self.put_away_todays(0, true, cx),
            "-over" => {
                for index in 0..4 {
                    self.put_away_todays(index, true, cx);
                }
                self.today.undo = None;
            }
            "-mail" => self.open_todays(0, Then::Read, cx),
            _ => {}
        }
        cx.notify();
    }
}

/// What a key does to the line lit.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Act {
    Open,
    Reply,
    Snooze,
    Done,
}

/// Midday of the sample's day.
fn sample_now() -> i64 {
    NaiveDate::from_ymd_opt(2025, 11, 20)
        .and_then(|day| day.and_hms_opt(12, 0, 0))
        .map_or(0, |noon| noon.and_utc().timestamp_millis())
}

/// The sample inbox's brief.
fn sample() -> Brief {
    let item = |section, who: &str, line: &str, subject: &str, days: i64| Item {
        section,
        account: String::new(),
        thread: String::new(),
        who: who.into(),
        address: format!("{}@example.com", who.to_lowercase().replace(' ', ".")),
        line: format!("{who} {line}"),
        subject: subject.into(),
        at_ms: sample_now() - days * DAY,
        gone: None,
    };
    use Part::{Know, Needs, Waiting};
    Brief {
        day: NaiveDate::from_ymd_opt(2025, 11, 20).unwrap_or_default(),
        ready_ms: sample_now(),
        items: vec![
            item(
                Needs,
                "Mira Kovač",
                "needs your sign-off on the Q4 launch plan before Friday.",
                "Q4 launch plan, final review",
                0,
            ),
            item(
                Needs,
                "Daniel Osei",
                "is waiting for you to countersign contract v3. Your reply is already in Drafts.",
                "Contract v3",
                1,
            ),
            item(
                Needs,
                "Jonah Reyes",
                "found two focus ring problems in dark mode, and offers to pair on them tomorrow morning.",
                "Component audit",
                0,
            ),
            item(
                Needs,
                "Elena Brooks",
                "asks if the unread counts can be a touch quieter.",
                "Elena mentioned you",
                1,
            ),
            item(
                Waiting,
                "Ana Petrović",
                "hasn’t answered you about v2.",
                "Re: v2",
                3,
            ),
            item(
                Waiting,
                "Billing",
                "hasn’t sent the October invoice you asked for.",
                "October invoice",
                9,
            ),
            item(
                Know,
                "Google Calendar",
                "moved Design crit to today at 2:00 PM, in Studio B.",
                "Design crit moved",
                1,
            ),
            item(
                Know,
                "Stripe",
                "pays out €24,180.00 on Saturday.",
                "November payout",
                0,
            ),
            item(
                Know,
                "Ana Petrović",
                "booked the Lisbon flights. Everyone lands next Thursday.",
                "Lisbon offsite",
                0,
            ),
            item(
                Know,
                "Linear",
                "assigned you three issues.",
                "3 issues assigned",
                0,
            ),
        ],
        newsletters: 31,
        others: 23,
        missing: Vec::new(),
        put_away: Vec::new(),
    }
}

#[cfg(test)]
#[path = "today_tests.rs"]
mod tests;
