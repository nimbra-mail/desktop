//! An assistant asks to add, change, delete or answer an event (`assistants::EventAsked`): it
//! is shown whole, with everyone who gets an email for it, and only the user's yes does it.
//! It is then done as what the user does themselves (`save_written`, `delete_event`,
//! `answer_event`): with their Undo delay, by the same line to the providers.

use std::time::Duration;

use chrono::Datelike as _;
use nimbra_core::calendar::moving::Way;
use nimbra_core::calendar::{Answer, Draft, Guest, Repeats, Service, Times, When, anew, series};

use super::assistants::{self, Asking, Desk, EventAsked};
use super::card::{said_times, when_said};
use super::changes::{Change, rewritten};
use super::grid::title_of;
use super::*;
use crate::a11y::spoken_sentences;
use crate::app::{Answer as Waits, Ask, assistant_name, without_gaps};
use crate::mcp::access::{self, CalendarLevel};

/// How long the month of an event is waited for, when the app has not read it.
const READING: Duration = Duration::from_secs(20);
/// How often it is looked at, and whether the assistant still waits.
const LOOK: Duration = Duration::from_millis(500);

const CHANGED: &str =
    "The event changed in the meantime, so nothing was changed: read it again first.";
const UNREAD: &str = "Its calendar could not be read right now to make sure the event is still as the user saw it, so nothing was changed: try again in a moment.";
const ASKING_ELSE: &str = "Nimbra is asking the user something else: try again in a moment";

/// What the sheet shows, and the answer the assistant waits for.
pub(in crate::app) struct AssistantEvent {
    client: String,
    asking: Asking,
    /// Everyone who gets an email for it.
    told: Vec<Guest>,
    /// Of those, the addresses the user never wrote to.
    new: Vec<String>,
    /// How many times of the series' own go back to what the others are: `None` when nobody
    /// knows.
    lost: Option<usize>,
    answer: Waits<Result<String, String>>,
}

/// How a guest is in what is asked.
#[derive(Clone, Copy, PartialEq)]
enum Guested {
    Stays,
    Added,
    Removed,
}

fn is_among(guests: &[Guest], guest: &Guest) -> bool {
    let mut guests = guests.iter();
    guests.any(|other| other.email.trim().eq_ignore_ascii_case(guest.email.trim()))
}

impl AssistantEvent {
    pub(in crate::app) fn deletes(&self) -> bool {
        matches!(self.asking.change, Change::Delete { .. })
    }

    /// The sheet's title, what it says under it, and its yes.
    pub(in crate::app) fn words(&self) -> (SharedString, SharedString, SharedString) {
        let name = crate::app::short(&assistant_name(&self.client), 30);
        let calendar = format!(
            "{} · {}",
            self.asking.calendar_name, self.asking.account_label
        );
        match &self.asking.change {
            Change::Update { .. } | Change::Move { .. } => (
                t!("calendar-assistant-change-title", name = &name),
                t!(
                    "calendar-assistant-change-body",
                    name = &name,
                    calendar = calendar
                ),
                t!("calendar-save"),
            ),
            Change::Delete { .. } => (
                t!("calendar-assistant-delete-title", name = &name),
                t!(
                    "calendar-assistant-delete-body",
                    name = &name,
                    calendar = calendar
                ),
                t!("calendar-delete"),
            ),
            Change::Answer { .. } => (
                t!("calendar-assistant-answer-title", name = &name),
                t!(
                    "calendar-assistant-answer-body",
                    name = &name,
                    calendar = calendar
                ),
                t!("calendar-assistant-answer"),
            ),
            _ => (
                t!("calendar-assistant-add-title", name = &name),
                t!(
                    "calendar-assistant-add-body",
                    name = &name,
                    calendar = calendar
                ),
                t!("calendar-assistant-add"),
            ),
        }
    }

