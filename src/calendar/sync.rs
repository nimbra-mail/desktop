//! Reading the calendars and telling their providers of changes. What was kept shows at
//! once, then what the provider says takes its place. A change waits out the Undo delay
//! first (`outbox`), as a message being sent does: nobody hears of one that is undone.

use std::collections::VecDeque;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use nimbra_core::calendar::moving::Halfway;
use nimbra_core::calendar::{self as core, Account, Config, Draft, Service, Times, Tokens, kept};
use nimbra_core::sending;
use nimbra_core::store::Store;

use super::changes::{Change, merged};
use super::outbox::{Entry, Outbox, Ready, Stage};
use super::reminders::{self, Reminded};
use super::*;
use crate::integration::MeetingAction;

/// How old what is on screen may get before it is read again, while it is looked at.
const FRESH: Duration = Duration::from_secs(5 * 60);
/// How soon a month that could not be read is asked for again: nothing of it may be here.
const SOON: Duration = Duration::from_secs(60);
/// How often the line of the time now moves, and the age is looked at.
const TICK: Duration = Duration::from_secs(20);
/// How often an event that is being changed is looked at again, to make it.
const IN_HAND: Duration = Duration::from_secs(1);
/// How old it may get while only the invitations to answer are shown of it.
const BEHIND: Duration = Duration::from_secs(15 * 60);
/// How far from today the calendar is read for an invitation in an email, in days: its date
/// is whatever its sender wrote.
pub(super) const FAR: i64 = 2 * 366;
/// And for how many of them: a file can have events all over the years.
const MOST_DAYS: usize = 8;

/// Why an account's calendars could not be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    SignedOut,
    Offline,
    /// The provider asked to slow down.
    Busy,
    /// There is no client to connect with in this copy of Nimbra.
    NoClient,
    Other,
}

impl Trouble {
    pub fn of(error: &anyhow::Error) -> Self {
        if error.is::<crate::mail::SignedOut>() {
            Trouble::SignedOut
        } else if error.is::<crate::mail::Offline>() {
            Trouble::Offline
        } else if error.is::<crate::mail::RateLimited>() {
            Trouble::Busy
        } else if error.is::<NoClient>() {
            Trouble::NoClient
        } else {
            Trouble::Other
        }
    }

    pub fn words(self) -> SharedString {
        match self {
            Trouble::SignedOut => t!("calendar-trouble-signed-out"),
            Trouble::Offline => t!("calendar-trouble-offline"),
            Trouble::Busy => t!("calendar-trouble-busy"),
            Trouble::NoClient => t!("calendar-trouble-no-client"),
            Trouble::Other => t!("calendar-trouble-other"),
        }
    }
}

#[derive(Debug)]
pub struct NoClient;

impl std::fmt::Display for NoClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("this build has no client for that provider")
    }
}

impl std::error::Error for NoClient {}

#[derive(Default)]
pub struct Sync {
    pub(super) providers: HashMap<String, Arc<dyn Provider>>,
    store: Option<Arc<Store>>,
    /// When each account's months were last asked for.
    pub(super) read_at: HashMap<(String, Month), Instant>,
    /// The months that could not be read of all their calendars, the last time.
    missed: HashSet<(String, Month)>,
    /// Accounts being read now, and the months to read of them after.
    reading: HashMap<String, Coming>,
    again: HashMap<String, BTreeSet<Month>>,
    /// The accounts read once more for an invitation that came since, and whether that is over.
    pub(super) looked: HashMap<Look, bool>,
    pub trouble: HashMap<String, Trouble>,
    /// How many changes each account's provider was told: what was asked for before the last
    /// one may not have it.
    told: HashMap<String, u64>,
    /// How many times each account was signed in to since launch: what was asked for before
    /// the last one is of another sign-in.
    signed_in: HashMap<String, u64>,
    /// Things done here since launch.
    done: u64,
    pub outbox: Outbox,
    line: Arc<Line>,
    /// Accounts removed here that were not told everything yet: forgotten once they are.
    parting: HashMap<String, Reach>,
    /// The new events that went at once, for the time they can be undone.
    made: Vec<Made>,
    /// Emails to the guests of an event that moves, until its provider has moved it.
    notes: Vec<(u64, Note)>,
    watching: bool,
    /// The accounts that answered, or could not, since launch or since the computer woke:
    /// before that, what is known of them may be of days ago.
    heard: HashSet<String>,
    reminded: Reminded,
    /// When `reminded` was last saved.
    reminded_saved: Option<Instant>,
    /// A meeting's notification that was answered before its calendar was read.
    note_answered: Option<(Instant, String, MeetingAction)>,
}

/// What an account is read for once more: the month of an invitation, for the email it is in.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Look {
    pub account: String,
    pub message: String,
    pub month: Month,
}

/// What is on its way of an account.
struct Coming {
    months: BTreeSet<Month>,
    /// How many changes its provider had been told by then.
    told: u64,
}

/// A new event nobody else hears of: it went to its provider at once, for the user to go on
/// with it, and Undo deletes it.
struct Made {
    serial: u64,
    label: SharedString,
    until: Instant,
    mail_undos: (usize, usize),
    event: Event,
}

/// An email that goes once the event it is about has moved, and not if it does not.
pub struct Note {
    pub about: EventKey,
    pub mail: Arc<Job>,
}

impl Sync {
    /// The serial of the next thing done, for its Undo pill.
    pub fn next_serial(&self) -> u64 {
        SERIALS + self.done + 1
    }

    fn told_to(&self, account: &str) -> u64 {
        self.told.get(account).copied().unwrap_or(0)
    }

    fn sign_in_of(&self, account: &str) -> u64 {
        self.signed_in.get(account).copied().unwrap_or(0)
    }

    fn is_older(&self, account: &str, month: Month, most: Duration) -> bool {
        // Signed out, or with no client, asking again soon would change nothing.
        let is_lost = matches!(
            self.trouble.get(account),
            Some(Trouble::SignedOut | Trouble::NoClient)
        );
        let of = (account.to_string(), month);
        let most = match self.missed.contains(&of) && !is_lost {
            true => most.min(SOON),
            false => most,
        };
        self.read_at.get(&of).is_none_or(|at| at.elapsed() >= most)
    }

    /// What is known here may be from before an email that came at `came`: its account is to
    /// be read for it, or is being.
    pub fn is_behind(&self, look: &Look, came: DateTime<Utc>) -> bool {
        if let Some(is_over) = self.looked.get(look) {
            return !is_over;
        }
        let read = self.read_at.get(&(look.account.clone(), look.month));
        read.is_none_or(|read| {
            let ago = chrono::Duration::from_std(read.elapsed()).unwrap_or_default();
            Utc::now() - ago < came + ON_ITS_WAY
        })
    }

    #[cfg(test)]
    pub fn is_without_notes(&self) -> bool {
        self.notes.is_empty()
    }

    pub fn is_reading(&self, account: &str) -> bool {
        self.reading.contains_key(account)
    }

    /// The account answered, or could not, since launch.
    pub fn has_heard(&self, account: &str) -> bool {
        self.heard.contains(account)
    }

    pub fn store(&self) -> Option<&Arc<Store>> {
        self.store.as_ref()
    }

    pub fn provider(&self, account: &str) -> Option<&Arc<dyn Provider>> {
        self.providers.get(account)
    }

    #[cfg(test)]
    pub fn set_provider(&mut self, account: &str, provider: Arc<dyn Provider>) {
        self.providers.insert(account.to_string(), provider);
    }

    /// Whether a change waits out the time to undo it.
    #[cfg(test)]
    pub fn is_holding(&self) -> bool {
        self.outbox.last_held().is_some()
    }
}

/// Puts over what the providers said what the user did since: the colours kept here, and the
/// changes not told yet.
pub fn show_done<'a>(
    prefs: &CalendarPrefs,
    changes: impl Iterator<Item = &'a Change>,
    agendas: &mut BTreeMap<String, Agenda>,
) {
    colors::show_kept(prefs, agendas);
    for change in changes {
        change.show(agendas);
    }
}

/// An event that could not be saved, as it was written.
pub struct Unsaved {
    pub event: Option<Event>,
    /// The account and the calendar it goes in.
    pub calendar: (String, String),
    pub draft: Draft,
    /// What was typed for a guest and is no address yet.
    pub typed: String,
}

/// What was asked of organizers, in the calendar's store.
const ASKED: &str = "asked";
/// What was changed and not told when Nimbra quit, there too.
const LEFT: &str = "left";
/// Which meetings were told of, there too.
const REMINDED: &str = "reminded";
/// How often that is saved while there is nothing new in it.
const REMINDED_SAVED: Duration = Duration::from_secs(5 * 60);
/// How long an answer to a meeting's notification waits for its calendar.
const NOTE_WAIT: Duration = Duration::from_secs(120);
/// How long quitting still waits for the calendar once the mail has gone.
const LAST_WORDS: Duration = Duration::from_secs(5);

/// How long an email can take to come: its date is when it was sent, and the calendar has the
/// invitation once it is there.
const ON_ITS_WAY: chrono::Duration = chrono::Duration::minutes(10);

/// The serials of the calendar's Undo pills, clear of the composers' and the assistants'.
const SERIALS: u64 = 1 << 49;

impl Nimbra {
    /// At launch, the accounts connected are read for the invitations waiting, which the
    /// sidebar counts, and for whether the user is free when one is opened.
    pub(in crate::app) fn start_calendar(&mut self, cx: &mut Context<Self>) {
        if self.calendar.is_connected() {
            self.read_calendars(cx);
        }
    }

    /// The months around what is looked at: today, the page, the day beside the mail, and
    /// the invitations in the email open.
    fn months_wanted(&self) -> BTreeSet<Month> {
        let days = self.calendar.days();
        let today = self.calendar.today();
        let near = |day: &NaiveDate| (*day - today).num_days().abs() <= FAR;
        [Some(today), days.first().copied(), days.last().copied()]
            .into_iter()
            .flatten()
            .chain([self.calendar.panel.day()])
            .chain(self.mail_days().into_iter().filter(near).take(MOST_DAYS))
            .flat_map(|day| Month::between(days_away(day, -7), days_away(day, 21)))
            .collect()
    }

    /// The months of the days the page shows, or of the day beside the mail.
    fn months_on_screen(&self) -> BTreeSet<Month> {
        let days = match self.calendar.open {
            true => self.calendar.days(),
            false => vec![self.calendar.panel.day()],
        };
        days.into_iter().map(Month::of).collect()
    }

    /// Reads every connected account around what is looked at, but for what was read a
    /// moment ago.
    pub(super) fn read_calendars(&mut self, cx: &mut Context<Self>) {
        self.read_calendars_older(FRESH, cx);
    }

    fn read_calendars_older(&mut self, than: Duration, cx: &mut Context<Self>) {
        let wanted = self.months_wanted();
        for account in self.calendar.prefs.accounts.clone() {
            let sync = &self.calendar.sync;
            let old: BTreeSet<Month> = wanted
                .iter()
                .filter(|month| sync.is_older(&account.id, **month, than))
                .copied()
                .collect();
            if !old.is_empty() {
                self.read_calendar_account(account, old, cx);
            }
        }
        self.watch_calendars(cx);
    }

    /// The sample's calendars, on its clock, as those of a mailbox signed in.
    #[cfg(test)]
    pub(in crate::app) fn connect_sample_calendars(
        &mut self,
        accounts: Vec<Account>,
        cx: &mut Context<Self>,
    ) {
        let now = sample::held_clock().expect("the tests' clock");
        for account in &accounts {
            let provider: Arc<dyn Provider> = Arc::new(sample::Sample::new(&account.id, now));
            let providers = &mut self.calendar.sync.providers;
            providers.insert(account.id.clone(), provider);
        }
        self.calendar.held_clock = Some(now);
        self.calendar.day = now.date_naive();
        self.calendar.prefs.accounts = accounts;
        self.read_calendars(cx);
    }

    /// Changes the events the sample has, as if their providers had them so.
    #[cfg(test)]
    pub(super) fn with_sample_events(&mut self, change: impl Fn(&mut Event)) {
        let months = self.calendar.agendas.values_mut();
        months
            .flat_map(|agenda| agenda.months.values_mut())
            .flatten()
            .for_each(change);
        self.rebuild_calendar_book();
    }

    /// Whether all that every account has between two moments is here: only then is the user
    /// free of it all.
    pub(super) fn knows_calendar_between(&self, (start, end): book::Stretch) -> bool {
        let day = |at: DateTime<Local>| at.to_utc().date_naive();
        let months = Month::between(day(start), day(end));
        self.calendar.prefs.accounts.iter().all(|account| {
            let agenda = self.calendar.agendas.get(&account.id);
            agenda.is_some_and(|agenda| months.iter().all(|month| agenda.knows(*month)))
        })
    }

    pub(super) fn knows_calendar_on(&self, day: NaiveDate) -> bool {
        self.knows_calendar_between((core::midnight(day), core::midnight(days_away(day, 1))))
    }

    /// Whether an account was never asked for what is looked at.
    pub(super) fn is_calendar_unread(&self) -> bool {
        let sync = &self.calendar.sync;
        let wanted = self.months_wanted();
        let accounts = &self.calendar.prefs.accounts;
        !self.is_demo()
            && accounts.iter().any(|account| {
                let unread =
                    |month: &Month| !sync.read_at.contains_key(&(account.id.clone(), *month));
                !sync.reading.contains_key(&account.id) && wanted.iter().any(unread)
            })
    }

    /// Whether something of what is on screen was not read yet: a day without events there
    /// may have some. What went wrong is said by `calendar_trouble`.
    pub(super) fn is_calendar_loading(&self) -> bool {
        let sync = &self.calendar.sync;
        let months = self.months_on_screen();
        !self.is_demo()
            && self.calendar.prefs.accounts.iter().any(|account| {
                let agenda = self.calendar.agendas.get(&account.id);
                let is_unread = |month: &Month| {
                    let of = (account.id.clone(), *month);
                    (!sync.read_at.contains_key(&of) || sync.missed.contains(&of))
                        && agenda.is_none_or(|agenda| !agenda.knows(*month))
                };
                !sync.trouble.contains_key(&account.id) && months.iter().any(is_unread)
            })
    }

    /// Reload.
    pub(in crate::app) fn reload_calendars(&mut self, cx: &mut Context<Self>) {
        let sync = &mut self.calendar.sync;
        sync.read_at.clear();
        // What is on its way was asked for before.
        for coming in sync.reading.values_mut() {
            coming.months.clear();
        }
        self.read_calendars(cx);
    }

    /// Reads what an invitation that just came is to be found in, once for each email. An
    /// account being read is asked after: it may have been before the email came.
    pub(super) fn look_for_invitations(&mut self, looks: Vec<Look>, cx: &mut Context<Self>) {
        for look in looks {
            let sync = &mut self.calendar.sync;
            let account = self.calendar.prefs.accounts.iter();
            let Some(account) = account.clone().find(|known| known.id == look.account) else {
                continue;
            };
            if sync.is_reading(&look.account)
                || sync.outbox.is_telling(&look.account)
                || sync.looked.contains_key(&look)
            {
                continue;
            }
            let (account, month) = (account.clone(), look.month);
            sync.looked.insert(look, false);
            self.read_calendar_account(account, [month].into(), cx);
        }
    }