    /// The event as it is to be, and as it is now when that is another.
    fn event(&self) -> (Event, Option<&Event>) {
        match &self.asking.change {
            Change::Update { event, draft, .. } | Change::Move { event, draft, .. } => {
                (rewritten(event, draft), Some(event))
            }
            Change::Delete { event, .. } | Change::Answer { event, .. } => {
                ((**event).clone(), None)
            }
            change => (written(change), None),
        }
    }

    fn guests(&self) -> Vec<(Guest, Guested)> {
        let (event, was) = self.event();
        let before = was.map_or(&[][..], |was| &was.guests);
        let is_changed = was.is_some();
        let stays = event.guests.iter().map(|guest| {
            let is_added = is_changed && !is_among(before, guest);
            let how = if is_added {
                Guested::Added
            } else {
                Guested::Stays
            };
            (guest.clone(), how)
        });
        let gone = before
            .iter()
            .filter(|guest| !is_among(&event.guests, guest));
        stays
            .chain(gone.map(|guest| (guest.clone(), Guested::Removed)))
            .collect()
    }

    /// How it repeats once it is done, in the form's words, and how it did where that changes.
    fn repeats(&self) -> Option<(String, Option<String>)> {
        let day = |when: When| when.moment().date_naive();
        let said = |repeat, on| repeat::Rule::of(repeat, on).said().to_string();
        match &self.asking.change {
            Change::Create { draft, .. } => {
                let repeat = draft.repeat.as_ref()?;
                Some((said(Some(repeat), day(draft.start)), None))
            }
            Change::Update { event, draft, .. } => {
                let at = day(event.original.unwrap_or(event.start));
                let was = match draft.was.as_ref()? {
                    Repeats::Once => said(None, at),
                    Repeats::Series(series) if series.repeat.is_none() => {
                        t!("calendar-assistant-repeat-other").to_string()
                    }
                    Repeats::Series(series) => said(series.repeat.as_ref(), at),
                };
                let is_moved_alone = event.original.is_some_and(|at| at != event.start);
                let on = if is_moved_alone { at } else { day(draft.start) };
                Some((said(draft.repeat.as_ref(), on), Some(was)))
            }
            _ => None,
        }
    }

    fn times(&self) -> Option<SharedString> {
        let (event, times) = self.asking.change.about()?;
        said_times(event, times)
    }

    /// What comes of it, under the event: who hears of it, and what a series loses.
    fn comes_of_it(&self) -> Vec<(SharedString, bool)> {
        let mut said = Vec::new();
        let event = self.asking.change.about().map(|(event, _)| event);
        let has_guests = !self.event().0.guests.is_empty();
        let is_answer = matches!(self.asking.change, Change::Answer { .. });
        match (&self.told[..], &self.asking.change) {
            ([], _) if has_guests && !is_answer && !self.asking.is_in().invites => {
                said.push((t!("calendar-guests-not-told"), false));
            }
            ([], _) => said.push((t!("calendar-assistant-told-nobody"), false)),
            ([one], Change::Answer { .. }) => {
                let name = form::name_of(one);
                said.push((t!("calendar-assistant-gets-answer", name = name), false));
            }
            (told, _) => said.push((t!("calendar-assistant-told", n = told.len()), false)),
        }
        if !self.new.is_empty() {
            let n = self.new.len();
            said.push((t!("calendar-assistant-told-new", n = n), true));
        }
        match &self.asking.change {
            // The other times can have more guests than this one.
            Change::Delete { times, .. } if *times != Times::This && !self.told.is_empty() => {
                said.push((t!("calendar-all-get-cancellation"), false));
            }
            Change::Update {
                event,
                draft,
                times: Times::Following,
            } if !self.told.is_empty() && (draft.was.is_none() || anew::is_split(event, draft)) => {
                said.push((t!("calendar-guests-get-split"), false));
            }
            _ => {}
        }
        match &self.asking.change {
            Change::Update { draft, .. }
                if draft.repeat.is_none() && matches!(draft.was, Some(Repeats::Series(_))) =>
            {
                said.push((t!("calendar-assistant-repeat-stops"), true));
            }
            Change::Move {
                way: Way::Copied, ..
            } => {
                let to = self.asking.to.as_ref().map_or("", |to| to.name.as_str());
                let from = self.asking.calendar_name.as_str();
                said.push((t!("calendar-assistant-copied", to = to, from = from), false));
            }
            _ => {}
        }
        if event.is_some_and(|event| event.series.is_some()) {
            match self.lost {
                Some(0) => {}
                Some(n) => said.push((t!("calendar-times-lost", n = n), true)),
                None => said.push((t!("calendar-times-lost-some"), true)),
            }
        }
        if matches!(&self.asking.change, Change::Create { draft, .. } if draft.video) {
            said.push((t!("calendar-assistant-video"), false));
        }
        said
    }
}