    pub(super) fn read_calendar_account(
        &mut self,
        account: Account,
        mut months: BTreeSet<Month>,
        cx: &mut Context<Self>,
    ) {
        let on_screen = self.months_on_screen();
        let sync = &mut self.calendar.sync;
        if self.status == Status::Demo {
            let now = self.calendar.held_clock.unwrap_or_else(Local::now);
            let provider = sync
                .providers
                .entry(account.id.clone())
                .or_insert_with(|| Arc::new(sample::Sample::new(&account.id, now)))
                .clone();
            if let Ok(read) = read_whole(&*provider, &months) {
                self.take_calendar(&account.id, read);
                self.rebuild_calendar_book();
            }
            return;
        }
        let told = sync.told_to(&account.id);
        if let Some(coming) = sync.reading.get(&account.id) {
            // What is on its way is not asked for twice, unless something changed since.
            if coming.told == told {
                months.retain(|month| !coming.months.contains(month));
            }
            sync.again.entry(account.id).or_default().extend(months);
            return;
        }
        // What is looked at does not wait for the rest.
        let first: BTreeSet<Month> = months.intersection(&on_screen).copied().collect();
        if !first.is_empty() && first != months {
            let rest = months.difference(&first).copied();
            sync.again
                .entry(account.id.clone())
                .or_default()
                .extend(rest);
            months = first;
        }
        let coming = Coming {
            months: months.clone(),
            told,
        };
        sync.reading.insert(account.id.clone(), coming);
        let store = sync.store.clone();
        let provider = sync.providers.get(&account.id).cloned();
        let agenda = self.calendar.agendas.get(&account.id);
        let missing: Vec<Month> = months
            .iter()
            .filter(|month| agenda.is_none_or(|agenda| !agenda.months.contains_key(month)))
            .copied()
            .collect();
        let reading = Reading {
            account: account.clone(),
            months: months.clone(),
            told,
            sign_in: sync.sign_in_of(&account.id),
        };
        cx.spawn(async move |this, cx| {
            let for_store = account.clone();
            let opened = within(cx.background_executor(), move || {
                let (store, before) = match store {
                    Some(store) => (store, None),
                    None => {
                        let store = Arc::new(Store::open_shared(kept::STORE)?);
                        let before = Before::load(&store);
                        (store, Some(before))
                    }
                };
                let agenda =
                    (!missing.is_empty()).then(|| kept::load(&store, &for_store, &missing));
                Ok((store, before, agenda))
            })
            .await;
            let store = match opened {
                Ok((store, before, agenda)) => {
                    this.update(cx, |this, cx| {
                        this.calendar_opened(&account, store.clone(), before, agenda, cx)
                    })
                    .ok();
                    store
                }
                Err(error) => {
                    this.update(cx, |this, cx| {
                        this.calendar_read(reading, None, Err(error), cx)
                    })
                    .ok();
                    return;
                }
            };
            let read = within(cx.background_executor(), move || {
                let provider = match provider {
                    Some(provider) => provider,
                    None => connect(&account)?,
                };
                let months: Vec<Month> = months.into_iter().collect();
                let read = kept::refresh(&store, &account, &*provider, &months)?;
                Ok((provider, read))
            })
            .await;
            this.update(cx, |this, cx| {
                let (provider, read) = match read {
                    Ok((provider, read)) => (Some(provider), Ok(read)),
                    Err(error) => (None, Err(error)),
                };
                this.calendar_read(reading, provider, read, cx);
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn is_calendar_connected(&self, account: &str) -> bool {
        let accounts = &self.calendar.prefs.accounts;
        accounts.iter().any(|known| known.id == account)
    }

    /// What was kept of `account` shows until its provider answers.
    fn calendar_opened(
        &mut self,
        account: &Account,
        store: Arc<Store>,
        before: Option<Before>,
        agenda: Option<Agenda>,
        cx: &mut Context<Self>,
    ) {
        if let Some(before) = before.filter(|_| self.calendar.sync.store.is_none()) {
            self.calendar.sync.store = Some(store);
            self.take_up_calendar(before);
        }
        let Some(kept) = agenda.filter(|_| self.is_calendar_connected(&account.id)) else {
            return;
        };
        let agenda = self.calendar.agendas.entry(account.id.clone()).or_default();
        if agenda.calendars.is_empty() {
            agenda.calendars = kept.calendars;
        }
        for (month, events) in kept.months {
            if let std::collections::btree_map::Entry::Vacant(unknown) = agenda.months.entry(month)
            {
                unknown.insert(events);
                let read = kept.read.iter().filter(|(of, _)| *of == month);
                agenda.read.extend(read.cloned());
            }
        }
        self.rebuild_calendar_book();
        self.follow_meeting_note(cx);
        self.follow_calendar_search();
        cx.notify();
    }

    /// What the last launch left: who was asked for another time, and what it could not tell
    /// before it quit, which is said now.
    fn take_up_calendar(&mut self, before: Before) {
        let Before {
            mut asked,
            mut left,
            reminded,
        } = before;
        self.calendar.sync.reminded = reminded;
        if let Some(store) = self
            .calendar
            .sync
            .store
            .as_ref()
            .filter(|_| !left.is_empty())
        {
            store.save_soon(LEFT, Vec::<Left>::new());
        }
        asked.retain(|asked| self.is_calendar_connected(&asked.account));
        left.retain(|left| self.is_calendar_connected(&left.account));
        self.calendar.asked.extend(asked);
        let Some(first) = left.first() else {
            return;
        };
        let title = if first.title.is_empty() {
            t!("calendar-untitled")
        } else {
            first.title.clone().into()
        };
        let more = left.len() - 1;
        self.tell_failure(if more == 0 {
            t!("calendar-left-one", title = title.as_ref())
        } else {
            t!("calendar-left-many", title = title.as_ref(), n = more)
        });
    }

    fn calendar_read(
        &mut self,
        Reading {
            account,
            months,
            told,
            sign_in,
        }: Reading,
        provider: Option<Arc<dyn Provider>>,
        read: anyhow::Result<(Agenda, Option<anyhow::Error>)>,
        cx: &mut Context<Self>,
    ) {
        let id = &account.id;
        // Signed in to again meanwhile, it is being read by the new sign-in.
        if self.calendar.sync.sign_in_of(id) != sign_in {
            return;
        }
        let wanted = self.months_wanted();
        self.calendar.sync.reading.remove(id);
        // Not what was only flown over meanwhile: it is read if the user comes back to it.
        let again = self.calendar.sync.again.remove(id).unwrap_or_default();
        let again: BTreeSet<Month> = again.intersection(&wanted).copied().collect();
        if !self.is_calendar_connected(id) {
            return;
        }
        let sync = &mut self.calendar.sync;
        sync.heard.insert(id.clone());
        if let Some(provider) = provider {
            sync.providers.insert(id.clone(), provider);
        }
        // Asked for before its provider was told of a change: it would come back undone.
        let outdated = sync.told_to(id) != told || sync.outbox.is_telling(id);
        // What came is not taken then: it is asked for again.
        sync.looked
            .retain(|look, is_over| look.account != *id || *is_over || !outdated);
        for (look, is_over) in &mut sync.looked {
            *is_over |= look.account == *id;
        }
        let failed = match read {
            Ok((agenda, failed)) => {
                if !outdated {
                    if let Some(store) = &sync.store {
                        kept::keep(store, id, &agenda);
                    }
                    self.take_calendar(id, agenda);
                    self.rebuild_calendar_book();
                }
                failed
            }
            Err(error) => Some(error),
        };
        let whole = |agenda: &Agenda, month: Month| {
            let has_read =
                |calendar: &Calendar| agenda.read.contains(&(month, calendar.id.clone()));
            agenda.months.contains_key(&month) && agenda.calendars.iter().all(has_read)
        };
        let agenda = self.calendar.agendas.get(id);
        let sync = &mut self.calendar.sync;
        for month in &months {
            let is_missed = failed.is_some() && !agenda.is_some_and(|agenda| whole(agenda, *month));
            let of = (id.clone(), *month);
            match is_missed {
                true => sync.missed.insert(of),
                false => sync.missed.remove(&of),
            };
        }
        match failed {
            Some(error) => {
                let trouble = Trouble::of(&error);
                if trouble == Trouble::SignedOut {
                    sync.providers.remove(id);
                }
                if trouble == Trouble::Other {
                    eprintln!("nimbra: calendar: {error:#}");
                }
                sync.trouble.insert(id.clone(), trouble);
            }
            // Something looked at may still be missing: what went wrong with it stands.
            None => {
                let is_missed = |month: &Month| sync.missed.contains(&(id.clone(), *month));
                if !wanted.iter().any(is_missed) {
                    sync.trouble.remove(id);
                }
            }
        }
        if !outdated {
            let now = Instant::now();
            let read = months.into_iter().map(|month| ((id.clone(), month), now));
            sync.read_at.extend(read);
        }
        if !again.is_empty() {
            self.read_calendar_account(account, again, cx);
        }
        self.follow_meeting_note(cx);
        self.follow_calendar_search();
        cx.notify();
    }

    /// What an account's provider says takes the place of what was known of those months.
    fn take_calendar(&mut self, account: &str, read: Agenda) {
        let agenda = self
            .calendar
            .agendas
            .entry(account.to_string())
            .or_default();
        agenda
            .read
            .retain(|(month, _)| !read.months.contains_key(month));
        agenda.read.extend(read.read);
        agenda.calendars = read.calendars;
        agenda.months.extend(read.months);
        // A calendar no longer there takes with it its events and that they were read.
        let there: HashSet<&str> = agenda.calendars.iter().map(|c| c.id.as_str()).collect();
        agenda.read.retain(|(_, id)| there.contains(id.as_str()));
        for events in agenda.months.values_mut() {
            events.retain(|event| there.contains(event.calendar.as_str()));
        }
    }

    /// Everything on screen: what the providers said, and over it what the user did since.
    pub(super) fn rebuild_calendar_book(&mut self) {
        let calendar = &mut self.calendar;
        let has_colors = !calendar.prefs.event_colors.is_empty();
        let with_changes = (has_colors || !calendar.sync.outbox.is_empty()).then(|| {
            let mut agendas = calendar.agendas.clone();
            show_done(
                &calendar.prefs,
                calendar.sync.outbox.changes(),
                &mut agendas,
            );
            agendas
        });
        let agendas = with_changes.as_ref().unwrap_or(&calendar.agendas);
        let accounts = calendar.prefs.accounts.iter();
        calendar.book = Book::of(accounts.filter_map(|account| agendas.get(&account.id)));
        // A calendar that went takes the name being written for it.
        calendar.renaming.take_if(|renaming| {
            let (prefs, book) = (&calendar.prefs, &calendar.book);
            names::own_name(prefs, book, &renaming.of).is_none()
        });
        // An event that went takes its card with it.
        if calendar
            .card
            .as_ref()
            .is_some_and(|key| calendar.book.find(key).is_none())
        {
            calendar.card = None;
        }
        self.open_card_shown();
        let calendar = &mut self.calendar;
        if calendar
            .solving
            .as_ref()
            .is_some_and(|solving| solving.is_over(&calendar.book))
        {
            calendar.solving = None;
            calendar.message = None;
            calendar.writing.clear();
        }
    }

    /// The computer woke, or is back online: nobody is reminded of a meeting before what
    /// changed meanwhile is read.
    pub(in crate::app) fn catch_up_calendars(&mut self, cx: &mut Context<Self>) {
        if self.calendar.is_connected() && !self.is_demo() {
            self.calendar.sync.heard.clear();
            self.reload_calendars(cx);
        }
    }

    /// The notifications of the meetings that are near, and those not true anymore taken back,
    /// once every account was heard of.
    fn remind_of_meetings(&mut self) {
        let round = self.meetings_to_tell();
        for id in &round.withdraw {
            crate::notify::withdraw_meeting(id);
        }
        let now = self.calendar.now();
        for (id, event) in &round.show {
            crate::notify::show_meeting(
                id,
                &grid::title_of(event),
                &reminders::said(event, now),
                self.settings.notify_sound,
                event.join.is_some(),
            );
        }
    }

    pub(super) fn meetings_to_tell(&mut self) -> reminders::Round {
        let now = self.calendar.now();
        let calendar = &mut self.calendar;
        let sync = &mut calendar.sync;
        let mut accounts = calendar.prefs.accounts.iter();
        if self.status == Status::Demo || !accounts.all(|a| sync.heard.contains(&a.id)) {
            return reminders::Round::default();
        }
        let round = sync.reminded.round(&calendar.book, &calendar.prefs, now);
        let is_old = |at: Instant| at.elapsed() >= REMINDED_SAVED;
        if let Some(store) = &sync.store
            && (!round.is_empty() || sync.reminded_saved.is_none_or(is_old))
        {
            store.save_soon(REMINDED, sync.reminded.clone());
            sync.reminded_saved = Some(Instant::now());
        }
        round
    }

    /// A meeting's notification was clicked, or its Join.
    pub(in crate::app) fn answer_meeting(
        &mut self,
        id: String,
        action: MeetingAction,
        cx: &mut Context<Self>,
    ) {
        self.calendar.sync.note_answered = Some((Instant::now(), id, action));
        self.follow_meeting_note(cx);
    }

    /// Does what a notification was asked, once its meeting is known: it may have started
    /// Nimbra. The link is the calendar's own, never one that came back with the click.
    fn follow_meeting_note(&mut self, cx: &mut Context<Self>) {
        let calendar = &mut self.calendar;
        let Some((since, id, action)) = calendar.sync.note_answered.take() else {
            return;
        };
        let now = calendar.now();
        if let Some(event) = reminders::find(&calendar.book, &calendar.prefs, &id, now).cloned() {
            return match (action, &event.join) {
                (MeetingAction::Join, Some(link)) => cx.open_url(link),
                (MeetingAction::Join, None) => {}
                (MeetingAction::Open, _) => self.show_meeting(&event, cx),
            };
        }
        let heard = &calendar.sync.heard;
        let is_all_heard = calendar
            .prefs
            .accounts
            .iter()
            .all(|a| heard.contains(&a.id));
        if !is_all_heard && since.elapsed() < NOTE_WAIT {
            calendar.sync.note_answered = Some((since, id, action));
        } else if is_all_heard {
            self.tell_failure(t!("calendar-change-gone"));
            cx.notify();
        }
    }

    /// The card of a meeting on the calendar's page, on every Space at once if need be.
    pub(super) fn show_meeting(&mut self, event: &Event, cx: &mut Context<Self>) {
        // A message being written is left alone, as by a mail's notification.
        if self.compose.is_some() {
            return;
        }
        self.put_away_form(cx);
        self.open_calendar(cx);
        self.calendar.close_over();
        if !self.calendar_shows(event) {
            self.calendar.together = true;
        }
        let (start, end) = (event.start.moment(), event.end.moment());
        self.show_day(start.date_naive(), cx);
        self.calendar.card = Some(EventKey::of(event));
        self.open_card_shown();
        self.reveal_on_page(start, end);
    }

    /// The open card is of the copy that shows: what is done on it is done to that one.
    fn open_card_shown(&mut self) {
        let Some(key) = &self.calendar.card else {
            return;
        };
        let shown = self.in_calendar_view(|book, view| {
            let shown = book.shown_copy(view, book.find(key)?)?;
            (!key.is(shown)).then(|| shown.clone())
        });
        let Some(shown) = shown else {
            return;
        };
        // Opened from the search, Escape still goes back there.
        if let Some(visit) = &mut self.calendar.visit
            && key.is(&visit.event)
        {
            visit.event = shown.clone();
        }
        self.calendar.card = Some(EventKey::of(&shown));
    }

    /// Settings › Calendar: a notification before each meeting.
    pub(in crate::app) fn set_calendar_notifies(&mut self, on: bool, cx: &mut Context<Self>) {
        self.calendar.prefs.notifies = on;
        self.save_calendar_prefs();
        cx.notify();
    }

    /// Moves the line of the time now, reads again what got old, and tells of the meetings
    /// that are near.
    fn watch_calendars(&mut self, cx: &mut Context<Self>) {
        if std::mem::replace(&mut self.calendar.sync.watching, true) {
            return;
        }
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(TICK).await;
                let going = this.update(cx, |this, cx| {
                    let looked_at = this.calendar.open || this.is_day_panel_shown();
                    this.read_calendars_older(if looked_at { FRESH } else { BEHIND }, cx);
                    this.remind_of_meetings();
                    if looked_at {
                        cx.notify();
                    }
                    let going = this.calendar.is_connected();
                    this.calendar.sync.watching = going;
                    going
                });
                if !going.unwrap_or(false) {
                    break;
                }
            }
        })
        .detach();
    }

    /// Does `done` here at once, and at its provider after the Undo delay of Settings. The
    /// pill says what it is, and Undo takes it all back.
    pub(super) fn change_calendar(&mut self, done: Done, cx: &mut Context<Self>) {
        let hold = crate::outbox::undo_delay(self.settings.undo_send);
        let serial = self.calendar.sync.next_serial();
        self.calendar.sync.done += 1;
        let goes_at_once = !hold.is_zero()
            && done.mail.is_none()
            && done.asked.is_none()
            && done.notes.is_empty()
            && matches!(done.changes.as_slice(), [change] if change.is_new_and_unheard());
        let notes = done.notes.into_iter().map(|note| (serial, note));
        self.calendar.sync.notes.extend(notes);
        self.calendar.sync.outbox.push(Entry {
            serial,
            label: done.label,
            changes: done.changes,
            asked: done.asked,
            mail: done.mail,
            mail_undos: self.mail_undos(),
            stage: Stage::Held {
                until: cx.background_executor().now() + hold,
            },
        });
        self.rebuild_calendar_book();
        cx.notify();
        if hold.is_zero() {
            return self.calendar_change_due(serial, cx);
        }
        if goes_at_once && !self.is_calendar_change_in_hand(serial) {
            self.make_at_once(serial, hold, cx);
        } else {
            self.await_calendar_change(serial, hold, cx);
        }
        self.offer_calendar_undo(cx);
    }

    /// The new event of `serial` goes to its provider now, and can be undone all the same.
    fn make_at_once(&mut self, serial: u64, hold: Duration, cx: &mut Context<Self>) {
        let calendar = &mut self.calendar;
        let made = calendar.sync.outbox.held(serial).and_then(|entry| {
            let Stage::Held { until } = entry.stage else {
                return None;
            };
            let new = entry.changes.first()?;
            let mut events = calendar.book.events.iter();
            Some(Made {
                serial,
                label: entry.label.clone(),
                until,
                mail_undos: entry.mail_undos,
                event: events.find(|event| new.makes(&event.id))?.clone(),
            })
        });
        self.calendar.sync.made.extend(made);
        self.calendar_change_due(serial, cx);
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(hold).await;
            this.update(cx, |this, cx| {
                this.calendar.sync.made.retain(|made| made.serial != serial);
                if this.undo_sending == Some(serial) {
                    this.close_undo(cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// What `serial` waits with goes now: the user wants to do more to the same event.
    pub(super) fn send_calendar_now(&mut self, serial: u64, cx: &mut Context<Self>) {
        let group = self.calendar.sync.outbox.take_group(serial);
        self.send_calendar(group, cx);
        cx.notify();
    }

    /// The last thing done that can be undone: its serial, its label, until when, and what
    /// there was to undo in the mail by then.
    fn last_to_undo(&self) -> Option<(u64, SharedString, Instant, (usize, usize))> {
        let sync = &self.calendar.sync;
        let held = sync.outbox.last_held().and_then(|entry| match entry.stage {
            Stage::Held { until } => {
                Some((entry.serial, entry.label.clone(), until, entry.mail_undos))
            }
            _ => None,
        });
        let made = sync.made.last();
        let made = made.map(|m| (m.serial, m.label.clone(), m.until, m.mail_undos));
        held.into_iter().chain(made).max_by_key(|last| last.0)
    }

    fn await_calendar_change(&self, serial: u64, hold: Duration, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(hold).await;
            this.update(cx, |this, cx| {
                let now = cx.background_executor().now();
                // Given its time again since, it waits for that.
                let is_due = this.calendar.sync.outbox.held(serial).is_some_and(
                    |entry| matches!(entry.stage, Stage::Held { until } if until <= now),
                );
                if is_due && this.is_calendar_change_in_hand(serial) {
                    this.await_calendar_change(serial, IN_HAND, cx);
                } else if is_due {
                    this.calendar_change_due(serial, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// `serial` makes an event the user is moving or writing in just now: it is made once they
    /// are done, as they leave it, and its guests hear of it once.
    fn is_calendar_change_in_hand(&self, serial: u64) -> bool {
        let calendar = &self.calendar;
        let solving = calendar.solving.as_ref();
        let in_hand = [
            calendar.drag.as_ref().and_then(grid::Drag::event).cloned(),
            calendar
                .form
                .as_ref()
                .and_then(|form| form.event())
                .map(EventKey::of),
            solving.map(|solving| solving.moving.clone()),
            solving.and_then(|solving| solving.keep.as_ref().map(|(keep, _)| keep.clone())),
        ];
        let mut in_hand = in_hand.into_iter().flatten();
        in_hand.any(|key| calendar.sync.outbox.makes(serial, &key.id))
    }

    /// The Undo pill of the last change that can still be undone, for the time it has left:
    /// again, once what was done in the mail since is undone.
    pub(in crate::app) fn offer_calendar_undo(&mut self, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        let Some((serial, label, until, mail_undos)) = self.last_to_undo() else {
            return;
        };
        let left = until.saturating_duration_since(now);
        if left.is_zero() || self.compose.is_some() || self.is_mail_undone_first(mail_undos) {
            return;
        }
        self.offer_undo_for(label, Some((serial, left)), cx);
    }

    /// Something was done in the mail since there was `then` to undo, and can still be undone.
    fn is_mail_undone_first(&self, then: (usize, usize)) -> bool {
        let now = self.mail_undos();
        now.0 > then.0 || now.1 > then.1
    }

    /// Whether Undo takes back a change to the calendar: the last thing done.
    pub(in crate::app) fn can_undo_calendar(&self) -> bool {
        self.last_to_undo()
            .is_some_and(|(serial, _, _, mail_undos)| {
                self.undo_sending == Some(serial) || !self.is_mail_undone_first(mail_undos)
            })
    }

    /// Undo while a change is held: nobody was told of it. A new event only the user knows of
    /// is made already, and is deleted. Whether there was one.
    pub(in crate::app) fn undo_calendar(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.can_undo_calendar() {
            return false;
        }
        let last = self.last_to_undo().map(|last| last.0);
        let made = &mut self.calendar.sync.made;
        if let Some(at) = made.iter().position(|made| Some(made.serial) == last) {
            let made = made.remove(at);
            self.unmake(made.event, cx);
            return true;
        }
        let outbox = &mut self.calendar.sync.outbox;
        let Some(undone) = last.and_then(|serial| outbox.take(serial)) else {
            return false;
        };
        // What was done to the same event before goes by itself now, once it had its own
        // time to be undone.
        let hold = crate::outbox::undo_delay(self.settings.undo_send);
        let now = cx.background_executor().now();
        let mut again = Vec::new();
        for serial in outbox.under(&undone) {
            if let Some(entry) = outbox.held(serial)
                && matches!(entry.stage, Stage::Held { until } if until <= now)
            {
                entry.stage = Stage::Held { until: now + hold };
                again.push(serial);
            }
        }
        for serial in again {
            self.await_calendar_change(serial, hold, cx);
        }
        let notes = self.take_notes(|serial, _| serial == undone.serial);
        for job in undone.mail.into_iter().chain(notes) {
            self.forget_calendar_mail(&job);
        }
        self.rebuild_calendar_book();
        self.close_undo(cx);
        self.offer_calendar_undo(cx);
        cx.notify();
        true
    }

    /// Deletes a new event, being made or just made.
    fn unmake(&mut self, event: Event, cx: &mut Context<Self>) {
        let serial = self.calendar.sync.next_serial();
        self.calendar.sync.done += 1;
        let times = match event.series {
            Some(_) => Times::All,
            None => Times::This,
        };
        self.calendar.sync.outbox.push(Entry {
            serial,
            label: SharedString::default(),
            changes: vec![Change::Delete {
                event: Box::new(event),
                times,
            }],
            asked: None,
            mail: None,
            mail_undos: self.mail_undos(),
            stage: Stage::Held {
                until: cx.background_executor().now(),
            },
        });
        self.close_undo(cx);
        self.send_calendar_now(serial, cx);
        self.offer_calendar_undo(cx);
    }

    /// The new event `change` made has another id now, its provider's: what is open on it, or
    /// was done to it since, is about that one.
    fn follow_made(&mut self, change: &Change, now: &Event, cx: &mut Context<Self>) {
        let calendar = &mut self.calendar;
        let shown = calendar.sync.outbox.follow(change, now);
        let key = EventKey::of(now);
        for made in &mut calendar.sync.made {
            if change.makes(&made.event.id) {
                made.event = now.clone();
            }
        }
        let notes = calendar.sync.notes.iter_mut();
        let solving = calendar.solving.iter_mut();
        let abouts = [calendar.card.as_mut()]
            .into_iter()
            .flatten()
            .chain(calendar.drag.iter_mut().filter_map(grid::Drag::event_mut))
            .chain(solving.flat_map(solve::Solving::keys_mut))
            .chain(
                calendar
                    .coloring
                    .iter_mut()
                    .map(colors::Coloring::about_mut),
            )
            .chain(calendar.message.iter_mut().map(ask::Message::about_mut))
            .chain(calendar.writing.iter_mut().map(ask::Writing::about_mut))
            .chain(notes.map(|(_, note)| &mut note.about));
        for about in abouts.filter(|about| change.makes(&about.id)) {
            *about = key.clone();
        }
        let form = calendar.form.as_mut();
        if form.is_some_and(|form| form.follow(change, shown)) {
            self.look_elsewhere(cx);
            self.look_repeat(cx);
        }
    }

    /// Takes out the emails to guests that are `wanted`, by what they were done with and are
    /// about.
    fn take_notes(&mut self, wanted: impl Fn(u64, &EventKey) -> bool) -> Vec<Arc<Job>> {
        let notes = &mut self.calendar.sync.notes;
        let taken = notes.extract_if(.., |(serial, note)| wanted(*serial, &note.about));
        taken.map(|(_, note)| note.mail).collect()
    }

    /// An email that was to go with a change does not.
    fn forget_calendar_mail(&mut self, job: &Arc<Job>) {
        if let Some(at) = self.sends.iter().position(|j| Arc::ptr_eq(j, job)) {
            self.sends.remove(at).forget();
        }
    }

    /// `changes` were not made: their guests are not written to of them.
    fn forget_notes_of(&mut self, changes: &[Change]) {
        for job in self.take_notes(|_, about| changes.iter().any(|change| change.is_of(about))) {
            self.forget_calendar_mail(&job);
        }
    }

    /// The time to undo something is over.
    fn calendar_change_due(&mut self, serial: u64, cx: &mut Context<Self>) {
        let due = self.calendar.sync.outbox.due(serial);
        self.send_calendar(due, cx);
    }

    /// `group` can no longer be undone: its emails go, and its providers hear of it, once
    /// they have.
    fn send_calendar(&mut self, group: Vec<Entry>, cx: &mut Context<Self>) {
        if group
            .iter()
            .any(|entry| self.undo_sending == Some(entry.serial))
        {
            self.close_undo(cx);
        }
        let mails: Vec<Arc<Job>> = group.iter().filter_map(|e| e.mail.clone()).collect();
        // With no email to wait for: the sample's, or one the user tells themselves.
        let unmailed = group.iter().filter(|entry| entry.mail.is_none());
        let asked: Vec<_> = unmailed.filter_map(|entry| entry.asked.clone()).collect();
        if !asked.is_empty() {
            self.calendar.asked.extend(asked);
            self.save_asked();
        }
        let ready = self.calendar.sync.outbox.let_go(group);
        for mail in mails {
            self.send_job(mail, cx);
        }
        self.tell_calendar(ready, cx);
        self.rebuild_calendar_book();
    }

    /// What came of the email that asks for another time: what goes with it is told, or was
    /// never done. What to say of it when there was something.
    pub(in crate::app) fn calendar_mail_ended(
        &mut self,
        mail: Option<u64>,
        end: MailEnd,
        cx: &mut Context<Self>,
    ) -> Option<SharedString> {
        let went = end == MailEnd::Went;
        let ended = self.calendar.sync.outbox.mail_ended(mail?, went)?;
        // Waiting for the connection, it still asks.
        if let Some(asked) = ended.asked.filter(|_| end != MailEnd::Failed) {
            self.calendar.asked.push(asked);
            self.save_asked();
        }
        self.forget_notes_of(&ended.undone);
        self.tell_calendar(ended.ready, cx);
        self.forget_parting_calendars(cx);
        self.rebuild_calendar_book();
        cx.notify();
        end.unsaid(&ended.undone)
    }

    /// The mail account `account` goes, and what waited to be sent from it: a request to
    /// move a meeting was not made, nor what was to go with it.
    pub(in crate::app) fn drop_calendar_mail(&mut self, account: &str) {
        let dropped = self.calendar.sync.outbox.take_mailed_from(account);
        if dropped.is_empty() {
            return;
        }
        self.rebuild_calendar_book();
        self.tell_failure(t!("calendar-ask-failed"));
    }

    fn tell_calendar(&mut self, ready: Option<Ready>, cx: &mut Context<Self>) {
        let Some((serial, changes)) = ready.filter(|(_, changes)| !changes.is_empty()) else {
            return;
        };
        let work = self.calendar_reach().work(&changes);
        self.calendar.sync.line.join(Work::Tell(serial, work));
        self.calendar.sync.outbox.push(Entry {
            serial,
            label: SharedString::default(),
            changes,
            asked: None,
            mail: None,
            mail_undos: (0, 0),
            stage: Stage::Telling,
        });
        self.follow_calendar_line(cx);
    }

    /// Does the next work in line. Not given up on when it is slow, as a read is: a change
    /// could still get there.
    fn follow_calendar_line(&self, cx: &mut Context<Self>) {
        let line = self.calendar.sync.line.clone();
        cx.spawn(async move |this, cx| {
            let ended = cx.background_spawn(async move { line.next() }).await;
            this.update(cx, |this, cx| match ended {
                Some(Ended::Told(told)) => this.calendar_told(told, cx),
                Some(Ended::Forgotten(Err(error))) => {
                    eprintln!("nimbra: calendar: {error:#}");
                    this.tell_failure(t!("calendar-disconnect-failed"));
                    cx.notify();
                }
                Some(Ended::Forgotten(Ok(()))) | None => {}
            })
            .ok();
        })
        .detach();
    }

    /// The accounts a change can be told to: those connected, and those removed that are
    /// still to hear of their last ones.
    fn calendar_reach(&self) -> Reaches {
        let sync = &self.calendar.sync;
        let accounts = self.calendar.prefs.accounts.iter();
        let connected = accounts.map(|account| {
            let reach = Reach {
                account: account.clone(),
                provider: sync.providers.get(&account.id).cloned(),
            };
            (account.id.clone(), reach)
        });
        Reaches(sync.parting.clone().into_iter().chain(connected).collect())
    }

    /// The providers were told: what they did is known now, and the rest was not done.
    fn calendar_told(&mut self, told: Told, cx: &mut Context<Self>) {
        // Moved, its guests get the email written to them; deleted since, they do not.
        let moved = |about: &EventKey| {
            let mut done = told.done.iter().filter(|(change, _)| change.is_of(about));
            done.any(|(change, _)| {
                !matches!(
                    change,
                    Change::Delete { .. } | Change::DeleteCalendar { .. }
                )
            })
        };
        let notes = self.take_notes(|serial, about| serial <= told.serial && moved(about));
        for job in notes {
            // Its account may have gone meanwhile, and its mail with it.
            if self.sends.iter().any(|j| Arc::ptr_eq(j, &job)) {
                self.send_job(job, cx);
            }
        }
        let settled: Vec<Change> = told
            .done
            .iter()
            .map(|(change, _)| change)
            .chain(told.failed.iter().map(|failed| &failed.0))
            .chain(&told.left)
            .cloned()
            .collect();
        for job in self.take_notes(|serial, about| {
            serial <= told.serial && settled.iter().any(|change| change.is_of(about))
        }) {
            self.forget_calendar_mail(&job);
        }
        let managed: Vec<Change> = told
            .done
            .iter()
            .filter(|(change, _)| matches!(change, Change::DeleteCalendar { .. }))
            .map(|(change, _)| change.clone())
            .collect();
        for (change, made) in &told.done {
            self.keep_color_of(change, made.as_ref());
            if let Some(made) = made {
                self.follow_added(change, made);
            }
        }
        let not_invited = self.not_invited(&told.done);
        let calendar = &mut self.calendar;
        calendar.sync.line.said(told.serial);
        let entry = calendar.sync.outbox.take(told.serial);
        let mut news = Vec::new();
        for (change, made) in told.done {
            if let Some(made) = &made
                && matches!(change, Change::Create { .. })
            {
                news.push((change.clone(), made.clone()));
            }
            // The card open on a new event stays on it, by the id it has now.
            if let Some(made) = &made
                && calendar
                    .card
                    .as_ref()
                    .is_some_and(|key| change.shows_as(&key.id))
            {
                calendar.card = Some(EventKey::of(made));
            }
            change.settle(made, &mut calendar.agendas);
        }
        // In its new calendar already, whatever else was to be done.
        if let Some((change, error)) = told.failed.as_deref()
            && let Some(Halfway::NotWritten(moved)) = error.downcast_ref()
        {
            change.settle(Some((**moved).clone()), &mut calendar.agendas);
        }
        for (change, made) in &news {
            self.follow_made(change, made, cx);
        }
        self.calendars_managed(&managed, told.calendars);
        let calendar = &mut self.calendar;
        let changes = entry.map(|entry| entry.changes).unwrap_or_default();
        for account in changes.iter().flat_map(Change::accounts) {
            *calendar.sync.told.entry(account.to_string()).or_default() += 1;
            calendar.sync.read_at.retain(|(id, _), _| id != account);
        }
        if let Some((change, error)) = told.failed.map(|failed| *failed) {
            let change = match change {
                new @ Change::Create { .. } => {
                    self.calendar
                        .sync
                        .made
                        .retain(|made| !new.makes(&made.event.id));
                    if self.undo_sending == Some(told.serial) {
                        self.close_undo(cx);
                    }
                    self.calendar.sync.outbox.give_up(new)
                }
                change => Some(change),
            };
            self.rebuild_calendar_book();
            if let Some(change) = change {
                self.say_change_failed(change, &error, &told.left, cx);
            }
            // The notice of what failed is the one to act on: this goes with it.
            if let Some((failed, words)) = self.notice.clone().zip(not_invited) {
                let words = SharedString::from(format!("{failed} {words}"));
                if let Some((text, _)) = &mut self.notice_action
                    && *text == failed
                {
                    *text = words.clone();
                }
                self.tell_failure(words);
            }
        } else if let Some(words) = not_invited {
            self.tell_failure(words);
        }
        self.rebuild_calendar_book();
        self.read_calendars(cx);
        cx.notify();
    }

    /// Who was invited in what is `done`, and left out by the provider without a word, or
    /// could not be written to: the user would take them for invited.
    fn not_invited(&self, done: &[(Change, Option<Event>)]) -> Option<SharedString> {
        let reach = self.calendar_reach();
        let said = done.iter().filter_map(|(change, made)| {
            let made = made.as_ref()?;
            let left_out = change.left_out(made);
            let service = names::kept_at(&reach.0.get(&made.account)?.account);
            let who = left_out.join(", ");
            let not =
                (!who.is_empty()).then(|| t!("calendar-not-invited", service = service, who = who));
            let who = change.not_reached(made).join(", ");
            let lost =
                (!who.is_empty()).then(|| t!("calendar-not-reached", service = service, who = who));
            Some(not.into_iter().chain(lost))
        });
        let said: Vec<SharedString> = said.flatten().collect();
        (!said.is_empty()).then(|| said.join(" ").into())
    }

    /// A change its provider did not take. One written in the form is not lost: the notice
    /// opens it again. `left`: what was to go with it, and was not done either.
    pub(super) fn say_change_failed(
        &mut self,
        change: Change,
        error: &anyhow::Error,
        left: &[Change],
        cx: &mut Context<Self>,
    ) {
        if self.say_calendar_failed(&change, error, cx) {
            return;
        }
        let half = self.half_moved(&change, error);
        let mut words = half.unwrap_or_else(|| change_failed(error));
        let unsaid = MailEnd::Failed.unsaid(left);
        let undeleted = manage::undeleted(&self.calendar.prefs, left);
        for unsaid in unsaid.into_iter().chain(undeleted) {
            words = format!("{words} {unsaid}").into();
        }
        self.calendar.unsaved = match change {
            // Made or not, it is not to be written twice.
            _ if error.is::<core::Unsure>() || error.is::<core::series::HalfDone>() => None,
            Change::Create {
                account,
                calendar,
                draft,
            } => Some(Unsaved {
                event: None,
                calendar: (account, calendar),
                draft,
                typed: String::new(),
            }),
            Change::Move {
                event, to, draft, ..
            } => match error.downcast_ref() {
                None => Some((*event, draft)),
                Some(Halfway::NotWritten(moved)) => Some(((**moved).clone(), draft)),
                // It is there twice: written once more, it would be three times.
                Some(Halfway::Both(_) | Halfway::MaybeBoth(_)) => None,
            }
            .map(|(event, draft)| Unsaved {
                event: Some(event),
                calendar: to,
                draft: Draft {
                    key: String::new(),
                    ..draft
                },
                typed: String::new(),
            }),
            Change::Update {
                event,
                draft,
                times,
            } if times != Times::This || is_written(&event, &draft) => Some(Unsaved {
                calendar: (event.account.clone(), event.calendar.clone()),
                event: Some(*event),
                draft,
                typed: String::new(),
            }),
            _ => None,
        };
        if self.calendar.unsaved.is_some() {
            self.notice_action = Some((words.clone(), NoticeAction::WriteEvent));
        }
        self.tell_failure(words);
        cx.notify();
    }

    /// Keeps what was asked, but for meetings that are over.
    pub(super) fn save_asked(&mut self) {
        let now = self.calendar.now();
        let mut asked = std::mem::take(&mut self.calendar.asked);
        asked.retain(|asked| asked.was > now && self.is_calendar_connected(&asked.account));
        self.calendar.asked = asked;
        if let Some(store) = &self.calendar.sync.store {
            store.save_soon(ASKED, self.calendar.asked.clone());
        }
    }

    /// Quitting: a change still held goes now, after those on their way, each by itself. One
    /// that goes with an email is told by `Leaving::finish`, once that has gone.
    pub(in crate::app) fn tell_calendar_before_quit(&mut self) -> Option<Leaving> {
        // What comes of them will not be heard: a colour kept here is kept now.
        let changes: Vec<Change> = self.calendar.sync.outbox.changes().cloned().collect();
        for change in &changes {
            self.keep_color_of(change, None);
        }
        let reach = self.calendar_reach();
        let sync = &mut self.calendar.sync;
        while let Some(serial) = sync.outbox.last_held().map(|entry| entry.serial) {
            let group = sync.outbox.take_group(serial);
            if let Some((serial, changes)) = sync.outbox.let_go(group) {
                sync.line.join(Work::Tell(serial, reach.work(&changes)));
            }
        }
        let after_mail = sync.outbox.take_mailing();
        let parting: Vec<String> = sync.parting.drain().map(|(id, _)| id).collect();
        let is_all_said = sync.line.is_idle() && sync.line.left().is_empty();
        if after_mail.is_empty() && parting.is_empty() && is_all_said {
            return None;
        }
        let accounts = self.calendar.prefs.accounts.iter();
        let leaving = Leaving {
            told: sync.line.clone().finish(),
            line: sync.line.clone(),
            after_mail,
            parting,
            staying: accounts.map(|account| account.id.clone()).collect(),
            reach,
            asked: self.calendar.asked.clone(),
            store: self.calendar.sync.store.clone(),
        };
        leaving.keep_left();
        Some(leaving)
    }

    /// Forgets an account here: its sign-in, what was kept of it, and its place in Settings.
    pub(in crate::app) fn disconnect_calendar(&mut self, id: &str, cx: &mut Context<Self>) {
        // What was done to it goes first, while it is signed in: at once, or once the email
        // it goes with has.
        while let Some(serial) = self.calendar.sync.outbox.held_of(id) {
            let group = self.calendar.sync.outbox.take_group(serial);
            self.send_calendar(group, cx);
        }
        let reach = self.calendar_reach().0.remove(id);
        // An event being written is not lost: another calendar can take it.
        self.put_away_form(cx);
        self.calendar.close_over();
        self.calendar.prefs.disconnect(id);
        self.save_calendar_prefs();
        let of_account = prefs::key_of(id, "");
        crate::mcp::access::forget_calendars(move |key| key.starts_with(&of_account));
        self.calendar.agendas.remove(id);
        self.calendar.asked.retain(|asked| asked.account != id);
        self.save_asked();
        let sync = &mut self.calendar.sync;
        sync.parting
            .extend(reach.map(|reach| (id.to_string(), reach)));
        sync.providers.remove(id);
        sync.trouble.remove(id);
        sync.again.remove(id);
        sync.heard.remove(id);
        sync.read_at.retain(|(account, _), _| account != id);
        sync.missed.retain(|(account, _)| account != id);
        self.forget_parting_calendars(cx);
        self.rebuild_calendar_book();
        cx.notify();
    }

    /// The accounts removed that nothing waits to be told to: forgotten after what is on its
    /// way to them.
    fn forget_parting_calendars(&mut self, cx: &mut Context<Self>) {
        let sync = &mut self.calendar.sync;
        let outbox = &sync.outbox;
        let gone: Vec<String> = sync
            .parting
            .extract_if(|id, _| !outbox.is_keeping(id))
            .map(|(id, _)| id)
            .collect();
        if self.is_demo() {
            return;
        }
        for id in gone {
            let sync = &self.calendar.sync;
            sync.line.join(Work::Forget(id, sync.store.clone()));
            self.follow_calendar_line(cx);
        }
    }

    /// An account just signed in: read at once, by the provider it came with.
    pub(super) fn calendar_connected(
        &mut self,
        account: Account,
        provider: Arc<dyn Provider>,
        cx: &mut Context<Self>,
    ) {
        self.calendar.prefs.connect(account.clone());
        self.save_calendar_prefs();
        let sync = &mut self.calendar.sync;
        sync.providers.insert(account.id.clone(), provider);
        *sync.signed_in.entry(account.id.clone()).or_default() += 1;
        sync.reading.remove(&account.id);
        sync.trouble.remove(&account.id);
        sync.read_at.retain(|(id, _), _| *id != account.id);
        sync.missed.retain(|(id, _)| *id != account.id);
        self.read_calendars(cx);
        self.ask_guests_again(cx);
    }

    pub(super) fn calendar_trouble(&self) -> Option<(&Account, Trouble)> {
        self.calendar.prefs.accounts.iter().find_map(|account| {
            let trouble = self.calendar.sync.trouble.get(&account.id)?;
            Some((account, *trouble))
        })
    }

    /// Settings › Calendar: what is wrong with an account, and whether it is signed out.
    pub(in crate::app) fn calendar_trouble_of(&self, id: &str) -> Option<(SharedString, bool)> {
        let trouble = self.calendar.sync.trouble.get(id)?;
        Some((trouble.words(), *trouble == Trouble::SignedOut))
    }

    pub(super) fn service_of(&self, event: &Event) -> Option<Service> {
        let accounts = &self.calendar.prefs.accounts;
        let account = accounts
            .iter()
            .find(|account| account.id == event.account)?;
        Some(account.service)
    }
}

/// What the user did, for `Nimbra::change_calendar`.
#[derive(Default)]
pub struct Done {
    /// What the Undo pill says.
    pub label: SharedString,
    pub changes: Vec<Change>,
    /// An organizer asked for another time, by `mail`: the changes wait until it is sent.
    pub asked: Option<Asked>,
    pub mail: Option<Arc<Job>>,
    /// The emails to the guests of the events that move.
    pub notes: Vec<Note>,
}

/// An account being read.
struct Reading {
    account: Account,
    months: BTreeSet<Month>,
    /// How many changes its provider had been told by then.
    told: u64,
    /// Which sign-in reads it.
    sign_in: u64,
}

/// More than its times changed: it was written, not dragged.
fn is_written(event: &Event, draft: &Draft) -> bool {
    let dragged = Draft {
        start: draft.start,
        end: draft.end,
        ..Draft::of(event)
    };
    *draft != dragged
}

/// What came of an email that something in the calendar goes with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MailEnd {
    Went,
    /// It goes by itself once its server can be reached.
    Waits,
    Failed,
}

impl MailEnd {
    /// What is said of `undone`, which was to go with it: a yes, or a meeting moved.
    pub fn unsaid(self, undone: &[Change]) -> Option<SharedString> {
        if undone.iter().any(Change::is_yes) {
            return Some(match self {
                MailEnd::Waits => t!("calendar-yes-waits"),
                MailEnd::Went | MailEnd::Failed => t!("calendar-yes-not-given"),
            });
        }
        undone.iter().find_map(|change| match change {
            Change::Update { event, draft, .. }
                if (event.start, event.end) != (draft.start, draft.end) =>
            {
                let title = grid::title_of(event);
                Some(t!("calendar-not-moved", title = title.as_ref()))
            }
            _ => None,
        })
    }
}

/// What the last launch left in the store.
struct Before {
    asked: Vec<Asked>,
    left: Vec<Left>,
    reminded: Reminded,
}

/// A change that was not told, to say so at the next launch.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Left {
    account: String,
    title: String,
}

impl Left {
    fn of(change: &Change) -> Self {
        Left {
            account: change.account().to_string(),
            title: change.title().to_string(),
        }
    }
}

impl Before {
    fn load(store: &Store) -> Self {
        Before {
            asked: store.load(ASKED).unwrap_or_default(),
            left: store.load(LEFT).unwrap_or_default(),
            reminded: store.load(REMINDED).unwrap_or_default(),
        }
    }
}

/// An account to tell changes to: with its provider, unless it is still to be connected.
#[derive(Clone)]
struct Reach {
    account: Account,
    provider: Option<Arc<dyn Provider>>,
}

struct Reaches(HashMap<String, Reach>);

impl Reaches {
    fn work(&self, changes: &[Change]) -> Vec<Telling> {
        changes
            .iter()
            .filter_map(|change| {
                let mut reaches = change
                    .accounts()
                    .map(|account| self.0.get(account).cloned());
                Some(Telling {
                    reach: reaches.next()??,
                    to: match reaches.next() {
                        Some(to) => Some(to?),
                        None => None,
                    },
                    change: change.clone(),
                })
            })
            .collect()
    }
}

/// The calendar's last changes as Nimbra quits.
pub(in crate::app) struct Leaving {
    /// What needs no email is told.
    told: std::sync::mpsc::Receiver<()>,
    line: Arc<Line>,
    after_mail: Vec<Vec<Entry>>,
    parting: Vec<String>,
    /// The accounts still connected: nothing is kept of the others.
    staying: HashSet<String>,
    reach: Reaches,
    asked: Vec<Asked>,
    store: Option<Arc<Store>>,
}

impl Leaving {
    /// The mail has gone, or will not before Nimbra quits: tells what goes with it, forgets
    /// the accounts removed, and waits for all of it until `deadline`. What was not told is
    /// kept, to be said at the next launch.
    pub(in crate::app) fn finish(mut self, deadline: Instant) {
        for group in std::mem::take(&mut self.after_mail) {
            self.tell_group(group);
        }
        for id in std::mem::take(&mut self.parting) {
            self.line.join(Work::Forget(id, self.store.clone()));
        }
        let deadline = deadline.max(Instant::now() + LAST_WORDS);
        let left = |deadline: Instant| deadline.saturating_duration_since(Instant::now());
        let told = self.told.recv_timeout(left(deadline)).is_ok()
            && self
                .line
                .clone()
                .finish()
                .recv_timeout(left(deadline))
                .is_ok();
        if !told {
            eprintln!("nimbra: a change to the calendar may not have reached its provider");
            self.line.forget_now();
        }
        if let Some(store) = &self.store {
            let mut asked = std::mem::take(&mut self.asked);
            asked.retain(|asked| self.staying.contains(&asked.account));
            store.save_soon(ASKED, asked);
        }
        self.keep_left();
    }

    fn tell_group(&mut self, group: Vec<Entry>) {
        let Some(serial) = group.last().map(|entry| entry.serial) else {
            return;
        };
        let mut changes = Vec::new();
        let mut undone = Vec::new();
        for entry in group {
            let end = match entry.mail {
                None => MailEnd::Went,
                Some(job) if job.was_sent() => MailEnd::Went,
                Some(job) if job.stage() == sending::Stage::Held => MailEnd::Waits,
                Some(_) => MailEnd::Failed,
            };
            if end == MailEnd::Went {
                changes.extend(entry.changes);
            } else {
                undone.extend(entry.changes);
            }
            self.asked
                .extend(entry.asked.filter(|_| end != MailEnd::Failed));
        }
        self.line.leave(&undone);
        let work = self.reach.work(&merged(changes));
        self.line.join(Work::Tell(serial, work));
    }

    /// Writes down what is not told yet.
    fn keep_left(&self) {
        let waiting = self.after_mail.iter().flatten();
        let waiting = waiting.flat_map(|entry| entry.changes.iter().map(Left::of));
        let mut left = self.line.left();
        left.extend(waiting);
        left.retain(|left| self.staying.contains(&left.account));
        if let Some(store) = &self.store {
            store.save_soon(LEFT, left);
        }
    }
}

/// Work with the providers, one after the other: two changes made to one event get there in
/// the order they were made, and an account is forgotten once it was told its last.
#[derive(Default)]
struct Line {
    waiting: Mutex<VecDeque<Work>>,
    turn: Mutex<()>,
    /// The changes not told, by entry of the outbox, until the user knows.
    left: Mutex<BTreeMap<u64, Vec<Left>>>,
    /// The new events made since launch, each with what made it, as their providers have
    /// them: what was done to one before it had its id there is told of that one.
    made: Mutex<Vec<(Change, Event)>>,
}

enum Work {
    /// The entry of the outbox, and what to tell of it.
    Tell(u64, Vec<Telling>),
    Forget(String, Option<Arc<Store>>),
}

enum Ended {
    Told(Told),
    Forgotten(anyhow::Result<()>),
}

struct Telling {
    reach: Reach,
    /// The other account, of an event that goes from one to the other.
    to: Option<Reach>,
    change: Change,
}

/// What came of an entry of the outbox.
struct Told {
    serial: u64,
    /// Each with the event as its provider has it now.
    done: Vec<(Change, Option<Event>)>,
    failed: Option<Box<(Change, anyhow::Error)>>,
    /// The calendars made, each after how it showed until then.
    calendars: Vec<(Calendar, Calendar)>,
    /// Not told, as what came before was refused.
    left: Vec<Change>,
}

impl Line {
    fn join(&self, work: Work) {
        if let Work::Tell(serial, work) = &work {
            let waiting = work.iter().map(|telling| Left::of(&telling.change));
            locked(&self.left).insert(*serial, waiting.collect());
        }
        locked(&self.waiting).push_back(work);
    }

    /// Does the first work waiting, once that before it is done. Blocking (network).
    fn next(&self) -> Option<Ended> {
        let _turn = locked(&self.turn);
        let work = locked(&self.waiting).pop_front()?;
        Some(match work {
            Work::Tell(serial, work) => {
                let told = tell(serial, work, &mut locked(&self.made));
                let failed = told.failed.iter().map(|failed| &failed.0);
                let left = failed.chain(&told.left).map(Left::of);
                locked(&self.left).insert(serial, left.collect());
                Ended::Told(told)
            }
            Work::Forget(account, store) => Ended::Forgotten(forget(&account, store)),
        })
    }

    /// The user sees what came of `serial`.
    fn said(&self, serial: u64) {
        locked(&self.left).remove(&serial);
    }

    /// `changes` are not to be told anymore.
    fn leave(&self, changes: &[Change]) {
        let mut left = locked(&self.left);
        left.entry(0)
            .or_default()
            .extend(changes.iter().map(Left::of));
    }

    fn left(&self) -> Vec<Left> {
        locked(&self.left).values().flatten().cloned().collect()
    }

    /// Nothing waits, and nothing is being done.
    fn is_idle(&self) -> bool {
        self.turn.try_lock().is_ok() && locked(&self.waiting).is_empty()
    }

    /// Does all the work waiting, on a thread of its own, and says when it is done.
    fn finish(self: Arc<Self>) -> std::sync::mpsc::Receiver<()> {
        let (done, finished) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            while let Some(ended) = self.next() {
                let failed = match ended {
                    Ended::Told(told) => told.failed.map(|failed| failed.1),
                    Ended::Forgotten(forgotten) => forgotten.err(),
                };
                if let Some(error) = failed {
                    eprintln!("nimbra: calendar: {error:#}");
                }
            }
            done.send(()).ok();
        });
        finished
    }

    /// Forgets the accounts whose turn did not come: nothing of them stays because a
    /// provider was slow.
    fn forget_now(&self) {
        for work in std::mem::take(&mut *locked(&self.waiting)) {
            if let Work::Forget(account, store) = work
                && let Err(error) = forget(&account, store)
            {
                eprintln!("nimbra: calendar: {error:#}");
            }
        }
    }
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Tells each change until one is refused: what goes with it is not done either, as no one
/// is told yes to a meeting that another still stands in the way of.
fn tell(serial: u64, work: Vec<Telling>, news: &mut Vec<(Change, Event)>) -> Told {
    let mut told = Told {
        serial,
        done: Vec::new(),
        failed: None,
        calendars: Vec::new(),
        left: Vec::new(),
    };
    let provider = |reach: Reach| {
        let provider = reach.provider;
        provider.map_or_else(|| connect(&reach.account), Ok)
    };
    for Telling {
        reach,
        to,
        mut change,
    } in work
    {
        if told.failed.is_some() {
            told.left.push(change);
            continue;
        }
        let new = news
            .iter()
            .position(|(maker, now)| change.follow(maker, now));
        let is_nowhere = change
            .about()
            .is_some_and(|(event, _)| changes::is_not_made_yet(event));
        let made = match &change {
            // It could not be made: there is nothing to delete, or to change.
            Change::Delete { .. } if is_nowhere => Ok(None),
            _ if is_nowhere => Err(core::Gone.into()),
            _ => provider(reach).and_then(|from| {
                let to = to.map_or_else(|| Ok(from.clone()), provider)?;
                change.tell(&*from, &*to, &mut told.calendars)
            }),
        };
        if let Ok(Some(made)) = &made {
            match (new, &change) {
                (Some(at), _) => news[at].1 = made.clone(),
                (None, Change::Create { .. }) => news.push((change.clone(), made.clone())),
                _ => {}
            }
        }
        match made {
            Ok(made) => told.done.push((change, made)),
            Err(error) => told.failed = Some(Box::new((change, error))),
        }
    }
    told
}

/// Deletes an account's sign-in and what was kept of it. Blocking (keychain, disk).
fn forget(account: &str, store: Option<Arc<Store>>) -> anyhow::Result<()> {
    let signed_out = core::signin::forget(account);
    let store = match store {
        Some(store) => store,
        None => Arc::new(Store::open_shared(kept::STORE)?),
    };
    kept::remove(&store, account)?;
    signed_out
}

/// The account's provider, with the sign-in saved for it. Blocking (keychain).
pub fn connect(account: &Account) -> anyhow::Result<Arc<dyn Provider>> {
    if account.service == Service::CalDav {
        return Ok(core::caldav::open(account)?.into());
    }
    let config = Config::load(account.service).ok_or(NoClient)?;
    let tokens = Tokens::saved(config, account)?;
    Ok(core::provider(account, tokens).into())
}

fn read_whole(provider: &dyn Provider, months: &BTreeSet<Month>) -> anyhow::Result<Agenda> {
    let calendars = provider.calendars()?;
    let start = |month: Month| core::midnight(month.first_day()).to_utc();
    let months: BTreeMap<Month, Vec<Event>> = months
        .iter()
        .map(|month| {
            let mut events = Vec::new();
            for calendar in &calendars {
                events.extend(provider.events(&calendar.id, start(*month), start(month.next()))?);
            }
            Ok((*month, events))
        })
        .collect::<anyhow::Result<_>>()?;
    let read = months.keys().flat_map(|month: &Month| {
        let ids = calendars.iter().map(|calendar| calendar.id.clone());
        ids.map(|id| (*month, id))
    });
    Ok(Agenda {
        read: read.collect(),
        calendars,
        months,
    })
}

/// What is said of a change its provider did not take.
pub(super) fn change_failed(error: &anyhow::Error) -> SharedString {
    if error.is::<core::Gone>() {
        t!("calendar-change-gone")
    } else if error.is::<core::Changed>() {
        t!("calendar-change-outdated")
    } else if error.is::<core::NotAllowed>() {
        t!("calendar-change-refused")
    } else if let Some(words) = series::failed(error) {
        words
    } else if error.is::<core::Unsure>() {
        t!("calendar-change-unsure")
    } else if error.is::<crate::mail::Offline>() {
        t!("calendar-change-offline")
    } else if error.is::<crate::mail::SignedOut>() {
        t!("calendar-change-signed-out")
    } else if error.is::<crate::mail::RateLimited>() {
        t!("calendar-change-busy")
    } else {
        eprintln!("nimbra: calendar: {error:#}");
        t!("calendar-change-failed")
    }
}

#[cfg(test)]
mod tests {
    use nimbra_core::calendar::{Answer, Times};
    use nimbra_core::testing::Fake;

    use super::super::super::app_tests::{signed_in, undo_time, wait};
    use super::super::ask::tests::{answer_at, asking, find};
    use super::super::elsewhere::tests::breaks;
    use super::super::tests::Cx;
    use super::*;

    /// The sample's request to move Pricing review, sent and still to be undone, with the
    /// provider that is to have the yes.
    fn asked(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> Arc<dyn Provider> {
        asking(nimbra, cx, "me@example.com");
        cx.simulate_keystrokes("cmd-enter");
        cx.run_until_parked();
        nimbra.read_with(cx, |n, _| {
            assert!(n.calendar.sync.is_holding());
            n.calendar.sync.provider(sample::HELLO).unwrap().clone()
        })
    }

    fn left(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> Before {
        nimbra.read_with(cx, |n, _| {
            Before::load(
                n.calendar
                    .sync
                    .store
                    .as_ref()
                    .expect("the calendar's store"),
            )
        })
    }

    fn titles(before: &Before) -> Vec<&str> {
        before.left.iter().map(|left| left.title.as_str()).collect()
    }

    /// The time to undo the last change is over, and nothing done since had its turn yet.
    fn undo_is_over(n: &mut Nimbra, cx: &mut Context<Nimbra>) {
        let last = n.calendar.sync.outbox.last_held().expect("a change held");
        let serial = last.serial;
        n.calendar_change_due(serial, cx);
    }

    #[test]
    fn what_the_last_sign_in_asked_for_does_not_take_the_place_of_the_new_one() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
        asking(&nimbra, cx, "me@example.com");
        nimbra.update(cx, |n, cx| {
            let sync = &n.calendar.sync;
            let (id, old) = (sample::HELLO, sync.provider(sample::HELLO).unwrap().clone());
            let new = sync.provider(sample::WORK).unwrap().clone();
            let accounts = n.calendar.prefs.accounts.iter();
            let account = accounts.clone().find(|one| one.id == id).unwrap().clone();
            let reading = |n: &Nimbra| Reading {
                account: account.clone(),
                months: n.months_wanted(),
                told: n.calendar.sync.told_to(id),
                sign_in: n.calendar.sync.sign_in_of(id),
            };
            let before = reading(n);
            n.calendar_connected(account.clone(), new.clone(), cx);
            let is_new = |n: &Nimbra| Arc::ptr_eq(n.calendar.sync.provider(id).unwrap(), &new);
            let shown = n
                .calendar
                .agendas
                .get(id)
                .map(|agenda| agenda.events().len());
            n.calendar_read(before, Some(old), Ok((Agenda::default(), None)), cx);
            assert!(is_new(n));
            let now = n
                .calendar
                .agendas
                .get(id)
                .map(|agenda| agenda.events().len());
            assert_eq!(now, shown);
            // Nor does it say that the new one is signed out.
            let late = Reading {
                sign_in: 0,
                ..reading(n)
            };
            let error = nimbra_core::mail::SignedOut { account: id.into() };
            n.calendar_read(late, None, Err(error.into()), cx);
            assert!(is_new(n) && !n.calendar.sync.trouble.contains_key(id));
        });
    }

    #[test]
    fn a_request_given_up_on_gives_no_yes_when_quitting() {
        let fake = Fake::new("me@example.com");
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        let provider = asked(&nimbra, cx);
        nimbra.update(cx, |n, cx| {
            undo_is_over(n, cx);
            // Signed out before anything came of it.
            n.abandon_sends(&n.account_id.clone());
            n.finish_before_quit(cx);
        });
        assert!(fake.sent.lock().unwrap().is_empty());
        assert_eq!(answer_at(&provider), Some(Answer::Waiting));
        assert_eq!(titles(&left(&nimbra, cx)), ["Design crit"]);
    }

    #[test]
    fn nothing_is_kept_of_a_request_about_an_account_removed() {
        for removed in [false, true] {
            let mut app = gpui::TestAppContext::single();
            let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
            asking(&nimbra, cx, "me@example.com");
            nimbra.update(cx, |n, cx| {
                n.send_ask(cx);
                if removed {
                    n.disconnect_calendar(sample::WORK, cx);
                }
                n.finish_before_quit(cx);
            });
            assert_eq!(left(&nimbra, cx).asked.len(), usize::from(!removed));
        }
    }

    #[test]
    fn what_was_refused_just_before_quitting_is_said_at_the_next_launch() {
        for removed in [false, true] {
            let mut app = gpui::TestAppContext::single();
            let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
            asking(&nimbra, cx, "me@example.com");
            nimbra.update(cx, |n, cx| {
                n.calendar.close_over();
                let crit = find(n, "crit");
                let provider = n.calendar.sync.provider(sample::HELLO).unwrap();
                provider.delete(&crit, Times::This).unwrap();
                n.answer_event(&crit, Answer::Maybe, Times::This, cx);
                undo_is_over(n, cx);
                let refused = n.calendar.sync.line.next();
                assert!(matches!(refused, Some(Ended::Told(told)) if told.failed.is_some()));
                if removed {
                    n.disconnect_calendar(sample::HELLO, cx);
                }
                n.finish_before_quit(cx);
            });
            // Nothing stays of an account that was removed.
            let kept = left(&nimbra, cx);
            let said: &[&str] = if removed { &[] } else { &["Design crit"] };
            assert_eq!(titles(&kept), said);
        }
    }

    #[test]
    fn quitting_sends_the_request_first_then_gives_the_yes() {
        let fake = Fake::new("me@example.com");
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        let provider = asked(&nimbra, cx);
        nimbra.update(cx, |n, cx| n.finish_before_quit(cx));
        assert_eq!(fake.sent.lock().unwrap().len(), 1);
        assert_eq!(answer_at(&provider), Some(Answer::Yes));
        let left = left(&nimbra, cx);
        assert_eq!((left.asked.len(), left.left.len()), (1, 0));
    }

    #[test]
    fn quitting_before_the_request_could_go_gives_no_yes_and_the_next_launch_says_so() {
        let fake = Fake::new("me@example.com");
        let offline = &fake.sending_unreachable;
        offline.store(true, std::sync::atomic::Ordering::SeqCst);
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        let provider = asked(&nimbra, cx);
        nimbra.update(cx, |n, cx| n.finish_before_quit(cx));
        assert_eq!(answer_at(&provider), Some(Answer::Waiting));
        // The message is on disk and goes at the next launch: its organizer is asked.
        let left = left(&nimbra, cx);
        assert_eq!(left.asked.len(), 1);
        assert_eq!(titles(&left), ["Design crit"]);
        nimbra.update(cx, |n, _| {
            n.calendar.asked.clear();
            n.calendar.prefs.disconnect(sample::WORK);
            n.take_up_calendar(left);
            let said = n.notice.clone().unwrap_or_default();
            assert!(said.contains("Design crit"), "{said}");
            // Asked from an account that is not connected anymore: nothing is known of it.
            assert!(n.calendar.asked.is_empty());
            let store = n.calendar.sync.store.as_ref().unwrap();
            assert!(Before::load(store).left.is_empty(), "said once");
        });
    }

    #[test]
    fn quitting_a_change_refused_does_not_stop_the_others() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
        asking(&nimbra, cx, "me@example.com");
        let provider = nimbra.update(cx, |n, cx| {
            n.calendar.close_over();
            let provider = n.calendar.sync.provider(sample::HELLO).unwrap().clone();
            let (lunch, crit) = (find(n, "lunch"), find(n, "crit"));
            provider.delete(&lunch, Times::This).unwrap();
            let renamed = Draft {
                title: "Lunch, early".into(),
                ..Draft::of(&lunch)
            };
            let renamed = Change::Update {
                event: Box::new(lunch),
                draft: renamed,
                times: Times::This,
            };
            n.change_calendar(
                Done {
                    changes: vec![renamed],
                    ..Done::default()
                },
                cx,
            );
            n.answer_event(&crit, Answer::Maybe, Times::This, cx);
            n.finish_before_quit(cx);
            provider
        });
        assert_eq!(answer_at(&provider), Some(Answer::Maybe));
        assert_eq!(titles(&left(&nimbra, cx)), ["Lunch with Ana"]);
    }

    #[test]
    fn an_account_removed_hears_of_its_last_answer_once_the_request_has_gone() {
        for quits in [false, true] {
            let fake = Fake::new("me@example.com");
            let mut app = gpui::TestAppContext::single();
            let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
            let provider = asked(&nimbra, cx);
            nimbra.update(cx, |n, cx| {
                n.disconnect_calendar(sample::HELLO, cx);
                assert!(!n.is_calendar_connected(sample::HELLO));
                assert!(n.calendar.sync.parting.contains_key(sample::HELLO));
                assert_eq!(answer_at(&provider), Some(Answer::Waiting));
                if quits {
                    n.finish_before_quit(cx);
                }
            });
            if !quits {
                wait(cx, Duration::from_secs(5));
            }
            assert_eq!(fake.sent.lock().unwrap().len(), 1, "{quits}");
            assert_eq!(answer_at(&provider), Some(Answer::Yes), "{quits}");
            nimbra.read_with(cx, |n, _| {
                let sync = &n.calendar.sync;
                assert!(sync.parting.is_empty() && sync.line.is_idle());
                let store = sync.store.as_ref().unwrap();
                let account = sample::accounts().remove(1);
                assert_eq!(account.id, sample::HELLO);
                let month = Month::of(n.calendar.today());
                assert_eq!(kept::load(store, &account, &[month]), Agenda::default());
            });
        }
    }

    #[test]
    fn a_request_whose_mail_account_goes_is_not_sent_and_gives_no_yes() {
        let fake = Fake::new("me@example.com");
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        let provider = asked(&nimbra, cx);
        nimbra.update(cx, |n, _| n.abandon_sends(&n.account_id.clone()));
        let undo = undo_time(&nimbra, cx);
        wait(cx, undo);
        wait(cx, Duration::from_secs(5));
        assert!(fake.sent.lock().unwrap().is_empty());
        assert_eq!(answer_at(&provider), Some(Answer::Waiting));
        nimbra.read_with(cx, |n, _| {
            assert_eq!(find(n, "crit").answer, Some(Answer::Waiting));
        });
    }

    #[test]
    fn a_day_is_known_once_every_calendar_was_read_for_it() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
        asking(&nimbra, cx, "me@example.com");
        nimbra.update(cx, |n, _| {
            let crit = find(n, "crit");
            let time = (crit.start.moment(), crit.end.moment());
            assert!(n.knows_calendar_between(time));
            let month = Month::of(time.0.date_naive());
            let of = |n: &Nimbra| n.calendar.agendas[sample::HELLO].clone();
            let whole = of(n);
            // One of its calendars could not be read.
            let mut partly = whole.clone();
            partly.read.remove(&(month, "studio".to_string()));
            n.take_calendar(sample::HELLO, partly);
            assert!(!n.knows_calendar_between(time));
            n.take_calendar(sample::HELLO, whole.clone());
            assert!(n.knows_calendar_between(time));
            // One that goes and comes back has to be read again.
            let elsewhere = |calendars: &[Calendar]| Agenda {
                read: calendars
                    .iter()
                    .map(|c| (month.next(), c.id.clone()))
                    .collect(),
                calendars: calendars.to_vec(),
                months: [(month.next(), Vec::new())].into(),
            };
            n.take_calendar(sample::HELLO, elsewhere(&[]));
            n.take_calendar(sample::HELLO, elsewhere(&whole.calendars));
            assert!(of(n).months[&month].is_empty());
            assert!(!n.knows_calendar_between(time));
            n.take_calendar(sample::HELLO, whole.clone());
            assert!(n.knows_calendar_between(time));
            // It goes on after what was read.
            let far = time.0 + chrono::Duration::days(4000);
            assert!(!n.knows_calendar_between((time.0, far)));
            // A calendar that is new there, read for another month alone.
            let mut calendars = whole.calendars.clone();
            calendars.push(Calendar {
                id: "new".into(),
                ..calendars[0].clone()
            });
            n.take_calendar(sample::HELLO, elsewhere(&calendars));
            assert!(!n.knows_calendar_between(time));
            assert!(of(n).knows(month.next()));
        });
    }

    /// The month view, `by` months further at once, as with quick clicks on the arrow. Gives
    /// the month it ends on.
    fn fly_over(nimbra: &Entity<Nimbra>, cx: &mut Cx, by: usize) -> Month {
        nimbra.update(cx, |n, cx| {
            n.calendar.prefs.span = Span::Month;
            n.open_calendar(cx);
            for _ in 0..by {
                n.step_calendar(1, cx);
            }
            Month::of(n.calendar.day)
        })
    }

    fn knows(nimbra: &Entity<Nimbra>, cx: &mut Cx, month: Month) -> bool {
        nimbra.read_with(cx, |n, _| n.calendar.agendas[sample::HELLO].knows(month))
    }

    #[test]
    fn the_month_stopped_on_is_read_first_and_those_flown_over_are_not() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
        asking(&nimbra, cx, "me@example.com");
        let provider = breaks(&nimbra, cx, sample::HELLO, |_| Ok(()));
        let last = fly_over(&nimbra, cx, 20);
        nimbra.read_with(cx, |n, _| assert!(n.is_calendar_loading()));
        cx.run_until_parked();
        assert!(knows(&nimbra, cx, last));
        nimbra.read_with(cx, |n, _| assert!(!n.is_calendar_loading()));
        assert!(cx.debug_bounds("calendar-loading").is_none());
        // What was asked for at the first click, then what is looked at.
        let read = provider.read.lock().unwrap().clone();
        let flown = |day: &&NaiveDate| {
            let away = (last.first_day() - **day).num_days();
            (70..500).contains(&away)
        };
        assert_eq!(read.iter().find(flown), None, "{read:?}");
        let calendars = read.iter().filter(|day| **day == last.first_day()).count();
        let of_account =
            nimbra.read_with(cx, |n, _| n.calendar.agendas[sample::HELLO].calendars.len());
        assert_eq!(calendars, of_account, "each calendar once: {read:?}");
    }

    #[test]
    fn the_sign_of_loading_takes_nothing_from_the_title() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
        asking(&nimbra, cx, "me@example.com");
        for width in [1400., 907., 700.] {
            cx.simulate_resize(gpui::size(px(width), px(800.)));
            nimbra.update(cx, |n, cx| n.set_calendar_span(Span::Month, cx));
            cx.run_until_parked();
            let title = |cx: &mut Cx| cx.debug_bounds("calendar-title").expect("the title");
            let is_loading = nimbra.read_with(cx, |n, _| n.is_calendar_loading());
            assert!(!is_loading, "{width}");
            let before = title(cx);
            // As if nothing was read yet.
            let kept = nimbra.update(cx, |n, cx| {
                n.calendar.sync.read_at.clear();
                cx.notify();
                std::mem::take(&mut n.calendar.agendas)
            });
            cx.run_until_parked();
            assert!(cx.debug_bounds("calendar-loading").is_some(), "{width}");
            let after = title(cx).size.width;
            assert!(after >= before.size.width, "{width}: {after}, {before:?}");
            nimbra.update(cx, |n, cx| {
                n.calendar.agendas = kept;
                cx.notify();
            });
            cx.run_until_parked();
        }
    }

    #[test]
    fn beside_the_mail_the_sign_of_loading_is_in_the_margin_of_the_day() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
        asking(&nimbra, cx, "me@example.com");
        cx.simulate_resize(gpui::size(px(1480.), px(882.)));
        nimbra.update(cx, |n, cx| {
            n.calendar.solving = None;
            n.close_calendar(cx);
            n.open_day_panel(cx);
        });
        wait(cx, Duration::from_secs(1));
        let title = |cx: &mut Cx| cx.debug_bounds("day-panel-title").expect("the day");
        assert!(cx.debug_bounds("calendar-loading").is_none());
        let before = title(cx);
        // As if nothing was read yet.
        nimbra.update(cx, |n, cx| {
            n.calendar.sync.read_at.clear();
            n.calendar.agendas.clear();
            cx.notify();
        });
        cx.run_until_parked();
        let sign = cx.debug_bounds("calendar-loading").expect("the sign");
        assert_eq!(title(cx), before);
        assert!(sign.right() <= before.left(), "{sign:?} {before:?}");
        // The bar is all the panel's width: the sign is not over the email.
        let left = before.left() - px(18.);
        assert!(sign.left() >= left, "{sign:?} {before:?}");
    }

    #[test]
    fn a_month_that_could_not_be_read_says_so_and_is_read_again_soon() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
        asking(&nimbra, cx, "me@example.com");
        let provider = breaks(&nimbra, cx, sample::HELLO, |_| Ok(()));
        let there = nimbra.read_with(cx, |n, _| {
            let day = layout::first_of_month(n.calendar.day);
            layout::months_away(day, 6)
        });
        *provider.unreadable.lock().unwrap() = Some(there);
        let last = fly_over(&nimbra, cx, 6);
        assert_eq!(last.first_day(), there);
        cx.run_until_parked();
        assert!(!knows(&nimbra, cx, last));
        // Other months were read since: the note still stands.
        let trouble = |n: &Nimbra| n.calendar_trouble().map(|(_, trouble)| trouble);
        nimbra.read_with(cx, |n, _| {
            assert_eq!(trouble(n), Some(Trouble::Offline));
            assert!(!n.is_calendar_loading());
        });
        *provider.unreadable.lock().unwrap() = None;
        nimbra.update(cx, |n, cx| {
            let long_ago = Instant::now().checked_sub(SOON).unwrap();
            let read_at = n.calendar.sync.read_at.values_mut();
            read_at.for_each(|at| *at = long_ago);
            n.read_calendars(cx);
        });
        cx.run_until_parked();
        assert!(knows(&nimbra, cx, last));
        nimbra.read_with(cx, |n, _| assert_eq!(trouble(n), None));
    }

    /// Takes a while over the first change it hears of, and notes them as they get there.
    #[derive(Default)]
    struct Slow(Mutex<Vec<String>>);

    impl Provider for Slow {
        fn repeats(&self, _: &Event) -> anyhow::Result<nimbra_core::calendar::Repeats> {
            anyhow::bail!("not asked for here")
        }
        fn calendars(&self) -> anyhow::Result<Vec<Calendar>> {
            Ok(Vec::new())
        }

        fn events(
            &self,
            _: &str,
            _: DateTime<Utc>,
            _: DateTime<Utc>,
        ) -> anyhow::Result<Vec<Event>> {
            Ok(Vec::new())
        }

        fn search(&self, _: &str, _: &core::search::Asked) -> anyhow::Result<core::search::Found> {
            Ok(core::search::Found::default())
        }

        fn create(&self, _: &str, _: &Draft) -> anyhow::Result<Event> {
            anyhow::bail!("not asked for here")
        }

        fn update(&self, event: &Event, draft: &Draft, _: Times) -> anyhow::Result<Event> {
            if draft.title == "first" {
                std::thread::sleep(Duration::from_millis(60));
            }
            self.0.lock().unwrap().push(draft.title.clone());
            Ok(event.clone())
        }

        fn delete(&self, _: &Event, _: Times) -> anyhow::Result<()> {
            Ok(())
        }

        fn answer(&self, _: &Event, _: Answer, _: Times) -> anyhow::Result<()> {
            Ok(())
        }

        fn busy(
            &self,
            _: &[String],
            _: DateTime<Utc>,
            _: DateTime<Utc>,
        ) -> anyhow::Result<Vec<core::busy::Seen>> {
            Ok(Vec::new())
        }

        fn create_calendar(&self, _: &str) -> anyhow::Result<Calendar> {
            anyhow::bail!("not asked for here")
        }

        fn delete_calendar(&self, _: &str) -> anyhow::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn changes_reach_the_provider_in_the_order_they_were_made() {
        let slow = Arc::new(Slow::default());
        let account = sample::accounts().remove(0);
        let (start, end) = (book::tests::at(22, 9, 0), book::tests::at(22, 10, 0));
        let event = book::tests::event((&account.id, "mira"), "review", start, end);
        let line = Arc::new(Line::default());
        let telling = ["first", "second", "third"].map(|title| {
            let telling = Telling {
                reach: Reach {
                    provider: Some(slow.clone()),
                    account: account.clone(),
                },
                to: None,
                change: Change::Update {
                    draft: Draft {
                        title: title.into(),
                        ..Draft::of(&event)
                    },
                    event: Box::new(event.clone()),
                    times: Times::This,
                },
            };
            line.join(Work::Tell(1, vec![telling]));
            let line = line.clone();
            std::thread::spawn(move || match line.next() {
                Some(Ended::Told(told)) => assert!(told.failed.is_none()),
                _ => panic!("one is waiting"),
            })
        });
        for told in telling {
            told.join().unwrap();
        }
        assert_eq!(*slow.0.lock().unwrap(), ["first", "second", "third"]);
        assert!(line.next().is_none());
    }
}