/// Whether the provider has `seen` as the user saw it. Blocking (network).
fn still_there(provider: &dyn Provider, seen: &Event) -> anyhow::Result<bool> {
    let first = seen.start.moment().date_naive();
    let first = first.with_day(1).unwrap_or(first);
    let next = first + chrono::Months::new(1);
    let bounds = |day| nimbra_core::calendar::midnight(day).to_utc();
    let events = provider.events(&seen.calendar, bounds(first), bounds(next))?;
    let now = events.into_iter().find(|event| event.id == seen.id);
    Ok(now.is_some_and(|mut now| {
        // The user's own color for it is only kept here.
        now.color = seen.color;
        assistants::is_as_seen(seen, &now)
    }))
}

/// When it is, with its year unless that is this one, or both when it ends in another: nothing
/// around the sheet says it, and an assistant can take one year for another. An hour the clock
/// shows twice that day has its offset.
fn when_with_year(event: &Event, this_year: i32) -> String {
    let mut said = when_said(event);
    let twice = [event.start, event.end].into_iter().filter_map(|when| {
        let When::At(at) = when else { return None };
        let at = at.with_timezone(&Local);
        let same = at.naive_local().and_local_timezone(Local);
        matches!(same, chrono::LocalResult::Ambiguous(..)).then(|| at.format("UTC%:z").to_string())
    });
    let twice: Vec<String> = twice.collect();
    if !twice.is_empty() {
        said = format!("{said} · {}", twice.join(" – "));
    }
    let year = event.start.moment().year();
    let last = match event.end {
        When::Day(after) => nimbra_core::calendar::last_day(after).year(),
        When::At(at) => at.with_timezone(&Local).year(),
    };
    match (year, last) {
        (year, last) if year != last => format!("{said} · {year} – {last}"),
        (year, _) if year != this_year => format!("{said} · {year}"),
        _ => said,
    }
}

/// The event that a new one's draft makes, to show it.
fn written(change: &Change) -> Event {
    let Change::Create {
        account,
        calendar,
        draft,
    } = change
    else {
        unreachable!("only a new event has no other");
    };
    changes::made(account, calendar, draft)
}

/// Everyone who gets an email for `change`, once each.
fn told_of(change: &Change, calendar: &Calendar, service: Option<Service>) -> Vec<Guest> {
    let organizer = |event: &Event| {
        let organizer = event.to_ask().filter(|_| !event.mine);
        organizer.cloned()
    };
    let mut told: Vec<Guest> = match change {
        // One that goes to another calendar had none.
        Change::Create { draft, .. } | Change::Move { draft, .. } => draft.guests.clone(),
        Change::Update {
            event,
            draft,
            times,
        } => {
            let is_heard = match service {
                Some(service) => series::is_heard(service, event, draft, *times),
                None => !series::is_own(event, draft),
            };
            if !is_heard {
                return Vec::new();
            }
            let guests = draft.guests.iter().chain(&event.guests).cloned();
            organizer(event).into_iter().chain(guests).collect()
        }
        Change::Delete { event, .. } => event.guests.clone(),
        // The provider sends it, whoever writes to the guests of the user's own.
        Change::Answer { event, .. } => return organizer(event).into_iter().collect(),
        _ => Vec::new(),
    };
    if !calendar.invites {
        return Vec::new();
    }
    let mut seen = HashSet::new();
    told.retain(|guest| seen.insert(guest.email.trim().to_lowercase()));
    told
}

impl Nimbra {
    /// What is known of the calendars, for the assistants' server.
    pub(in crate::app) fn calendar_desk(&self) -> Desk {
        self.calendar.desk(self.my_addresses())
    }

    /// An assistant asks for something to be done to an event: it is shown, and only a yes does
    /// it. One question at a time, and never in the sample.
    pub(in crate::app) fn ask_about_event_for_assistant(
        &mut self,
        asked: EventAsked,
        cx: &mut Context<Self>,
    ) {
        if self.is_demo() {
            let why = "Nimbra is showing a sample calendar: nothing can be changed";
            let _ = asked.answer.send(Err(why.into()));
            return;
        }
        if self.confirm.is_some() {
            let _ = asked.answer.send(Err(ASKING_ELSE.into()));
            return;
        }
        if self.is_there(&asked.asking.change) {
            return self.show_event_for_assistant(asked, cx);
        }
        // Not read here yet, or some time ago: what is shown is what the app has.
        let Some((event, _)) = asked.asking.change.about() else {
            let _ = asked.answer.send(Err(assistants::NO_CALENDAR.into()));
            return;
        };
        let (account, month) = (
            event.account.clone(),
            Month::of(event.start.moment().date_naive()),
        );
        let since = Instant::now();
        cx.spawn(async move |this, cx| {
            let mut asked = Some(asked);
            for _ in 0..READING.as_millis() / LOOK.as_millis() {
                let is_over = this
                    .update(cx, |this, cx| {
                        let Some(waits) = asked.take_if(|asked| {
                            asked.answer.is_canceled() || this.is_there(&asked.asking.change)
                        }) else {
                            return this.read_for_assistant(&account, month, since, cx);
                        };
                        if !waits.answer.is_canceled() {
                            this.show_event_for_assistant(waits, cx);
                        }
                        true
                    })
                    .unwrap_or(true);
                if is_over {
                    break;
                }
                cx.background_executor().timer(LOOK).await;
            }
            if let Some(asked) = asked {
                let _ = asked.answer.send(Err(CHANGED.into()));
            }
        })
        .detach();
    }

    /// Reads `month` once more, unless it was since. Whether it was: what is here is then all
    /// there is.
    fn read_for_assistant(
        &mut self,
        account: &str,
        month: Month,
        since: Instant,
        cx: &mut Context<Self>,
    ) -> bool {
        let sync = &self.calendar.sync;
        let read_at = sync.read_at.get(&(account.to_string(), month));
        if read_at.is_some_and(|at| *at >= since) {
            return true;
        }
        let mut accounts = self.calendar.prefs.accounts.iter();
        let known = accounts.find(|known| known.id == account).cloned();
        let Some(known) = known.filter(|_| !sync.is_reading(account)) else {
            return !self.is_calendar_connected(account);
        };
        self.read_calendar_account(known, [month].into(), cx);
        false
    }

    /// What `change` is about is here, as the assistant saw it. A new event only needs its
    /// calendar.
    fn is_there(&self, change: &Change) -> bool {
        let takes_events = |account: &str, calendar: &str| {
            let mut calendars = self.calendar.book.calendars.iter();
            calendars.any(|c| c.account == account && c.id == calendar && c.writable)
        };
        let goes_somewhere = match change {
            Change::Create {
                account, calendar, ..
            } => return takes_events(account, calendar),
            Change::Move { to, .. } => takes_events(&to.0, &to.1),
            _ => true,
        };
        goes_somewhere
            && change.about().is_some_and(|(event, _)| {
                let now = self.calendar.book.find(&EventKey::of(event));
                now.is_some_and(|now| assistants::is_as_seen(event, now))
            })
    }

    pub(super) fn show_event_for_assistant(&mut self, asked: EventAsked, cx: &mut Context<Self>) {
        // Something else may have come up while its month was read.
        if self.confirm.is_some() {
            let _ = asked.answer.send(Err(ASKING_ELSE.into()));
            return;
        }
        if let Err(why) = self.can_be_done(&asked.asking.change) {
            let _ = asked.answer.send(Err(why.into()));
            return;
        }
        let shown = Arc::new(self.event_asked(asked));
        // Not held on to: closing the sheet drops the question, which is its no.
        let waits = Arc::downgrade(&shown);
        self.confirm = Some(Ask::EventForAssistant(shown));
        cx.notify();
        if self.is_demo() {
            return;
        }
        // Nimbra may be behind the assistant's window, or Settings in front of the sheet's.
        cx.activate(true);
        cx.defer(crate::show_main_window);
        // It closes with the assistant's patience: a yes after that would do something it was
        // told is not done.
        cx.spawn(async move |this, cx| {
            let mut left = crate::mcp::SEND_WAIT;
            let is_waited_for = || {
                let shown = waits.upgrade();
                shown.is_some_and(|shown| shown.answer.is_waited_for())
            };
            while is_waited_for() && !left.is_zero() {
                cx.background_executor().timer(LOOK).await;
                left = left.saturating_sub(LOOK);
            }
            let Some(shown) = waits.upgrade() else {
                return;
            };
            this.update(cx, |this, cx| {
                let is_its = |confirm: &mut Ask| {
                    matches!(confirm, Ask::EventForAssistant(asked) if Arc::ptr_eq(asked, &shown))
                };
                if this.confirm.take_if(is_its).is_some() {
                    cx.notify();
                }
            })
            .ok();
            shown.answer.give(Err(crate::mcp::NO_ANSWER.into()));
        })
        .detach();
    }

    fn event_asked(&self, asked: EventAsked) -> AssistantEvent {
        let EventAsked {
            client,
            asking,
            answer,
        } = asked;
        let event = asking.change.about().map(|(event, _)| event);
        let service = event.and_then(|event| self.service_of(event));
        let told = told_of(&asking.change, asking.is_in(), service);
        let emails: Vec<&str> = told.iter().map(|guest| guest.email.as_str()).collect();
        let mine = self.my_addresses();
        let mut new = self.never_written_to([&emails.join(","), "", ""]);
        new.retain(|email| !mine.contains(email));
        if self.is_demo() {
            let known = sample::people();
            new.retain(|email| !known.iter().any(|guest| guest.email == *email));
        }
        let lost = match &asking.change {
            Change::Update {
                event,
                draft,
                times,
            } => {
                let alone = asking.alone.clone();
                let alone = alone.map(|alone| self.with_those_waiting(alone, event));
                series::lost(alone.as_deref(), event, draft, *times)
            }
            _ => Some(0),
        };
        AssistantEvent {
            client,
            asking,
            told,
            new,
            lost,
            answer: Waits::new(answer),
        }
    }

    /// Whether the user could do it themselves now. What is being written in the form is
    /// theirs: nothing changes under it.
    fn can_be_done(&self, change: &Change) -> Result<(), &'static str> {
        let Some((event, _)) = change.about() else {
            return Ok(());
        };
        const ON_ITS_WAY: &str = "The user cannot change that event right now, or another change to it is on its way: nothing was changed.";
        let key = EventKey::of(event);
        // What would be done to it goes with what waits: into a whole series, or in the
        // calendar it leaves, and the sheet says neither.
        let mut waiting = self.calendar.sync.outbox.changes();
        if changes::is_not_made_yet(event) || waiting.any(|change| change.is_of(&key)) {
            return Err(ON_ITS_WAY);
        }
        let form = self.calendar.form.as_ref();
        let written = form.and_then(|form| form.event());
        if written.is_some_and(|written| key.is(written)) {
            return Err("The user is changing that event themselves: nothing was changed.");
        }
        let can = match change {
            Change::Answer { .. } => {
                self.is_answerable(event) && !self.is_calendar_event_leaving(event)
            }
            Change::Update { draft, .. } if series::is_own(event, draft) => {
                self.is_editable(event) || self.is_only_remindable(event)
            }
            _ => self.is_editable(event),
        };
        match can {
            true => Ok(()),
            false => Err(ON_ITS_WAY),
        }
    }

    /// The user said yes. An event that is there is read once more first: it can have changed
    /// elsewhere while they looked at it, and they said yes to what they saw.
    pub(in crate::app) fn yes_for_assistant(
        &mut self,
        asked: Arc<AssistantEvent>,
        cx: &mut Context<Self>,
    ) {
        let Some((event, _)) = asked.asking.change.about() else {
            return self.change_for_assistant(&asked, cx);
        };
        let seen = event.clone();
        let mut accounts = self.calendar.prefs.accounts.iter();
        let Some(account) = accounts.find(|a| a.id == seen.account).cloned() else {
            return self.change_for_assistant(&asked, cx);
        };
        let provider = self.calendar.sync.provider(&account.id).cloned();
        let read = move || {
            let provider = match provider {
                Some(provider) => provider,
                None => sync::connect(&account)?,
            };
            still_there(&*provider, &seen)
        };
        cx.spawn(async move |this, cx| {
            let refuse = |why: &str| asked.answer.give(Err(why.into()));
            match within(cx.background_executor(), read).await {
                Err(_) => refuse(UNREAD),
                Ok(false) => refuse(CHANGED),
                Ok(true) => {
                    this.update(cx, |this, cx| this.change_for_assistant(&asked, cx))
                        .ok();
                }
            }
        })
        .detach();
    }

    /// It is done as if the user did it, unless something is not as it was when they were
    /// asked.
    pub(in crate::app) fn change_for_assistant(
        &mut self,
        asked: &AssistantEvent,
        cx: &mut Context<Self>,
    ) {
        // It hung up, and nobody would hear that it is done.
        if !asked.answer.is_waited_for() {
            return;
        }
        let refuse = |why: &str| asked.answer.give(Err(why.into()));
        let calendar = &asked.asking.calendar;
        let access = access::loaded().unwrap_or_default();
        let is_allowed = |calendar: &Calendar| {
            let key = prefs::key_of(&calendar.account, &calendar.id);
            access.calendar_level(&key) >= CalendarLevel::Change
        };
        let are_allowed = is_allowed(calendar) && is_allowed(asked.asking.is_in());
        if access.allowed(&asked.client) != Some(true) || !are_allowed {
            return refuse(assistants::NOT_ALLOWED);
        }
        let change = &asked.asking.change;
        if !self.is_there(change) {
            return refuse(CHANGED);
        }
        if let Err(why) = self.can_be_done(change) {
            return refuse(why);
        }
        let hold = crate::outbox::undo_delay(self.settings.undo_send).as_secs();
        match change.clone() {
            Change::Create { draft, .. } => {
                self.save_written(None, calendar, draft, Times::This, cx);
            }
            Change::Update {
                event,
                draft,
                times,
            } => {
                let draft = Draft {
                    agreed: asked.lost.unwrap_or(usize::MAX),
                    ..draft
                };
                self.save_written(Some(*event), calendar, draft, times, cx);
            }
            Change::Move { event, draft, .. } => {
                self.save_elsewhere(*event, asked.asking.is_in(), draft, cx);
            }
            Change::Delete { event, times } => self.delete_event(*event, times, cx),
            Change::Answer {
                event,
                answer,
                times,
            } => self.answer_event(&event, answer, times, cx),
            _ => return refuse("Nimbra does not do that for assistants."),
        }
        let told = match asked.told.is_empty() {
            true => "Nobody gets an email.",
            false => "Its provider then writes to those who are to hear of it.",
        };
        asked.answer.give(Ok(match hold {
            0 => format!("The user said yes in Nimbra: it is on its way to the calendar. {told}"),
            _ if change.is_new_and_unheard() => format!(
                "The user said yes in Nimbra: it is on its way to the calendar. They can still undo it for {hold} seconds. {told}"
            ),
            _ => format!(
                "The user said yes in Nimbra: it goes to the calendar in {hold} seconds, unless they press Undo. {told}"
            ),
        }));
    }

    /// The event an assistant asks about, as the sheet shows it: every part of it, what each
    /// was where it changes, everyone on it, and what comes of it.
    pub(in crate::app) fn event_for_assistant(
        &self,
        t: &Theme,
        asked: &AssistantEvent,
    ) -> AnyElement {
        let (event, was) = asked.event();
        let mut rows: Vec<AnyElement> = Vec::new();
        let row = |label: SharedString, value: String, was: Option<String>| {
            let was = was.map(|was| match was.trim().is_empty() {
                true => t!("calendar-assistant-was-empty"),
                false => t!("calendar-assistant-was", value = was),
            });
            let said = [value.clone(), was.clone().unwrap_or_default().to_string()];
            let value = div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(dp(2.))
                .whitespace_normal()
                .when(!value.is_empty(), |d| d.child(value))
                .children(was.map(|was| div().text_color(t.text3).child(was)));
            labelled(t, label, spoken_sentences(said), value.into_any_element())
        };
        let this_year = Local::now().year();
        // As it was, where it changes.
        let before = |of: &dyn Fn(&Event) -> String| {
            let was = was.map(of);
            was.filter(|was| *was != of(&event))
        };
        rows.push(row(
            t!("calendar-title"),
            title_of(&event).to_string(),
            before(&|event| title_of(event).to_string()),
        ));
        if let Some(to) = &asked.asking.to {
            let from = &asked.asking;
            rows.push(row(
                t!("calendar-calendar"),
                format!("{} · {}", to.name, to.label),
                Some(format!("{} · {}", from.calendar_name, from.account_label)),
            ));
        }
        // By when it is and not by what is said of it: two can be said the same.
        let was_when = was.filter(|was| (was.start, was.end) != (event.start, event.end));
        rows.push(row(
            t!("calendar-assistant-when"),
            when_with_year(&event, this_year),
            was_when.map(|was| when_with_year(was, this_year)),
        ));
        if let Some((repeat, was)) = asked.repeats() {
            rows.push(row(t!("calendar-repeat"), repeat, was));
        }
        if let Some(times) = asked.times() {
            rows.push(row(t!("calendar-assistant-which"), times.to_string(), None));
        }
        if let Change::Answer { answer, .. } = &asked.asking.change {
            let said = match answer {
                Answer::Yes => t!("calendar-yes"),
                Answer::Maybe => t!("calendar-maybe"),
                _ => t!("calendar-no"),
            };
            rows.push(row(
                t!("calendar-assistant-your-answer"),
                said.to_string(),
                None,
            ));
        }
        let place = |event: &Event| links::Linked::plain(&event.place).text;
        if !place(&event).is_empty() || before(&place).is_some() {
            rows.push(row(
                t!("calendar-assistant-place"),
                place(&event),
                before(&place),
            ));
        }
        if let Some(organizer) = event.to_ask().filter(|_| !event.mine) {
            rows.push(self.people_for_assistant(
                t,
                t!("calendar-assistant-organizer"),
                asked,
                &[(organizer.clone(), Guested::Stays)],
            ));
        }
        let guests = asked.guests();
        if !guests.is_empty() {
            rows.push(self.people_for_assistant(
                t,
                t!("calendar-assistant-guests"),
                asked,
                &guests,
            ));
        }
        let all_day =
            |event: &Event| remind::said(event.reminder, event.start.is_day()).to_string();
        let is_theirs = matches!(
            asked.asking.change,
            Change::Create { .. } | Change::Update { .. } | Change::Move { .. }
        );
        if is_theirs && (event.reminder.is_some() || before(&all_day).is_some()) {
            rows.push(row(
                t!("calendar-reminder"),
                all_day(&event),
                before(&all_day),
            ));
        }
        // What an assistant wrote shows to the letter: some providers read links in it.
        let is_written = was.is_none_or(|was| was.notes != event.notes) && is_theirs;
        let notes = |notes: &str| match is_written {
            true => without_gaps(notes),
            false => without_gaps(&links::Linked::notes(notes).text),
        };
        let was_notes = was.filter(|was| was.notes != event.notes);
        if !event.notes.trim().is_empty() || was_notes.is_some() {
            let was = was_notes.map(|was| without_gaps(&links::Linked::notes(&was.notes).text));
            rows.push(row(t!("calendar-description"), notes(&event.notes), was));
        }
        let last = rows.len().saturating_sub(1);
        let comes_of_it = asked.comes_of_it();
        div()
            .flex()
            .flex_col()
            .gap(dp(10.))
            .child(
                div()
                    .id("assistant-event")
                    .flex()
                    .flex_col()
                    .px(dp(12.))
                    .py(dp(4.))
                    .max_h(dp(320.))
                    .overflow_y_scroll()
                    .rounded(dp(10.))
                    .bg(t.surface)
                    .border_1()
                    .border_color(t.border)
                    .text_size(dp(13.))
                    .children(rows.into_iter().enumerate().map(|(at, row)| {
                        div()
                            .flex_none()
                            .when(at < last, |d| d.border_b_1().border_color(t.border))
                            .child(row)
                    })),
            )
            // Always in sight, however long the event is.
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(dp(4.))
                    .text_size(dp(13.))
                    .children(
                        comes_of_it
                            .into_iter()
                            .enumerate()
                            .map(|(at, (said, warns))| {
                                div()
                                    .id(("assistant-event-said", at))
                                    .role(gpui::Role::Label)
                                    .aria_label(said.clone())
                                    .text_color(if warns { t.rose } else { t.text2 })
                                    .child(said)
                            }),
                    ),
            )
            .into_any_element()
    }

    /// People by name and address, each with what is to know of them: never written to, added
    /// or taken out.
    fn people_for_assistant(
        &self,
        t: &Theme,
        label: SharedString,
        asked: &AssistantEvent,
        people: &[(Guest, Guested)],
    ) -> AnyElement {
        let mut said = Vec::new();
        let lines: Vec<AnyElement> = people
            .iter()
            .map(|(guest, how)| {
                let name = match guest.name.trim() {
                    "" => guest.email.clone(),
                    name if name.eq_ignore_ascii_case(&guest.email) => guest.email.clone(),
                    name => format!("{name} <{}>", guest.email),
                };
                let is_new = asked.new.contains(&guest.email.trim().to_lowercase());
                let marks = [
                    (*how == Guested::Added)
                        .then(|| (t!("calendar-assistant-guest-added"), t.text3)),
                    (*how == Guested::Removed)
                        .then(|| (t!("calendar-assistant-guest-removed"), t.text3)),
                    guest.optional.then(|| (t!("calendar-optional"), t.text3)),
                    is_new.then(|| (t!("app-assistant-send-new"), t.rose)),
                ];
                let marks: Vec<_> = marks.into_iter().flatten().collect();
                let mut words = vec![name.clone()];
                words.extend(marks.iter().map(|(mark, _)| mark.to_string()));
                said.push(words.join(", "));
                div()
                    .flex()
                    .flex_wrap()
                    .gap_x(dp(6.))
                    .child(div().min_w_0().child(name))
                    .children(
                        marks
                            .into_iter()
                            .map(|(mark, tone)| div().flex_none().text_color(tone).child(mark)),
                    )
                    .into_any_element()
            })
            .collect();
        let value = div().flex_1().min_w_0().flex().flex_col().children(lines);
        labelled(t, label, spoken_sentences(said), value.into_any_element())
    }
}

fn labelled(t: &Theme, label: SharedString, said: String, value: AnyElement) -> AnyElement {
    div()
        .id(SharedString::from(format!("assistant-event-{label}")))
        .role(gpui::Role::Label)
        .aria_label(label.clone())
        .aria_description(said)
        .flex()
        .gap(dp(8.))
        .py(dp(8.))
        .child(
            div()
                .w(dp(88.))
                .flex_none()
                .text_color(t.text3)
                .child(label),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .text_color(t.text)
                .child(value),
        )
        .into_any_element()
}

#[cfg(test)]
#[path = "assistant_sheet_tests.rs"]
mod tests;
