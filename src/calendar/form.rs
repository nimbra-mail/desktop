//! Making an event, or changing one: beside its time on the calendar's page, or in the day
//! panel next to the mail. Its guests are invited by its calendar's provider.

use std::rc::Rc;

use gpui::ScrollHandle;
use nimbra_core::calendar::{
    Account, Answer, Draft, Guest, Reminds, Service, Times, When, planning,
};

use super::anew::Present;
use super::book::Stretch;
use super::changes::Change;
use super::description::Description;
use super::elsewhere::Elsewhere;
use super::grid::{Where, minute_of, whens};
use super::repeat::{self, Ending, Number, Rule, Unit};
use super::sentence::Understood;
use super::sync::{Done, Unsaved};
use super::*;
use crate::input::{InputEvent, TextInput};
use crate::when;

/// The key context of the form: the calendar's and the mail's single letters stay off in it.
pub const CONTEXT: &str = "CalendarForm";
/// A list's row, and how much of a list shows at once.
const ROW: f32 = 30.;
const LIST: f32 = 236.;
/// The people suggested at once.
const SUGGESTED: usize = 4;
/// What a new event lasts.
pub(super) const HOUR: i64 = 60;

/// Over an account's calendars in their list: its name, and the room between two accounts.
const HEAD: f32 = 28.;
const HEAD_GAP: f32 = 6.;

/// Where each row of the calendars' list starts, by whether an account's name is over it.
fn tops(heads: &[bool]) -> Vec<f32> {
    let mut top = 0.;
    let start = |(i, head): (usize, &bool)| {
        if *head {
            top += HEAD + if i > 0 { HEAD_GAP } else { 0. };
        }
        let at = top;
        top += ROW;
        at
    };
    heads.iter().enumerate().map(start).collect()
}

/// What a list of the form chooses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choosing {
    Day,
    /// Of an event of whole days.
    LastDay,
    Start,
    End,
    Calendar,
    Repeat,
    Reminder,
    /// How often it repeats is counted in days, weeks...
    Unit,
    Color,
    /// Whether it stops repeating, and on which day.
    Ending,
    Until,
}

const CHOOSERS: usize = Choosing::Until as usize + 1;

pub struct Form {
    /// The event being changed; a new one without.
    event: Option<Event>,
    /// The name a new one is made by, once however often it is asked for (`Draft::key`).
    key: String,
    pub place: Where,
    title: Entity<TextInput>,
    person: Entity<TextInput>,
    /// The same for those who may come or not (`optional`), and whether their line was
    /// asked for.
    optional_person: Entity<TextInput>,
    pub optional_line: bool,
    /// What its title says, written as a sentence.
    pub quick: quick::Quick,
    /// Which of the two was typed in last: who is suggested goes on its line.
    types_optional: bool,
    room: Entity<TextInput>,
    pub(super) description: Description,
    pub guests: Vec<Guest>,
    suggested: Vec<Guest>,
    /// The suggestion the arrows are on.
    suggestion: usize,
    calendar: Option<(String, String)>,
    /// Who keeps that calendar: each repeats events its own way.
    pub service: Service,
    start: DateTime<Local>,
    end: DateTime<Local>,
    /// It is of whole days, and has no hours.
    all_day: bool,
    /// How many of them.
    days: i64,
    pub repeat: Rule,
    /// How the event being changed repeats, and whether the user picks another way.
    pub present: Present,
    pub anew: bool,
    every: Entity<TextInput>,
    times: Entity<TextInput>,
    pub date_focus: Vec<gpui::FocusHandle>,
    /// The one Tab stops at, once the arrows or a click went to it.
    pub date_at: Option<usize>,
    reminder: remind::Chosen,
    /// What its calendar gives new events.
    reminds: Reminds,
    /// Someone else's meeting: the user's own reminder is all there is to change.
    only_reminder: bool,
    /// The keys' place on each of its choosers, by `Choosing`.
    choosers: [gpui::FocusHandle; CHOOSERS],
    video: bool,
    /// Its own, or its calendar's without.
    pub color: Option<u32>,
    /// What its two boxes say, where they show (`offers_free`, `offers_private`).
    free: bool,
    marked_private: bool,
    /// Its calendar can have private events.
    keeps_private: bool,
    /// The same of events that leave the user available.
    keeps_free: bool,
    /// Its calendar's provider writes to guests.
    invites: bool,
    /// The event a new one is a copy of.
    pub copied: Option<duplicate::Copied>,
    /// The file in an email a new one is from.
    pub from_file: Option<from_file::FromFile>,
    /// Which other calendars the event being changed can go to.
    pub(super) elsewhere: Elsewhere,
    pub(super) choosing: Option<Choosing>,
    /// The row the arrows are on in the open list, and the month its days are of.
    pub(super) at: usize,
    month: NaiveDate,
    scroll: ScrollHandle,
    /// Its fields, which scroll over its buttons in a low window.
    fields: ScrollHandle,
    /// What was typed for a guest is nobody known, and no address.
    unknown: bool,
    /// Which times of a repeating event it is for, being asked.
    pub which: Option<series::Which>,
    /// When its guests are busy.
    pub together: together::Together,
    _events: Vec<gpui::Subscription>,
}

impl Form {
    /// Its hours, or `None` for whole days.
    pub fn times(&self) -> Option<Stretch> {
        (!self.all_day).then_some((self.start, self.end))
    }

    /// The event being changed.
    pub fn event(&self) -> Option<&Event> {
        self.event.as_ref()
    }

    /// Its guests, but for one still being typed.
    pub fn people(&self) -> &[Guest] {
        &self.guests
    }

    /// The id its event has here until its provider gives it one.
    pub fn id(&self) -> String {
        format!("{}{}", super::changes::NOT_YET, self.key)
    }

    /// With the reminder its calendar gives new events.
    pub fn remind_as_usual(&mut self) {
        self.reminder = Default::default();
    }

    /// The account its calendar is in.
    pub fn account(&self) -> Option<&str> {
        self.calendar.as_ref().map(|(account, _)| account.as_str())
    }

    pub fn starts(&self) -> DateTime<Local> {
        self.start
    }

    /// Puts it at another time, as long as it is.
    pub fn put_at(&mut self, start: DateTime<Local>) {
        use chrono::Timelike as _;
        if start.date_naive() != self.start.date_naive() {
            self.move_to(start.date_naive());
        }
        self.start_at(start.hour() * 60 + start.minute());
    }

    /// `change` made the event being changed: it goes on with that one, as it shows `now`.
    /// Whether it did.
    pub fn follow(&mut self, change: &Change, now: Event) -> bool {
        let event = self.event.as_mut();
        let is_its = event.filter(|event| change.makes(&event.id));
        is_its.map(|event| *event = now).is_some()
    }

    /// Writes the sample's event (`screens`).
    pub fn fill(&mut self, title: &str, guests: &[Guest], cx: &mut App) {
        let title = title.to_string();
        self.title
            .update(cx, |field, cx| field.set(title, usize::MAX, cx));
        self.guests = guests.to_vec();
    }

    /// Moves the sample's event (`screens`).
    pub fn put_off(&mut self, minutes: i64) {
        self.start += chrono::Duration::minutes(minutes);
        self.end += chrono::Duration::minutes(minutes);
    }

    /// Makes the sample's event of that many whole days (`screens`).
    pub fn last_for(&mut self, days: i64) {
        (self.all_day, self.days) = (true, days);
    }

    #[cfg(test)]
    pub fn type_guest(&self, typed: &str, cx: &mut App) {
        let typed = typed.to_string();
        self.person
            .update(cx, |field, cx| field.set(typed, usize::MAX, cx));
    }

    #[cfg(test)]
    pub fn typed_guest(&self, cx: &App) -> String {
        self.person.read(cx).text()
    }

    #[cfg(test)]
    pub fn guests(&self) -> Vec<&str> {
        self.guests
            .iter()
            .map(|guest| guest.email.as_str())
            .collect()
    }

    pub fn has_guest(&self, email: &str) -> bool {
        let is_them = |guest: &Guest| guest.email.eq_ignore_ascii_case(email);
        self.guests.iter().any(is_them)
    }

    /// Adds someone, once: written again on the other line, they go there. Nothing is sent.
    pub fn invite(&mut self, guest: Guest) {
        let mut guests = self.guests.iter_mut();
        match guests.find(|g| g.email.eq_ignore_ascii_case(&guest.email)) {
            Some(known) => known.optional = guest.optional,
            None => self.guests.push(guest),
        }
    }

    pub fn is_on(&self, calendar: &Calendar) -> bool {
        self.calendar
            .as_ref()
            .is_some_and(|(account, id)| *account == calendar.account && *id == calendar.id)
    }

    /// The event being changed goes to another calendar.
    pub fn is_elsewhere(&self) -> bool {
        let own = self.event.as_ref();
        let own = own.map(|event| (event.account.clone(), event.calendar.clone()));
        own.is_some() && own != self.calendar
    }

    /// Back in the calendar the event is in, one of `calendars`.
    pub fn keep_calendar(&mut self, calendars: &[Calendar]) {
        if let Some(event) = &self.event {
            self.calendar = Some((event.account.clone(), event.calendar.clone()));
        }
        if let Some(calendar) = calendars.iter().find(|calendar| self.is_on(calendar)) {
            self.keeps_private = calendar.keeps_private;
            self.keeps_free = calendar.keeps_free;
            self.invites = calendar.invites;
        }
    }

    pub fn title_or_new(&self, cx: &App) -> SharedString {
        let title = self.title.read(cx).text();
        if title.trim().is_empty() {
            t!("calendar-new-event")
        } else {
            title.into()
        }
    }

    /// Something was written in it that a click elsewhere would lose.
    pub fn is_started(&self, cx: &App) -> bool {
        let written = |field: &Entity<TextInput>| !field.read(cx).text().trim().is_empty();
        match &self.event {
            Some(event) => {
                written(&self.person) || self.is_elsewhere() || self.draft(cx) != Draft::of(event)
            }
            None => {
                written(&self.title)
                    || written(&self.person)
                    || written(&self.room)
                    || written(&self.description.field)
                    || !self.guests.is_empty()
            }
        }
    }

    /// From when to when it is, as if it had hours.
    pub fn span(&self) -> Stretch {
        (self.start, self.end)
    }

    /// Puts what a sentence says in it.
    pub fn write(&mut self, said: &Understood, cx: &mut App) {
        let title = said.title.clone();
        self.title
            .update(cx, |field, cx| field.set(title, usize::MAX, cx));
        let (start, end) = said.times;
        self.move_to(start.date_naive());
        self.all_day = said.all_day;
        self.days = 1;
        if self.start.date_naive() == start.date_naive() {
            (self.start, self.end) = (start, end);
        }
    }

    pub(super) fn chooser_focus(&self, what: Choosing) -> &gpui::FocusHandle {
        &self.choosers[what as usize]
    }

    /// It has a guest nobody would write to: it is not saved as if they were invited.
    fn has_uninvited(&self, cx: &App) -> bool {
        let known = self.event.iter().flat_map(|event| &event.guests);
        let known: Vec<&Guest> = known.collect();
        let is_known = |guest: &Guest| known.iter().any(|known| known.email == guest.email);
        !self.invites && !self.invited(cx).iter().all(is_known)
    }

    /// Its calendar lets the user choose whether it leaves them available.
    fn offers_free(&self) -> bool {
        self.keeps_free && self.event.as_ref().is_none_or(|event| event.can_set_free)
    }

    /// The same of whether it is private. A repeating event that goes to another calendar has
    /// its other changes for one time of it, which can be no more private than the others.
    fn offers_private(&self) -> bool {
        let is_offered = |event: &Event| {
            event.can_set_private && !(self.is_elsewhere() && event.series.is_some())
        };
        self.keeps_private && self.event.as_ref().is_none_or(is_offered)
    }

    /// It leaves the user available. What is not offered is as the event has it.
    pub fn is_free(&self) -> bool {
        match self.offers_free() {
            true => self.free,
            false => self.event.as_ref().is_some_and(|event| event.free),
        }
    }

    fn is_marked_private(&self) -> bool {
        match self.offers_private() {
            true => self.marked_private,
            false => self
                .event
                .as_ref()
                .is_some_and(|event| event.marked_private),
        }
    }

    pub fn is_only_reminder(&self) -> bool {
        self.only_reminder
    }

    pub fn reminder(&self) -> Option<u32> {
        let event = self.event.as_ref();
        self.reminder.of(self.all_day, event, self.reminds)
    }

    pub fn draft(&self, cx: &App) -> Draft {
        if let Some(event) = self.event.as_ref().filter(|_| self.only_reminder) {
            return Draft {
                reminder: self.reminder(),
                ..Draft::of(event)
            };
        }
        let text = |field: &Entity<TextInput>| field.read(cx).text().trim().to_string();
        let (start, end) = if self.all_day {
            let first = self.start.date_naive();
            (When::Day(first), When::Day(days_away(self.last_day(), 1)))
        } else {
            (When::At(self.start.to_utc()), When::At(self.end.to_utc()))
        };
        let (repeat, was) = match self.event {
            Some(_) => self
                .other_repeat()
                .map_or((None, None), |(repeat, was)| (repeat, Some(was))),
            None => (self.repeat.repeat(), None),
        };
        Draft {
            key: self.key.clone(),
            title: text(&self.title),
            start,
            end,
            place: text(&self.room),
            notes: self.description.text(cx),
            guests: self.guests.clone(),
            repeat,
            was,
            reminder: self.reminder(),
            video: self.video,
            color: self.color,
            free: self.is_free(),
            marked_private: self.is_marked_private(),
            agreed: 0,
        }
    }

    /// Everyone it goes to: those there, and an address typed whole but not taken yet, which
    /// the button names too.
    fn invited(&self, cx: &App) -> Vec<Guest> {
        let mut guests = self.guests.clone();
        for optional in [false, true] {
            let typed = self.guest_input(optional).read(cx).text();
            let there = |guest: &Guest| guest.email.eq_ignore_ascii_case(typed.trim());
            if mail::is_address(typed.trim()) && !guests.iter().any(there) {
                guests.push(Guest {
                    optional,
                    ..invited(&typed, "")
                });
            }
        }
        guests
    }

    /// Something typed for a guest is no address: nobody knows who is meant until they are
    /// picked.
    fn has_half_a_guest(&self, cx: &App) -> bool {
        self.half_a_guest(cx).is_some()
    }

    fn half_a_guest(&self, cx: &App) -> Option<String> {
        let typed = [&self.person, &self.optional_person].map(|field| field.read(cx).text());
        typed
            .into_iter()
            .find(|typed| !typed.trim().is_empty() && !mail::is_address(typed.trim()))
    }

    /// Where a guest is typed: on the optional ones' line, or on the first.
    pub fn guest_input(&self, optional: bool) -> &Entity<TextInput> {
        match optional {
            true => &self.optional_person,
            false => &self.person,
        }
    }

    /// Whole days, or hours: each as it was before the other.
    pub(super) fn toggle_all_day(&mut self) {
        self.all_day = !self.all_day;
        if self.all_day && self.end > self.start {
            let last = (self.end - chrono::Duration::minutes(1)).date_naive();
            let days = (last - self.start.date_naive()).num_days() + 1;
            self.days = self.days.max(days);
        }
    }

    /// The last of its whole days: the first one, when it has only one.
    fn last_day(&self) -> NaiveDate {
        days_away(self.start.date_naive(), self.days - 1)
    }

    /// Makes `day` the last of its whole days, or the first one: it never ends before.
    fn end_on(&mut self, day: NaiveDate) {
        let days = (day - self.start.date_naive()).num_days() + 1;
        self.days = days.max(1);
    }

    /// Puts it on another day, at the same hours. What it repeats on follows.
    fn move_to(&mut self, day: NaiveDate) {
        if self.follows_repeat() {
            self.repeat
                .move_to(self.start.date_naive(), day, self.service);
        }
        self.put_on(day);
        self.put_on_first();
    }

    fn put_on(&mut self, day: NaiveDate) {
        let length = self.end - self.start;
        let minutes = {
            use chrono::Timelike as _;
            self.start.hour() * 60 + self.start.minute()
        };
        self.start = minute_of(day, minutes);
        self.end = self.start + length;
    }

    /// Puts it on the first day it repeats on. Whether that is another one.
    pub fn put_on_first(&mut self) -> bool {
        if !self.follows_repeat() {
            return false;
        }
        let first = self.repeat.first(self.service);
        let is_other = first != self.start.date_naive();
        if is_other {
            self.put_on(first);
        }
        is_other
    }

    pub fn number_field(&self, which: Number) -> &Entity<TextInput> {
        match which {
            Number::Every => &self.every,
            Number::Times => &self.times,
        }
    }

    /// Its calendar's provider can keep how it repeats.
    fn can_repeat(&self) -> bool {
        let is_kept = self.event.is_some() && self.other_repeat().is_none();
        is_kept || self.repeat.fits(self.service)
    }

    fn start_at(&mut self, minute: u32) {
        let length = self.end - self.start;
        self.start = minute_of(self.start.date_naive(), minute);
        self.end = self.start + length;
    }
}

/// The keys of the whole form, on it and on the times offered beside it.
pub(super) fn on_form_keys<E: InteractiveElement>(element: E, cx: &mut Context<Nimbra>) -> E {
    element
        .on_action(cx.listener(|this, _: &SaveEvent, _, cx| this.save_form(cx)))
        .on_action(cx.listener(|this, _: &CloseForm, _, cx| this.close_form(cx)))
        .on_action(cx.listener(|_, _: &FormNext, window, cx| {
            crate::ui::set_keyboard_focus(true);
            window.focus_next(cx)
        }))
        .on_action(cx.listener(|_, _: &FormPrev, window, cx| {
            crate::ui::set_keyboard_focus(true);
            window.focus_prev(cx)
        }))
}

/// How much of a list of `rows` shows at once: all the ways to repeat, to compare them.
fn list_height(what: Option<Choosing>, rows: usize) -> f32 {
    match what {
        Some(Choosing::Repeat) => rows as f32 * ROW,
        _ => LIST,
    }
}

/// The quarters of the day a list offers.
fn quarters() -> impl Iterator<Item = u32> {
    (0..layout::DAY).step_by(15)
}

/// The ends on offer for an event from `start`: up to a day later.
fn ends(start: DateTime<Local>) -> Vec<DateTime<Local>> {
    (1..=96)
        .map(|n| start + chrono::Duration::minutes(n * 15))
        .collect()
}

/// "1 h", "1 h 30": how long an end makes the event.
pub fn length_said(minutes: i64) -> String {
    match (minutes / 60, minutes % 60) {
        (0, m) => t!("calendar-minutes", n = m),
        (h, 0) => t!("calendar-hours", n = h),
        (h, m) => t!("calendar-hours-minutes", hours = h, minutes = m),
    }
    .to_string()
}

impl Nimbra {
    /// The calendars events can be put in, of those this view is about: its own first.
    pub(super) fn writable_calendars(&self) -> Vec<Calendar> {
        self.in_calendar_view(|book, view| {
            book.calendars
                .iter()
                .filter(|calendar| calendar.writable && view.lists(calendar))
                .cloned()
                .collect()
        })
    }

    /// Where a new event goes: the calendar of the account whose address this is, else the
    /// first account's own that shows.
    pub(super) fn usual_calendar(&self, email: Option<&str>) -> Option<Calendar> {
        let calendars = self.writable_calendars();
        let of_email = email.and_then(|email| {
            let accounts = &self.calendar.prefs.accounts;
            let account = accounts
                .iter()
                .find(|account| account.email.eq_ignore_ascii_case(email))?;
            calendars
                .iter()
                .filter(|calendar| calendar.account == account.id)
                .max_by_key(|calendar| calendar.primary)
        });
        let first = |primary: bool| {
            calendars
                .iter()
                .find(|calendar| calendar.primary >= primary && self.is_calendar_on(calendar))
        };
        of_email
            .or_else(|| first(true))
            .or_else(|| first(false))
            .or(calendars.first())
            .cloned()
    }

    /// Why no calendar takes a new event: just after launch, it is not known yet.
    pub(super) fn no_calendar_words(&self) -> SharedString {
        let mut accounts = self.calendar.prefs.accounts.iter();
        let is_unknown = |account: &Account| {
            let agenda = self.calendar.agendas.get(&account.id);
            agenda.is_none_or(|agenda| agenda.calendars.is_empty())
                && !self.calendar.sync.has_heard(&account.id)
        };
        match accounts.any(is_unknown) {
            true => t!("calendar-guests-reading"),
            false => t!("calendar-none-writable"),
        }
    }

    fn service_at(&self, account: &str) -> Service {
        let mut accounts = self.calendar.prefs.accounts.iter();
        accounts
            .find(|a| a.id == account)
            .map_or(Service::Google, |account| account.service)
    }

    fn is_calendar_on(&self, calendar: &Calendar) -> bool {
        self.calendar.prefs.shows(self.calendar_view_id(), calendar)
    }

    /// B and the New event buttons: an hour from the next half hour, or the morning of the
    /// day looked at.
    pub(super) fn new_event(&mut self, cx: &mut Context<Self>) {
        if self.calendar.form.is_some() {
            return;
        }
        if !self.calendar.is_connected() {
            return self.open_calendar(cx);
        }
        let now = self.calendar.now();
        let day = if self.calendar.open {
            self.calendar.day
        } else {
            self.calendar.panel.day()
        };
        let start = if day == now.date_naive() {
            use chrono::Timelike as _;
            let minute = now.hour() * 60 + now.minute();
            minute_of(day, (minute / 30 + 1) * 30)
        } else {
            minute_of(day, 9 * 60)
        };
        // The next hour free that day, on every calendar, when there is one.
        let hour = chrono::Duration::minutes(HOUR);
        let taken: Vec<Event> = self.calendar.book.taken().cloned().collect();
        let (start, end) = planning::free_times(&taken, start, hour, start, |d| d != day, 1)
            .into_iter()
            .next()
            .unwrap_or((start, start + hour));
        // Written in the mail: about the email being read, with whoever wrote it.
        let about = self.mail_beside();
        if !self.calendar.open {
            self.look_at_day(start.date_naive(), cx);
        }
        if self.calendar.open {
            if self.calendar.prefs.span == Span::Month {
                self.set_calendar_span(Span::Week, cx);
            }
            self.reveal_on_page(start, end);
        }
        self.start_form(about, (start, end), cx);
    }

    /// A time drawn on the calendar.
    pub(super) fn new_event_at(&mut self, times: Stretch, cx: &mut Context<Self>) {
        let about = self.mail_beside();
        self.start_form(about, times, cx);
    }

    /// The email an event is about: the one being read, not one that only waits in the list.
    fn mail_beside(&self) -> Option<Mail> {
        let mail = self.reads_mail().then(|| self.open_mail()).flatten()?;
        Some(mail.into_owned())
    }

    /// The form where the calendar shows, about `mail` when there is one: its subject, and
    /// whoever wrote it as the first guest.
    fn start_form(&mut self, mail: Option<Mail>, times: Stretch, cx: &mut Context<Self>) {
        let place = self.shown_place();
        let account = mail
            .as_ref()
            .map(|mail| self.account_of(mail).to_string())
            .and_then(|id| self.account_ref(&id).map(|account| account.email.clone()));
        let Some(calendar) = self.usual_calendar(account.as_deref()) else {
            self.notice = Some(self.no_calendar_words());
            cx.notify();
            return;
        };
        let title = mail
            .as_ref()
            .map(|mail| super::super::finder::topic(&mail.subject).to_string())
            .unwrap_or_default();
        let own: Vec<String> = self.my_addresses();
        let guests = mail
            .iter()
            .map(|mail| &mail.header.from)
            .filter(|from| mail::is_address(&from.address) && !is_automatic(&from.address))
            .filter(|from| !own.contains(&from.address.to_lowercase()))
            .map(|from| invited(&from.address, &from.name))
            .collect();
        let form = self.form_with(place, times, &title, cx);
        self.calendar.close_over();
        self.calendar.form = Some(Form {
            guests,
            service: self.service_at(&calendar.account),
            calendar: Some((calendar.account, calendar.id)),
            reminds: calendar.reminds,
            keeps_private: calendar.keeps_private,
            keeps_free: calendar.keeps_free,
            invites: calendar.invites,
            ..form
        });
        self.focus_form_title(cx);
        cx.notify();
    }

    fn form_with(
        &mut self,
        place: Where,
        (start, end): Stretch,
        title: &str,
        cx: &mut Context<Self>,
    ) -> Form {
        let t = self.theme();
        let field = |hint: fn() -> SharedString, cx: &mut Context<Self>| {
            cx.new(|cx| {
                let mut input = TextInput::translated(cx, hint, t.text3, t.violet);
                input.tab_moves_focus();
                input
            })
        };
        let title_field = field(|| t!("calendar-title"), cx);
        let person = field(|| t!("calendar-invite-people"), cx);
        // Its line has its name in front of it.
        let optional_person = field(SharedString::default, cx);
        optional_person.update(cx, |input, _| input.set_label(t!("calendar-optional")));
        let room = field(|| t!("calendar-place"), cx);
        let description = Description::new(cx, &t, place);
        title_field.update(cx, |input, cx| {
            input.set(title.to_string(), title.len(), cx)
        });
        let every = repeat::number_field(&t, Number::Every, cx);
        let times = repeat::number_field(&t, Number::Times, cx);
        let events = vec![
            cx.subscribe(&every, |this, _, event, cx| {
                this.repeat_number(Number::Every, event, cx)
            }),
            cx.subscribe(&times, |this, _, event, cx| {
                this.repeat_number(Number::Times, event, cx)
            }),
            cx.subscribe(&title_field, |this, _, event, cx| match event {
                InputEvent::Enter => this.title_entered(cx),
                InputEvent::Changed => this.title_typed(cx),
                _ => {}
            }),
            cx.subscribe(&person, |this, _, event, cx| {
                this.guest_typed(false, event, cx)
            }),
            cx.subscribe(&optional_person, |this, _, event, cx| {
                this.guest_typed(true, event, cx)
            }),
            cx.subscribe(&room, |this, _, event, cx| {
                if matches!(event, InputEvent::Enter) {
                    this.save_form_without_guests(cx)
                }
            }),
            cx.subscribe(&description.field, |this, _, event, cx| match event {
                // ⌘↩: Return is a new line there.
                InputEvent::Enter => this.save_form(cx),
                // The last of the fields, it grows out of sight in a low window.
                InputEvent::Changed => {
                    if let Some(form) = &this.calendar.form {
                        form.fields.scroll_to_bottom();
                    }
                    cx.notify();
                }
                _ => {}
            }),
        ];
        Form {
            event: None,
            key: Draft::new_key(),
            place,
            title: title_field,
            person,
            optional_person,
            optional_line: false,
            quick: Default::default(),
            types_optional: false,
            room,
            description,
            guests: Vec::new(),
            suggested: Vec::new(),
            suggestion: 0,
            calendar: None,
            service: Service::Google,
            start,
            end,
            all_day: false,
            days: 1,
            repeat: Rule::once(start.date_naive()),
            present: Present::Unsaid,
            anew: false,
            every,
            times,
            date_focus: repeat::date_focus(cx),
            date_at: None,
            reminder: Default::default(),
            reminds: Reminds::Unsaid,
            only_reminder: false,
            choosers: std::array::from_fn(|_| cx.focus_handle().tab_stop(true)),
            video: false,
            color: None,
            free: false,
            marked_private: false,
            keeps_private: false,
            keeps_free: true,
            invites: true,
            copied: None,
            from_file: None,
            elsewhere: Elsewhere::Any,
            choosing: None,
            at: 0,
            month: layout::first_of_month(start.date_naive()),
            scroll: ScrollHandle::new(),
            fields: ScrollHandle::new(),
            unknown: false,
            which: None,
            together: Default::default(),
            _events: events,
        }
    }

    pub(super) fn focus_form_title(&mut self, cx: &mut Context<Self>) {
        use gpui::Focusable as _;
        if let Some(form) = &self.calendar.form {
            self.pending_focus = Some(match form.only_reminder {
                true => form.chooser_focus(Choosing::Reminder).clone(),
                false => form.title.read(cx).focus_handle(cx),
            });
        }
    }

    pub(super) fn focus_form_guests(&mut self, cx: &mut Context<Self>) {
        use gpui::Focusable as _;
        if let Some(form) = &self.calendar.form {
            self.pending_focus = Some(form.person.read(cx).focus_handle(cx));
        }
        cx.notify();
    }

    /// E, or the pencil on the card.
    pub(super) fn edit_open_event(&mut self, cx: &mut Context<Self>) {
        let Some(event) = self.open_event().cloned() else {
            return;
        };
        if !self.is_editable(&event) && !self.is_only_remindable(&event) {
            return;
        }
        let place = self.shown_place();
        let draft = Draft::of(&event);
        let calendar = (event.account.clone(), event.calendar.clone());
        self.write_event(place, Some(event), &draft, calendar, cx);
    }

    /// An event let go on other days, in its form: Save tells its guests.
    pub(super) fn edit_event_at(&mut self, event: Event, to: Stretch, cx: &mut Context<Self>) {
        let (start, end) = whens(&event, to);
        let draft = Draft {
            start,
            end,
            ..Draft::of(&event)
        };
        let calendar = (event.account.clone(), event.calendar.clone());
        self.write_event(self.shown_place(), Some(event), &draft, calendar, cx);
    }

    /// The form, with `draft` in it: `event` as it was changed so far, or a new one.
    pub(super) fn write_event(
        &mut self,
        place: Where,
        event: Option<Event>,
        draft: &Draft,
        calendar: (String, String),
        cx: &mut Context<Self>,
    ) {
        let times = (draft.start.moment(), draft.end.moment());
        let mut form = self.form_with(place, times, &draft.title, cx);
        let fill = |field: &Entity<TextInput>, text: &str, cx: &mut Context<Self>| {
            field.update(cx, |input, cx| input.set(text.to_string(), text.len(), cx))
        };
        fill(&form.room, &draft.place, cx);
        form.description.fill(&draft.notes, cx);
        form.guests = draft.guests.clone();
        form.repeat = Rule::of(draft.repeat.as_ref(), times.0.date_naive());
        form.show_numbers(cx);
        // Written before, and opened again.
        if let Some(was) = draft.was.clone().filter(|_| event.is_some()) {
            form.present = Present::Known(was);
            form.anew = true;
        }
        form.video = draft.video;
        form.color = draft.color;
        (form.free, form.marked_private) = (draft.free, draft.marked_private);
        form.key = draft.key.clone();
        form.all_day = draft.start.is_day();
        if form.all_day {
            let days = times.1.date_naive() - times.0.date_naive();
            form.days = days.num_days().max(1);
            // Its hours, should it get some.
            form.start = minute_of(times.0.date_naive(), 9 * 60);
            form.end = form.start + chrono::Duration::minutes(HOUR);
        }
        form.reminder.set(form.all_day, draft.reminder);
        form.only_reminder = event.as_ref().is_some_and(|e| self.is_only_remindable(e));
        form.service = self.service_at(&calendar.0);
        form.calendar = Some(calendar);
        let mut calendars = self.calendar.book.calendars.iter();
        if let Some(calendar) = calendars.find(|calendar| form.is_on(calendar)) {
            form.reminds = calendar.reminds;
            form.keeps_private = calendar.keeps_private;
            form.keeps_free = calendar.keeps_free;
            form.invites = calendar.invites;
        }
        form.event = event;
        if form.event.is_none() {
            form.put_on_first();
        }
        self.calendar.close_over();
        self.calendar.form = Some(form);
        self.look_elsewhere(cx);
        self.look_repeat(cx);
        self.look_at_description(cx);
        self.focus_form_title(cx);
        cx.notify();
    }

    /// Puts away an event being written whose calendar is not in the view anymore. It is not
    /// lost: the notice opens it again.
    pub(super) fn put_away_form_out_of_view(&mut self, cx: &mut Context<Self>) {
        let is_in_view = |form: &Form| {
            self.in_calendar_view(|book, view| {
                let mut calendars = book.calendars.iter();
                let calendar = calendars.find(|calendar| form.is_on(calendar));
                calendar.is_some_and(|calendar| {
                    view.shows(calendar)
                        || ((form.event.is_none() || form.is_elsewhere()) && view.lists(calendar))
                })
            })
        };
        if self
            .calendar
            .form
            .as_ref()
            .is_some_and(|form| !is_in_view(form))
        {
            self.put_away_form(cx);
        }
    }

    pub(super) fn put_away_form(&mut self, cx: &mut Context<Self>) {
        let Some(form) = self.calendar.form.take() else {
            return;
        };
        cx.notify();
        if !form.is_started(cx) {
            return;
        }
        let title = form.title_or_new(cx);
        let words = t!("calendar-put-away", title = title.as_ref());
        let typed = form.half_a_guest(cx).unwrap_or_default();
        self.calendar.unsaved = Some(Unsaved {
            draft: Draft {
                guests: form.invited(cx),
                ..form.draft(cx)
            },
            typed,
            event: form.event,
            calendar: form.calendar.unwrap_or_default(),
        });
        self.notice_action = Some((words.clone(), NoticeAction::WriteEvent));
        self.notice = Some(words);
    }

    /// The button of the notice about an event that could not be saved, or was put away: it
    /// opens again as it was written, over what its calendar has now. One that is not there
    /// anymore is a new one.
    pub(in crate::app) fn write_unsaved_event(&mut self, cx: &mut Context<Self>) {
        let Some(unsaved) = &self.calendar.unsaved else {
            return;
        };
        // Its calendar went meanwhile: another takes it, which the form says. With none left
        // it waits for one.
        let there =
            |c: &Calendar| (&c.account, &c.id) == (&unsaved.calendar.0, &unsaved.calendar.1);
        let is_there = self.calendar.book.calendars.iter().any(there);
        let usual = (!is_there).then(|| self.usual_calendar(None));
        if let Some(None) = usual {
            let words = self.no_calendar_words();
            self.notice_action = Some((words.clone(), NoticeAction::WriteEvent));
            self.notice = Some(words);
            cx.notify();
            return;
        }
        let Some(unsaved) = self.calendar.unsaved.take() else {
            return;
        };
        self.open_calendar(cx);
        self.put_away_form(cx);
        let Unsaved {
            event: before,
            mut calendar,
            mut draft,
            typed,
        } = unsaved;
        let now = before
            .as_ref()
            .and_then(|before| self.calendar.book.find(&EventKey::of(before)))
            .cloned();
        match (&before, &now) {
            (Some(before), Some(now)) => draft = changes::written_over(&draft, before, now),
            (Some(_), None) => draft.key = Draft::new_key(),
            (None, _) => {}
        }
        if let Some(usual) = usual.flatten() {
            draft.video &= usual.video;
            calendar = (usual.account, usual.id);
        }
        let is_shown = self.in_calendar_view(|book, view| {
            let mut calendars = book.calendars.iter();
            calendars.any(|c| (&c.account, &c.id) == (&calendar.0, &calendar.1) && view.shows(c))
        });
        if !is_shown {
            self.calendar.together = true;
        }
        if self.calendar.prefs.span == Span::Month {
            self.set_calendar_span(Span::Week, cx);
        }
        self.show_day(draft.start.moment().date_naive(), cx);
        self.write_event(Where::Page, now, &draft, calendar, cx);
        if let Some(form) = &self.calendar.form {
            form.person
                .update(cx, |field, cx| field.set(typed, usize::MAX, cx));
        }
        self.follow_form(cx);
    }

    pub(super) fn my_addresses(&self) -> Vec<String> {
        self.settings
            .accounts
            .iter()
            .flat_map(|account| account.addresses())
            .chain(
                self.calendar
                    .prefs
                    .accounts
                    .iter()
                    .map(|a| a.email.as_str()),
            )
            .map(str::to_lowercase)
            .collect()
    }

    pub(super) fn guest_typed(
        &mut self,
        optional: bool,
        event: &InputEvent,
        cx: &mut Context<Self>,
    ) {
        let Some(form) = &mut self.calendar.form else {
            return;
        };
        match event {
            InputEvent::Changed => {
                form.unknown = false;
                form.suggestion = 0;
                form.types_optional = optional;
                let typed = form.guest_input(optional).read(cx).text();
                // A comma ends an address, as it does in the composer.
                let address = typed.trim_end_matches([',', ';']).trim();
                if typed.ends_with([',', ';']) && mail::is_address(address) {
                    return self.add_guest(invited(address, ""), cx);
                }
                let suggested = self.people_like(&typed);
                if let Some(form) = &mut self.calendar.form {
                    form.suggested = suggested;
                }
            }
            InputEvent::Down if !form.suggested.is_empty() => {
                form.suggestion = (form.suggestion + 1).min(form.suggested.len() - 1);
            }
            InputEvent::Up => form.suggestion = form.suggestion.saturating_sub(1),
            InputEvent::Enter => {
                form.types_optional = optional;
                return self.take_typed_guest(cx);
            }
            InputEvent::BackspaceAtStart => {
                if let Some(last) = form.guests.iter().rposition(|g| g.optional == optional) {
                    form.guests.remove(last);
                }
            }
            _ => {}
        }
        cx.notify();
    }

    /// Return in the guests' field: the address typed, or the suggestion marked, joins the
    /// guests. Nothing is sent for it.
    fn take_typed_guest(&mut self, cx: &mut Context<Self>) {
        let Some(form) = &mut self.calendar.form else {
            return;
        };
        let typed = form.guest_input(form.types_optional).read(cx).text();
        let guest = if mail::is_address(typed.trim()) {
            Some(invited(&typed, ""))
        } else {
            form.suggested.get(form.suggestion).cloned()
        };
        match guest {
            Some(guest) => self.add_guest(guest, cx),
            None => {
                form.unknown = !typed.trim().is_empty();
                cx.notify();
            }
        }
    }

    fn add_guest(&mut self, guest: Guest, cx: &mut Context<Self>) {
        let Some(form) = &mut self.calendar.form else {
            return;
        };
        form.suggested.clear();
        form.suggestion = 0;
        form.unknown = false;
        let optional = form.types_optional;
        form.invite(Guest { optional, ..guest });
        form.guest_input(optional)
            .update(cx, |input, cx| input.set(String::new(), 0, cx));
        cx.notify();
    }

    /// People the user writes to whose name or address has what was typed.
    pub(super) fn people_like(&self, typed: &str) -> Vec<Guest> {
        let typed = typed.trim();
        let Some(form) = &self.calendar.form else {
            return Vec::new();
        };
        if typed.is_empty() {
            return Vec::new();
        }
        let own = self.my_addresses();
        let present: Vec<String> = form.guests.iter().map(|g| g.email.clone()).collect();
        let sampled = self.is_demo().then(sample::people).unwrap_or_default();
        let lower = typed.to_lowercase();
        let known = sampled.into_iter().filter(|g| {
            format!("{} {}", g.name, g.email)
                .to_lowercase()
                .contains(&lower)
        });
        let written_to = self
            .match_contacts(typed, &present)
            .into_iter()
            .map(|person| invited(&person.address, &person.name));
        let mut people: Vec<Guest> = Vec::new();
        for guest in known.chain(written_to) {
            let email = guest.email.to_lowercase();
            let seen = people.iter().any(|g| g.email.eq_ignore_ascii_case(&email));
            let there = present.iter().any(|p| p.eq_ignore_ascii_case(&email));
            if !seen && !there && !own.contains(&email) {
                people.push(guest);
            }
        }
        people.truncate(SUGGESTED);
        people
    }

    /// Return in a field: enough for an event of one's own. Guests take the button, or ⌘↩.
    pub(super) fn save_form_without_guests(&mut self, cx: &mut Context<Self>) {
        let alone = self.calendar.form.as_ref().is_some_and(|form| {
            form.invited(cx).is_empty() && form.event.as_ref().is_none_or(|e| e.guests.is_empty())
        });
        if alone {
            self.save_form(cx);
        }
    }

    /// ⌘↩ and the button. Of an event that repeats, which of its times is asked first.
    pub(super) fn save_form(&mut self, cx: &mut Context<Self>) {
        if let Some(form) = &mut self.calendar.form {
            form.unknown = form.has_half_a_guest(cx);
            form.guests = form.invited(cx);
            // The settings say why, and what to do.
            if form.unknown || !form.can_repeat() || form.has_uninvited(cx) {
                cx.notify();
                return;
            }
        }
        let calendar = self.calendar.form.as_ref().and_then(|form| {
            let mut calendars = self.calendar.book.calendars.iter();
            calendars.find(|calendar| form.is_on(calendar)).cloned()
        });
        // Its calendar is not there anymore: nothing written is lost.
        let Some(calendar) = calendar else {
            return self.put_away_form(cx);
        };
        if !self.ask_times(cx) {
            self.save_form_in(calendar, Times::This, 0, cx);
        }
    }

    /// The answer to which times it is for: those, whatever of the series' own `agreed`
    /// times that loses.
    pub(super) fn save_form_for(&mut self, times: Times, agreed: usize, cx: &mut Context<Self>) {
        let calendar = self.calendar.form.as_ref().and_then(|form| {
            let mut calendars = self.calendar.book.calendars.iter();
            calendars.find(|calendar| form.is_on(calendar)).cloned()
        });
        match calendar {
            Some(calendar) => self.save_form_in(calendar, times, agreed, cx),
            None => self.put_away_form(cx),
        }
    }

    fn save_form_in(
        &mut self,
        calendar: Calendar,
        times: Times,
        agreed: usize,
        cx: &mut Context<Self>,
    ) {
        let Some(form) = self.calendar.form.take() else {
            return;
        };
        let draft = form.draft(cx);
        let is_elsewhere = form.is_elsewhere();
        self.calendar.close_over();
        self.pending_focus = Some(self.focus.clone());
        if let Some(event) = form.event.clone().filter(|_| is_elsewhere) {
            return self.save_elsewhere(event, &calendar, draft, cx);
        }
        let draft = Draft { agreed, ..draft };
        self.save_written(form.event, &calendar, draft, times, cx);
    }

    /// Puts `event` on another `calendar`, as written.
    pub(super) fn save_elsewhere(
        &mut self,
        event: Event,
        calendar: &Calendar,
        draft: Draft,
        cx: &mut Context<Self>,
    ) {
        let title = title_or_none(&draft);
        let label = t!("calendar-moved", title = title.as_ref());
        let change = self.save_event(event, calendar, draft);
        self.save_change(label, change, calendar, cx);
    }

    /// Saves what was written: a new event in `calendar`, or these `times` of `event`, which
    /// is there. With `draft.agreed` as many of the series' own times as that loses.
    pub(super) fn save_written(
        &mut self,
        event: Option<Event>,
        calendar: &Calendar,
        draft: Draft,
        times: Times,
        cx: &mut Context<Self>,
    ) {
        let agreed = draft.agreed;
        let draft = Draft { agreed: 0, ..draft };
        let draft = match &event {
            Some(event) => self.draft_without_kept_color(event, draft, times),
            None => draft,
        };
        let title = title_or_none(&draft);
        let (label, change) = match event {
            Some(event) if draft == Draft::of(&event) => {
                cx.notify();
                return;
            }
            Some(event) => (
                t!("calendar-saved", title = title.as_ref()),
                Change::Update {
                    event: Box::new(event),
                    draft: Draft { agreed, ..draft },
                    times,
                },
            ),
            None => {
                let label = match draft.guests.as_slice() {
                    [] => t!("calendar-added", title = title.as_ref()),
                    [one] => t!("calendar-invited-one", name = solve::first_name(one)),
                    many => t!("calendar-invited-many", n = many.len()),
                };
                let change = Change::Create {
                    account: calendar.account.clone(),
                    calendar: calendar.id.clone(),
                    draft,
                };
                self.keep_added(&change);
                (label, change)
            }
        };
        self.save_change(label, change, calendar, cx);
    }

    fn save_change(
        &mut self,
        label: SharedString,
        change: Change,
        calendar: &Calendar,
        cx: &mut Context<Self>,
    ) {
        // Put in a calendar that is off, it would be nowhere to be seen.
        if !self.is_calendar_on(calendar) {
            let view = self.calendar_view_id().to_string();
            self.calendar.prefs.show(&view, calendar, true);
            self.save_calendar_prefs();
        }
        let done = Done {
            label,
            changes: vec![change],
            ..Done::default()
        };
        self.change_calendar(done, cx);
    }

    /// Esc: which times it is for is no longer asked, the open list closes, then the form.
    pub(super) fn close_form(&mut self, cx: &mut Context<Self>) {
        if self.take_back_times(cx) {
            return;
        }
        let is_choosing = |form: &Form| form.choosing.is_some();
        if !self.calendar.form.as_ref().is_some_and(is_choosing) && self.leave_sentence(cx) {
            return;
        }
        let Some(form) = &mut self.calendar.form else {
            return;
        };
        if form.choosing.take().is_none() {
            self.calendar.form = None;
            self.pending_focus = Some(self.focus.clone());
        }
        cx.notify();
    }

    /// Cancel, and the cross of its pane: an open list is no step on the way.
    pub(super) fn cancel_form(&mut self, cx: &mut Context<Self>) {
        if let Some(form) = &mut self.calendar.form {
            form.choosing = None;
        }
        self.close_form(cx)
    }

    /// Opens the list of calendars.
    pub(super) fn choose_calendar(&mut self, cx: &mut Context<Self>) {
        self.choose(Choosing::Calendar, cx);
    }

    /// Opens a list, or closes it. The keys go to its chooser: a click leaves them in the field
    /// being typed in, which has its own use for the arrows and Return.
    pub(super) fn choose(&mut self, what: Choosing, cx: &mut Context<Self>) {
        let calendars = self.form_calendars();
        let Some(form) = &mut self.calendar.form else {
            return;
        };
        self.pending_focus = Some(form.chooser_focus(what).clone());
        if form.choosing == Some(what) {
            form.choosing = None;
            cx.notify();
            return;
        }
        form.choosing = Some(what);
        form.at = match what {
            Choosing::Day | Choosing::LastDay | Choosing::Until => 0,
            Choosing::Start => {
                use chrono::Timelike as _;
                ((form.start.hour() * 60 + form.start.minute()) / 15) as usize
            }
            Choosing::End => {
                (((form.end - form.start).num_minutes() / 15) as usize).saturating_sub(1)
            }
            Choosing::Calendar => calendars.iter().position(|c| form.is_on(c)).unwrap_or(0),
            Choosing::Repeat => form.repeat.row,
            Choosing::Unit => {
                let mut units = Unit::ALL.iter();
                units.position(|u| *u == form.repeat.unit).unwrap_or(0)
            }
            Choosing::Ending => {
                let mut endings = Ending::ALL.iter();
                endings.position(|e| *e == form.repeat.ending).unwrap_or(0)
            }
            Choosing::Color => colors::choice_of(form.color),
            Choosing::Reminder => {
                let now = form.reminder();
                let rows = remind::choices(form.all_day, now);
                rows.iter().position(|row| *row == now).unwrap_or(0)
            }
        };
        form.month = layout::first_of_month(match what {
            Choosing::Until => form.repeat.until,
            Choosing::LastDay => form.last_day(),
            _ => form.start.date_naive(),
        });
        let mut above = (form.at as f32 - 2.).max(0.) * ROW;
        if what == Choosing::Calendar {
            let top = tops(&starts_account(&calendars)).get(form.at).copied();
            above = (top.unwrap_or(0.) - 2. * ROW).max(0.);
        }
        form.scroll
            .set_offset(gpui::point(px(0.), -crate::ui::to_screen(above)));
        cx.notify();
    }

    /// The rows of the open list.
    fn choices(&self, form: &Form) -> Vec<(SharedString, Option<String>)> {
        match form.choosing {
            None | Some(Choosing::Day | Choosing::LastDay | Choosing::Until | Choosing::Color) => {
                Vec::new()
            }
            Some(Choosing::Start) => quarters()
                .map(|minute| {
                    let at = minute_of(form.start.date_naive(), minute);
                    (when::local(at, when::TIME).into(), None)
                })
                .collect(),
            Some(Choosing::End) => ends(form.start)
                .into_iter()
                .map(|at| {
                    let length = length_said((at - form.start).num_minutes());
                    (when::local(at, when::TIME).into(), Some(length))
                })
                .collect(),
            Some(Choosing::Calendar) => self
                .form_calendars()
                .into_iter()
                .map(|calendar| {
                    let name = self.calendar.prefs.calendar_name(&calendar).to_string();
                    (name.into(), None)
                })
                .collect(),
            Some(Choosing::Repeat) => {
                let day = form.start.date_naive();
                let rows = repeat::rows(day, form.present.is_kept()).into_iter();
                rows.map(|row| (row, None)).collect()
            }
            Some(Choosing::Unit) => Unit::ALL
                .into_iter()
                .map(|unit| (unit.said(form.repeat.every), None))
                .collect(),
            Some(Choosing::Ending) => Ending::ALL
                .into_iter()
                .map(|ending| (ending.said(), None))
                .collect(),
            Some(Choosing::Reminder) => remind::choices(form.all_day, form.reminder())
                .into_iter()
                .map(|reminder| (remind::said(reminder, form.all_day), None))
                .collect(),
        }
    }

    /// Takes row `at` of the open list.
    pub(super) fn take_choice(&mut self, at: usize, cx: &mut Context<Self>) {
        let calendars = self.form_calendars();
        let service = calendars.get(at).map(|c| self.service_at(&c.account));
        let Some(form) = &mut self.calendar.form else {
            return;
        };
        match form.choosing.take() {
            Some(Choosing::Start) => form.start_at(at as u32 * 15),
            Some(Choosing::End) => {
                form.end = form.start + chrono::Duration::minutes((at as i64 + 1) * 15)
            }
            Some(Choosing::Calendar) => {
                if let Some(calendar) = calendars.get(at) {
                    form.video &= calendar.video;
                    form.reminds = calendar.reminds;
                    form.keeps_private = calendar.keeps_private;
                    form.keeps_free = calendar.keeps_free;
                    form.invites = calendar.invites;
                    form.calendar = Some((calendar.account.clone(), calendar.id.clone()));
                    if let Some(service) = service {
                        form.service = service;
                    }
                    // There it goes as it repeats: another way is not kept in silence.
                    if form.is_elsewhere() {
                        form.show_present(cx);
                    }
                    form.put_on_first();
                }
            }
            Some(Choosing::Repeat) => {
                form.repeat_anew();
                form.repeat.choose(at);
                form.show_numbers(cx);
                form.put_on_first();
            }
            Some(Choosing::Unit) => {
                form.repeat.unit = Unit::ALL[at.min(Unit::ALL.len() - 1)];
                form.put_on_first();
            }
            Some(Choosing::Ending) => form.repeat.ending = Ending::ALL[at.min(2)],
            Some(Choosing::Reminder) => {
                let rows = remind::choices(form.all_day, form.reminder());
                form.reminder
                    .set(form.all_day, rows.get(at).copied().flatten());
            }
            Some(Choosing::Color) => form.color = colors::choice(at),
            Some(Choosing::Day | Choosing::LastDay | Choosing::Until) | None => {}
        }
        self.follow_form(cx);
    }

    /// Keeps the event being written on screen when its time changes.
    pub(super) fn follow_form(&mut self, cx: &mut Context<Self>) {
        let Some(form) = &self.calendar.form else {
            return;
        };
        let (place, start, end) = (form.place, form.start, form.end);
        let day = start.date_naive();
        match place {
            Where::Page => {
                if !self.calendar.days().contains(&day) {
                    self.show_day(day, cx);
                }
                self.reveal_on_page(start, end);
            }
            Where::Panel => {
                self.show_panel_day(day, cx);
                self.reveal_in_panel(start, end);
            }
        }
        cx.notify();
    }

    /// ↑ and ↓ in an open list. Whether there was one.
    pub(super) fn step_choice(&mut self, by: isize, cx: &mut Context<Self>) -> bool {
        let Some(form) = &self.calendar.form else {
            return false;
        };
        if matches!(form.choosing, Some(Choosing::LastDay | Choosing::Until)) {
            return self.step_day(by as i64 * 7, cx);
        }
        if form.choosing == Some(Choosing::Color) {
            return self.step_form_color(0, by, cx);
        }
        let count = self.choices(form).len();
        let list = list_height(form.choosing, count);
        let heads = (form.choosing == Some(Choosing::Calendar))
            .then(|| starts_account(&self.form_calendars()));
        let Some(form) = self.calendar.form.as_mut().filter(|_| count > 0) else {
            return false;
        };
        form.at = form.at.saturating_add_signed(by).min(count - 1);
        let top = -from_screen(form.scroll.offset().y);
        let mut row = form.at as f32 * ROW;
        // The account's name comes with its first calendar.
        let mut over = 0.;
        if let Some(heads) = heads {
            row = tops(&heads)[form.at];
            over = if heads[form.at] { HEAD } else { 0. };
        }
        let to = if row - over < top {
            Some(row - over)
        } else if row + ROW > top + list {
            Some(row + ROW - list)
        } else {
            None
        };
        if let Some(to) = to {
            form.scroll
                .set_offset(gpui::point(px(0.), -crate::ui::to_screen(to)));
        }
        cx.notify();
        true
    }

    /// The arrows on the days its last one is chosen from, or the last one it repeats on.
    /// Whether they were open.
    pub(super) fn step_day(&mut self, by: i64, cx: &mut Context<Self>) -> bool {
        let Some(form) = &mut self.calendar.form else {
            return false;
        };
        let day = match form.choosing {
            Some(Choosing::LastDay) => {
                form.end_on(days_away(form.last_day(), by));
                form.last_day()
            }
            Some(Choosing::Until) => {
                form.repeat.until = days_away(form.repeat.until, by);
                form.put_on_first();
                form.repeat.until
            }
            _ => return false,
        };
        form.month = layout::first_of_month(day);
        cx.notify();
        true
    }

    /// Return in an open list. Whether there was one.
    pub(super) fn take_choice_at_cursor(&mut self, cx: &mut Context<Self>) -> bool {
        let at = self
            .calendar
            .form
            .as_ref()
            .filter(|form| form.choosing.is_some_and(|what| what != Choosing::Day))
            .map(|form| form.at);
        if let Some(at) = at {
            self.take_choice(at, cx);
        }
        at.is_some()
    }

    /// The form, for its place on the page or in the day panel.
    /// What the form is for.
    pub(super) fn form_named(&self) -> SharedString {
        match &self.calendar.form {
            Some(form) if form.only_reminder => t!("calendar-edit-reminder"),
            Some(form) if form.event.is_some() => t!("calendar-edit-event"),
            _ => t!("calendar-new-event"),
        }
    }

    pub(super) fn event_form(&self, t: &Theme, cx: &mut Context<Self>) -> Stateful<Div> {
        let blank = div().id("calendar-form");
        let Some(form) = &self.calendar.form else {
            return blank;
        };
        let calendar = self
            .calendar
            .book
            .calendars
            .iter()
            .find(|calendar| form.is_on(calendar));
        let named = self.form_named();
        let in_pane = form.place == Where::Panel;
        let row = |glyph: &str| {
            div()
                .flex()
                .items_center()
                .gap(dp(10.))
                .min_h(dp(34.))
                .child(icon(glyph, 15., t.text3))
        };
        // Its icon beside the first line of what can take several.
        let tall_row = |glyph: &str| {
            div()
                .flex()
                .items_start()
                .gap(dp(10.))
                .min_h(dp(34.))
                .child(
                    div()
                        .flex_none()
                        .pt(dp(9.))
                        .child(icon(glyph, 15., t.text3)),
                )
        };
        let boxed = |field: &Entity<TextInput>| {
            div()
                .flex()
                .flex_1()
                .min_w(dp(0.))
                .items_center()
                .h(dp(32.))
                .px(dp(10.))
                .rounded(dp(8.))
                .bg(t.surface)
                .border_1()
                .border_color(t.control_edge)
                .child(field.clone())
        };
        let draft = form.draft(cx);
        let guests = form.invited(cx);
        let gone: Vec<&Guest> = form
            .event
            .iter()
            .flat_map(|event| &event.guests)
            .filter(|guest| !guests.iter().any(|g| g.email == guest.email))
            .collect();
        // The user's own reminder is nobody else's business, where its provider keeps it so.
        let is_own = form.event.as_ref().is_some_and(|event| {
            let draft = Draft {
                guests: guests.clone(),
                ..draft.clone()
            };
            !self.is_heard(event, &draft)
        });
        // Nor does a server that does not write to them tell them: the form says so.
        let is_own = is_own || !form.invites;
        let action = match (&form.event, guests.as_slice()) {
            (Some(_), _) if is_own => t!("calendar-save"),
            (Some(_), []) if gone.is_empty() => t!("calendar-save"),
            (Some(_), _) => t!("calendar-send-update"),
            (None, []) => t!("calendar-save"),
            (None, [one]) => t!("calendar-invite-one", name = solve::first_name(one)),
            (None, many) => t!("calendar-invite-many", n = many.len()),
        };
        let said = match gone.as_slice() {
            _ if !form.invites => SharedString::default(),
            [] if guests.is_empty() || is_own => SharedString::default(),
            [] => t!("calendar-guests-get-email"),
            [one] => t!("calendar-gets-cancellation", name = solve::first_name(one)),
            many => t!("calendar-get-cancellations", n = many.len()),
        };
        let is_new = form.event.is_none();
        let which = self.times_to_save(
            t,
            (!said.is_empty() && !gone.is_empty()).then(|| said.clone()),
            cx,
        );
        let buttons = div()
            .flex()
            .items_center()
            .justify_end()
            .gap(dp(8.))
            .pt(dp(8.))
            .child(
                button(t, ButtonKind::Ghost, &t!("calendar-cancel"), None)
                    .id("calendar-form-cancel")
                    .a11y_button(t!("calendar-cancel"))
                    .tab_index(0)
                    .press_soft()
                    .on_click(cx.listener(|this, _, _, cx| {
                        cx.stop_propagation();
                        this.cancel_form(cx)
                    })),
            )
            .child(
                crate::ui::glow(
                    button(t, ButtonKind::Primary, &action, Some("⌘↵"))
                        .id("calendar-form-save")
                        .debug_selector(|| "calendar-form-save".into())
                        .a11y_button(action.clone()),
                    "calendar-form-save",
                    true,
                )
                .tab_index(0)
                .when(!form.can_repeat() || form.has_uninvited(cx), |d| {
                    d.opacity(0.45).aria_disabled(true)
                })
                .press_soft()
                .on_click(cx.listener(|this, _, _, cx| {
                    cx.stop_propagation();
                    this.save_form(cx)
                })),
            );
        let where_kept = {
            let row = {
                let name = calendar.map_or_else(SharedString::default, |calendar| {
                    let name = self.calendar.prefs.calendar_name(calendar);
                    name.to_string().into()
                });
                let tone = self.calendar_color(t, calendar);
                let dot = div()
                    .flex()
                    .flex_none()
                    .justify_center()
                    .w(dp(15.))
                    .child(div().size(dp(11.)).rounded(dp(3.5)).bg(tone));
                div()
                    .flex()
                    .items_center()
                    .gap(dp(10.))
                    .min_h(dp(34.))
                    .child(dot)
                    .map(|d| {
                        if self.can_choose_calendar(form) {
                            d.child(self.chooser(t, form, Choosing::Calendar, name, cx))
                        } else {
                            d.child(div().pl(dp(9.)).text_color(t.text2).child(name))
                                .children(self.account_with(calendar).zip(calendar).map(
                                    |(account, calendar)| self.account_named(t, account, calendar),
                                ))
                        }
                    })
                    .child(div().flex_1())
                    .child(self.color_chooser(t, form, cx))
            };
            let mut rows = vec![row.into_any_element()];
            let note = self.form_calendar_note(t, form);
            rows.extend(note.map(IntoElement::into_any_element));
            let switches = self.sharing_row(t, form, cx);
            rows.extend(switches.map(IntoElement::into_any_element));
            rows
        };
        let video = (is_new && calendar.is_some_and(|c| c.video))
            .then(|| row("video").child(self.video_switch(t, form, cx)));
        let about: Vec<Div> = video
            .into_iter()
            .chain([
                row("map-pin").child(boxed(&form.room)),
                tall_row("pencil").child(form.description_row(t)),
            ])
            .collect();
        // They scroll where there is no room for them all. What the buttons will do stays in
        // sight with them.
        let fields = div()
            .flex()
            .flex_col()
            .gap(dp(6.))
            .px(dp(16.))
            .pt(dp(16.))
            .child(
                div()
                    .text_size(dp(17.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .pb(dp(6.))
                    .mb(dp(4.))
                    .border_b_1()
                    .border_color(t.border)
                    .child(form.title.clone()),
            )
            .children(self.sentence_row(t, form, cx))
            .child(tall_row("clock").child(self.time_fields(t, form, cx)))
            .children(
                self.repeat_row(t, form, cx)
                    .map(|row| tall_row("repeat").child(row)),
            )
            .children(self.repeat_settings(t, form, cx))
            .children(self.notes_of_file(t, form))
            .child(self.reminder_row(t, form, cx))
            .children((form.invites || !form.guests.is_empty()).then(|| {
                tall_row("users")
                    .py(dp(1.))
                    .child(self.guest_field(t, form, cx))
            }))
            .children((!form.invites).then(|| {
                let words = t!("calendar-no-guests");
                let ink = match form.has_uninvited(cx) {
                    true => crate::theme::readable_text_on(t.amber, t.raised, t.dark),
                    false => t.text3,
                };
                meta(words.clone(), ink)
                    .id("calendar-no-guests")
                    .role(gpui::Role::Status)
                    .aria_label(words)
                    .pl(dp(25.))
            }))
            .children(self.guest_suggestions(t, form, cx))
            .children(self.put_back_row(t, form, cx))
            .children(self.who_rows(t, form, cx))
            .children(
                form.has_guests()
                    .then(|| self.guests_said(t, form, cx))
                    .flatten(),
            )
            // In its pane, what is written comes first, and what is seldom changed is last.
            .map(|d| match in_pane {
                true => d.children(about).children(where_kept),
                false => d.children(where_kept).children(about),
            });
        let fields = match form.event.as_ref().filter(|_| form.only_reminder) {
            Some(event) => self.only_reminder(t, form, event, cx),
            None => fields,
        };
        blank
            .key_context(CONTEXT)
            .role(gpui::Role::Dialog)
            .aria_label(named)
            .tab_group()
            .flex()
            .flex_col()
            .min_h(dp(0.))
            // The arrows and Return in an open list.
            .on_action(cx.listener(|this, _: &ChoiceNext, window, cx| {
                let down = repeat::DATES_A_ROW as isize;
                if !this.step_choice(1, cx) && !this.step_date(down, window, cx) {
                    cx.propagate()
                }
            }))
            .on_action(cx.listener(|this, _: &ChoicePrev, window, cx| {
                let up = -(repeat::DATES_A_ROW as isize);
                if !this.step_choice(-1, cx) && !this.step_date(up, window, cx) {
                    cx.propagate()
                }
            }))
            .on_action(cx.listener(|this, _: &DateBefore, window, cx| {
                if !this.step_day(-1, cx)
                    && !this.step_form_color(-1, 0, cx)
                    && !this.step_date(-1, window, cx)
                {
                    cx.propagate()
                }
            }))
            .on_action(cx.listener(|this, _: &DateAfter, window, cx| {
                if !this.step_day(1, cx)
                    && !this.step_form_color(1, 0, cx)
                    && !this.step_date(1, window, cx)
                {
                    cx.propagate()
                }
            }))
            .on_action(cx.listener(|this, _: &ChoiceTake, _, cx| {
                if !this.take_choice_at_cursor(cx) {
                    cx.propagate()
                }
            }))
            .map(|d| on_form_keys(d, cx))
            .child(
                div()
                    .id("calendar-form-fields")
                    .debug_selector(|| "calendar-form-fields".into())
                    .min_h(dp(0.))
                    .when(in_pane, |d| d.flex_1())
                    .overflow_y_scroll()
                    .track_scroll(&form.fields)
                    .child(fields),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .gap(dp(6.))
                    .px(dp(16.))
                    .pb(dp(if in_pane { 12. } else { 16. }))
                    .when(in_pane, |d| {
                        d.pt(dp(4.)).border_t_1().border_color(t.border)
                    })
                    .children(
                        // With guests, it is said of them all under their names.
                        (!form.only_reminder && !form.has_guests())
                            .then(|| {
                                let copied = form.copied.as_ref().map(|copied| &copied.event);
                                self.form_availability(t, &draft, form.event.as_ref().or(copied))
                            })
                            .flatten(),
                    )
                    .map(|d| match which {
                        Some(which) => d.child(which.pt(dp(8.))),
                        None => d
                            .when(!said.is_empty(), |d| {
                                d.child(meta(said, t.text2).pl(dp(25.)))
                            })
                            .child(buttons),
                    }),
            )
    }

    /// Whether the time written is free, and what is there when it is not. Nothing of a day
    /// not read yet, nor of whole days.
    fn form_availability(&self, t: &Theme, draft: &Draft, event: Option<&Event>) -> Option<Div> {
        // What takes no time is in the way of nothing.
        if draft.start.is_day() || draft.free {
            return None;
        }
        let time = (draft.start.moment(), draft.end.moment());
        let met = self
            .calendar
            .book
            .clashes(event, draft.start, draft.end)
            .into_iter()
            .next();
        let (dot, words, under) = match met {
            None if !self.knows_calendar_between(time) => return None,
            None => (t.mint, t!("calendar-free-then"), None),
            Some(met) => {
                let times = card::when_met(met, draft.start);
                (t.amber, self.met_said(met), Some(times))
            }
        };
        Some(
            div()
                .flex()
                .items_center()
                .gap(dp(8.))
                .pt(dp(6.))
                .pl(dp(4.))
                .child(div().flex_none().size(dp(7.)).rounded_full().bg(dot))
                .child(
                    div()
                        .min_w(dp(0.))
                        .truncate()
                        .font_weight(FontWeight::MEDIUM)
                        .child(words),
                )
                .children(under.map(|under| meta(under, t.text2).flex_none())),
        )
    }

    fn time_fields(&self, t: &Theme, form: &Form, cx: &mut Context<Self>) -> Div {
        let day = |day: NaiveDate| when::day(day, when::WEEKDAY_DAY);
        let time = |at: DateTime<Local>| when::local(at, when::TIME);
        let first = day(form.start.date_naive()).into();
        let first = self.chooser(t, form, Choosing::Day, first, cx);
        // The dash goes with what it is before, should there be no room for one line.
        let until = |to| {
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(dp(4.))
                .child(div().text_color(t.text3).child("–"))
                .child(to)
        };
        let row = div()
            .flex()
            .flex_1()
            .flex_wrap()
            .items_center()
            .gap(dp(4.))
            .child(first);
        let row = if form.all_day {
            let last = day(form.last_day()).into();
            row.child(until(self.chooser(t, form, Choosing::LastDay, last, cx)))
        } else {
            let start = self.chooser(t, form, Choosing::Start, time(form.start).into(), cx);
            let end = self.chooser(t, form, Choosing::End, time(form.end).into(), cx);
            let hours = div().flex().flex_none().items_center().gap(dp(4.));
            row.child(hours.child(start).child(until(end)))
        };
        row.child(self.day_switches(t, form, cx))
    }

    /// Under its time: whether it is of whole days, and leaves the user available, which its
    /// pane has with who sees it.
    fn day_switches(&self, t: &Theme, form: &Form, cx: &mut Context<Self>) -> Div {
        let whole = t!("reading-event-all-day");
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .w_full()
            .child(
                self.form_switch(t, "calendar-whole-day", whole, form.all_day)
                    .on_click(cx.listener(|this, _, _, cx| {
                        cx.stop_propagation();
                        if let Some(form) = &mut this.calendar.form {
                            form.choosing = None;
                            form.toggle_all_day();
                        }
                        cx.notify();
                    })),
            )
            .children(
                (form.place == Where::Page)
                    .then(|| self.free_switch(t, form, cx))
                    .flatten(),
            )
    }

    fn free_switch(&self, t: &Theme, form: &Form, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        form.offers_free().then(|| {
            let words = t!("calendar-stay-available");
            self.form_switch(t, "calendar-stay-available", words, form.free)
                .on_click(cx.listener(|this, _, _, cx| {
                    cx.stop_propagation();
                    if let Some(form) = &mut this.calendar.form {
                        form.free = !form.free;
                    }
                    cx.notify();
                }))
        })
    }

    /// Under its calendar: whether the others who see that calendar are not told what it is.
    fn sharing_row(&self, t: &Theme, form: &Form, cx: &mut Context<Self>) -> Option<Div> {
        let words = t!("calendar-private");
        let switch = form.offers_private().then(|| {
            self.form_switch(t, "calendar-private", words, form.marked_private)
                .on_click(cx.listener(|this, _, _, cx| {
                    cx.stop_propagation();
                    if let Some(form) = &mut this.calendar.form {
                        form.marked_private = !form.marked_private;
                    }
                    cx.notify();
                }))
        });
        let free = (form.place == Where::Panel)
            .then(|| self.free_switch(t, form, cx))
            .flatten();
        if free.is_none() && switch.is_none() {
            return None;
        }
        let row = div().flex().flex_wrap().items_center();
        let row = row.min_h(dp(34.)).pl(dp(25.));
        Some(row.children(free).children(switch))
    }

    fn reminder_row(&self, t: &Theme, form: &Form, cx: &mut Context<Self>) -> Div {
        let value = remind::said(form.reminder(), form.all_day);
        div()
            .flex()
            .items_center()
            .gap(dp(10.))
            .min_h(dp(34.))
            .child(icon("bell", 15., t.text3))
            .child(self.chooser(t, form, Choosing::Reminder, value, cx))
    }

    /// Someone else's meeting: what it is, and the user's own reminder of it.
    fn only_reminder(&self, t: &Theme, form: &Form, event: &Event, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(dp(6.))
            .px(dp(16.))
            .pt(dp(16.))
            .child(
                div()
                    .text_size(dp(15.))
                    .line_height(dp(20.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(super::grid::title_of(event)),
            )
            .child(meta(card::when_said(event), t.text2))
            .child(self.reminder_row(t, form, cx))
    }

    fn video_switch(&self, t: &Theme, form: &Form, cx: &mut Context<Self>) -> Stateful<Div> {
        self.form_switch(t, "calendar-video", t!("calendar-add-video"), form.video)
            .on_click(cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                if let Some(form) = &mut this.calendar.form {
                    form.video = !form.video;
                }
                cx.notify();
            }))
    }

    /// A checkbox and its words, pressed together.
    fn form_switch(
        &self,
        t: &Theme,
        id: &'static str,
        label: SharedString,
        on: bool,
    ) -> Stateful<Div> {
        let (hover, focus) = (t.hover, t.focus);
        div()
            .id(id)
            .role(gpui::Role::CheckBox)
            .aria_label(label.clone())
            .aria_toggled(if on {
                gpui::Toggled::True
            } else {
                gpui::Toggled::False
            })
            .tab_index(0)
            .flex()
            .flex_none()
            .items_center()
            .gap(dp(8.))
            .h(dp(30.))
            .px(dp(8.))
            .rounded(dp(8.))
            .border_1()
            .border_color(gpui::transparent_black())
            .focus_visible(move |s| s.border_color(focus))
            .cursor_pointer()
            .own_press()
            .hover(move |s| s.bg(hover))
            .child(super::side::tick(t, t.violet, on))
            .child(label)
    }

    /// A value of the form that opens a list to choose another from.
    pub(super) fn chooser(
        &self,
        t: &Theme,
        form: &Form,
        what: Choosing,
        value: SharedString,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let open = form.choosing == Some(what);
        let name = match what {
            Choosing::Day if !form.all_day => t!("calendar-day"),
            Choosing::Day | Choosing::Start => t!("calendar-start"),
            Choosing::LastDay | Choosing::End => t!("calendar-end"),
            Choosing::Calendar => t!("calendar-calendar"),
            Choosing::Repeat => t!("calendar-repeat"),
            Choosing::Reminder => t!("calendar-reminder"),
            Choosing::Unit => t!("calendar-repeat-number-a11y"),
            Choosing::Ending | Choosing::Until => t!("calendar-repeat-end"),
            Choosing::Color => t!("calendar-color"),
        };
        let account = (what == Choosing::Calendar)
            .then_some(form.calendar.as_ref())
            .flatten()
            .and_then(|(id, _)| self.calendar.prefs.accounts.iter().find(|a| a.id == *id));
        let (hover, focus) = (t.hover, t.focus);
        div()
            .id(("calendar-chooser", what as usize))
            .role(gpui::Role::ComboBox)
            .aria_label(name)
            .aria_value(value.clone())
            .when_some(account, |d, account| {
                let name = self.calendar.prefs.account_name(account);
                d.aria_description(format!("{name}, {}", self.account_said(account)))
            })
            .aria_expanded(open)
            .debug_selector(move || format!("calendar-chooser-{what:?}"))
            .track_focus(form.chooser_focus(what))
            .tab_index(0)
            .relative()
            .flex()
            .items_center()
            .min_w(dp(0.))
            .gap(dp(4.))
            .min_h(dp(30.))
            .px(dp(8.))
            .rounded(dp(8.))
            .border_1()
            .border_color(gpui::transparent_black())
            .focus_visible(move |s| s.border_color(focus))
            .cursor_pointer()
            .own_press()
            .when(open, |d| d.bg(t.selected))
            .when(!open, |d| d.hover(move |s| s.bg(hover)))
            .children(
                account.map(|account| names::service_logo(t, account.service, 14.).mr(dp(4.))),
            )
            .when_some(
                form.color.filter(|_| what == Choosing::Color),
                |d, color| {
                    let square = div().flex_none().size(dp(12.)).rounded(dp(4.));
                    d.child(square.mr(dp(2.)).bg(c(color, 1.)))
                },
            )
            .child(
                div()
                    .min_w(dp(0.))
                    // How it repeats is read whole.
                    .when(what != Choosing::Repeat, |d| d.truncate())
                    .child(value),
            )
            .when(!matches!(what, Choosing::Start | Choosing::End), |d| {
                d.child(icon("down", 12., t.text3))
            })
            .on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.choose(what, cx)
            }))
            .when(open, |d| d.child(self.chooser_list(t, form, what, cx)))
    }

    fn account_with(&self, calendar: Option<&Calendar>) -> Option<&Account> {
        let id = &calendar?.account;
        self.calendar.prefs.accounts.iter().find(|a| a.id == *id)
    }

    /// The calendars an event can go in, under the account each is in.
    fn calendars_to_choose(&self, t: &Theme, form: &Form, cx: &mut Context<Self>) -> AnyElement {
        let hover = t.hover;
        let calendars = self.form_calendars();
        let heads = starts_account(&calendars);
        let mut rows = Vec::new();
        for (i, calendar) in calendars.iter().enumerate() {
            let account = self.account_with(Some(calendar));
            let of = account.map(|account| self.calendar.prefs.account_name(account).to_string());
            if let Some(account) = account.filter(|_| heads[i]) {
                let name = self.calendar.prefs.account_label(account);
                let head = div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(dp(9.))
                    .h(dp(HEAD))
                    .px(dp(8.))
                    .when(i > 0, |d| d.mt(dp(HEAD_GAP)))
                    .text_color(t.text2)
                    .child(names::service_logo(t, account.service, 16.))
                    .child(div().min_w(dp(0.)).truncate().child(name));
                rows.push(head.into_any_element());
            }
            let name = self.calendar.prefs.calendar_name(calendar).to_string();
            let said = account.zip(of);
            let tone = self.calendar_color(t, Some(calendar));
            let row = div()
                .id(("calendar-option", i))
                .role(gpui::Role::ListBoxOption)
                .aria_label(name.clone())
                .when_some(said, |d, (account, of)| {
                    d.aria_description(format!("{of}, {}", self.account_said(account)))
                })
                .aria_selected(i == form.at)
                .flex()
                .flex_none()
                .items_center()
                .gap(dp(9.))
                .h(dp(ROW))
                .px(dp(8.))
                .rounded(dp(7.))
                .cursor_pointer()
                .when(i == form.at, |d| d.bg(t.selected))
                .when(i != form.at, |d| d.hover(move |s| s.bg(hover)))
                .child(
                    div()
                        .flex_none()
                        .mx(dp(3.))
                        .size(dp(10.))
                        .rounded(dp(3.))
                        .bg(tone),
                )
                .child(div().flex_1().min_w(dp(0.)).truncate().child(name))
                .when(form.is_on(calendar), |d| {
                    d.child(icon("check", 14., t.text))
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.take_choice(i, cx)
                }));
            rows.push(row.into_any_element());
        }
        div()
            .id("calendar-choices")
            .role(gpui::Role::ListBox)
            .max_h(dp(LIST + 8.))
            .overflow_y_scroll()
            .track_scroll(&form.scroll)
            .p(dp(4.))
            .children(rows)
            .into_any_element()
    }

    /// The list under a value, over what is below it.
    fn chooser_list(
        &self,
        t: &Theme,
        form: &Form,
        what: Choosing,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let hover = t.hover;
        let width = match what {
            Choosing::Day | Choosing::LastDay | Choosing::Until => 232.,
            Choosing::Start => 104.,
            Choosing::End => 176.,
            Choosing::Reminder => 232.,
            Choosing::Repeat => 280.,
            Choosing::Unit => 176.,
            Choosing::Ending => 224.,
            Choosing::Calendar => 300.,
            Choosing::Color => 278.,
        };
        let day = match what {
            Choosing::Day => Some(form.start.date_naive()),
            Choosing::LastDay => Some(form.last_day()),
            Choosing::Until => Some(form.repeat.until),
            _ => None,
        };
        let content = if let Some(picked) = day {
            let on_day: side::OnDay = Rc::new(move |this, day, cx| {
                if let Some(form) = &mut this.calendar.form {
                    form.choosing = None;
                    match what {
                        Choosing::LastDay => form.end_on(day),
                        Choosing::Until => {
                            form.repeat.until = day;
                            form.put_on_first();
                        }
                        _ => form.move_to(day),
                    }
                }
                this.follow_form(cx);
            });
            let on_month: side::OnMonth = Rc::new(|this, month, cx| {
                if let Some(form) = &mut this.calendar.form {
                    form.month = month;
                }
                cx.notify();
            });
            let month = side::MiniMonth {
                id: "form-month",
                month: form.month,
                picked: (picked, picked),
                from: (what == Choosing::LastDay).then(|| form.start.date_naive()),
                on_day,
                on_month,
            };
            div()
                .p(dp(8.))
                .child(self.mini_month(t, month, cx))
                .into_any_element()
        } else if what == Choosing::Calendar {
            self.calendars_to_choose(t, form, cx)
        } else if what == Choosing::Color {
            self.form_colors(t, form, cx)
        } else {
            let rows = self.choices(form);
            let at = form.at;
            div()
                .id("calendar-choices")
                .role(gpui::Role::ListBox)
                .max_h(dp(list_height(Some(what), rows.len()) + 8.))
                .overflow_y_scroll()
                .track_scroll(&form.scroll)
                .p(dp(4.))
                .children(rows.into_iter().enumerate().map(|(i, (label, more))| {
                    div()
                        .id(("calendar-option", i))
                        .role(gpui::Role::ListBoxOption)
                        .aria_label(label.clone())
                        .aria_selected(i == at)
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap(dp(8.))
                        .h(dp(ROW))
                        .px(dp(8.))
                        .rounded(dp(7.))
                        .cursor_pointer()
                        .when(i == at, |d| d.bg(t.selected))
                        .when(i != at, |d| d.hover(move |s| s.bg(hover)))
                        .child(div().flex_1().min_w(dp(0.)).truncate().child(label))
                        .children(more.map(|more| meta(more, t.text2).min_w(dp(0.)).truncate()))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.take_choice(i, cx)
                        }))
                }))
                .into_any_element()
        };
        div()
            .absolute()
            .left_0()
            .top(dp(32.))
            .child(
                gpui::deferred(
                    gpui::anchored()
                        .snap_to_window_with_margin(crate::ui::to_screen(8.))
                        .child(
                            div()
                                .id("calendar-chooser-list")
                                .occlude()
                                .w(dp(width))
                                .rounded(dp(10.))
                                .bg(t.raised)
                                .border_1()
                                .border_color(t.border_strong)
                                .shadow(vec![shadow(t.shadow, 12., 32., -10.)])
                                .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                                    if let Some(form) = &mut this.calendar.form {
                                        form.choosing = None;
                                        cx.notify();
                                    }
                                }))
                                .child(content)
                                .children(
                                    (what == Choosing::Calendar)
                                        .then(|| self.left_out_note(t, form))
                                        .flatten(),
                                ),
                        ),
                )
                .with_priority(2),
            )
            .into_any_element()
    }

    /// A guest in the field, and the button that takes them out.
    pub(super) fn guest_chip(
        &self,
        t: &Theme,
        i: usize,
        guest: &Guest,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let hover = t.selected;
        let name = name_of(guest);
        let label = t!("calendar-remove-guest", name = name.clone());
        let remove = move |this: &mut Self, cx: &mut Context<Self>| {
            if let Some(form) = &mut this.calendar.form
                && i < form.guests.len()
            {
                form.guests.remove(i);
            }
            cx.notify();
        };
        chip(t, self.guest_face(guest, 18.), &name)
            .id(("calendar-guest", i))
            .debug_selector(move || format!("calendar-guest-{i}"))
            .on_key_down(cx.listener(move |this, event: &gpui::KeyDownEvent, _, cx| {
                if ["backspace", "delete"].contains(&event.keystroke.key.as_str()) {
                    cx.stop_propagation();
                    this.focus_form_guests(cx);
                    remove(this, cx);
                }
            }))
            .child(
                div()
                    .id(("calendar-guest-remove", i))
                    .a11y_button(label)
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(dp(18.))
                    .rounded(dp(5.))
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover))
                    .child(icon("x", 11., t.text2))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        remove(this, cx);
                    })),
            )
    }

    /// The people the text typed could mean, under the field.
    fn guest_suggestions(&self, t: &Theme, form: &Form, cx: &mut Context<Self>) -> Option<Div> {
        let list = || div().flex().flex_col().pl(dp(25.));
        let ink = crate::theme::readable_text_on(t.amber, t.raised, t.dark);
        let unknown = form.unknown.then(|| {
            let words = if form.suggested.is_empty() {
                t!("calendar-nobody-by-that-name")
            } else {
                t!("calendar-pick-who")
            };
            meta(words.clone(), ink)
                .id("calendar-guest-unknown")
                .role(gpui::Role::Status)
                .aria_label(words)
        });
        if form.suggested.is_empty() && unknown.is_none() {
            return None;
        }
        let hover = t.hover;
        Some(
            list()
                .children(unknown)
                .children(form.suggested.iter().enumerate().map(|(i, guest)| {
                    let picked = guest.clone();
                    let name = name_of(guest);
                    div()
                        .id(("calendar-suggestion", i))
                        .a11y_button(name.clone())
                        .aria_description(guest.email.clone())
                        .flex()
                        .items_center()
                        .gap(dp(8.))
                        .h(dp(ROW))
                        .px(dp(6.))
                        .rounded(dp(7.))
                        .cursor_pointer()
                        .when(i == form.suggestion, |d| d.bg(t.selected))
                        .when(i != form.suggestion, |d| d.hover(move |s| s.bg(hover)))
                        .child(self.guest_face(guest, 20.))
                        .child(div().flex_none().child(name.clone()))
                        .when(name != guest.email, |d| {
                            d.child(
                                meta(guest.email.clone(), t.text2)
                                    .flex_1()
                                    .min_w(dp(0.))
                                    .truncate(),
                            )
                        })
                        // The field keeps the keyboard: pressed, not clicked.
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, window, cx| {
                                window.prevent_default();
                                cx.stop_propagation();
                                this.add_guest(picked.clone(), cx)
                            }),
                        )
                })),
        )
    }

    /// Whether the event being written has its place on the page's hours, where the form
    /// opens beside it.
    pub(super) fn form_has_a_block(&self) -> bool {
        self.calendar.form.as_ref().is_some_and(|form| {
            self.calendar.prefs.span != Span::Month
                && form
                    .times()
                    .is_some_and(|(start, _)| self.calendar.days().contains(&start.date_naive()))
        }) && self.form_apart().is_none()
    }

    /// The form at the top of the page: of an event with no hours, or with guests, whose
    /// hours beside it stay in sight.
    pub(super) fn form_alone(&self, t: &Theme, cx: &mut Context<Self>) -> Option<Div> {
        let on_page = self
            .calendar
            .form
            .as_ref()
            .is_some_and(|form| form.place == Where::Page);
        (on_page && !self.form_has_a_block()).then(|| {
            let is_left = self.form_apart() == Some(card::Apart::Left);
            let form = self.event_form(t, cx);
            let sheet = self
                .sheet_over(t, card::WIDE, form, cx)
                .max_h(dp(self.tallest_apart(cx)));
            let anchor = match is_left {
                true => gpui::Anchor::TopLeft,
                false => gpui::Anchor::TopRight,
            };
            div()
                .absolute()
                .top(dp(card::APART_TOP))
                .map(|d| match is_left {
                    true => d.left(dp(card::APART)),
                    false => d.right(dp(card::APART)),
                })
                .child(
                    gpui::anchored()
                        .anchor(anchor)
                        .snap_to_window_with_margin(crate::ui::to_screen(card::GAP))
                        .child(self.over_notices(sheet, cx)),
                )
        })
    }
}

/// Which of these calendars are the first of their account.
fn starts_account(calendars: &[Calendar]) -> Vec<bool> {
    let first =
        |(i, calendar): (usize, &Calendar)| i == 0 || calendars[i - 1].account != calendar.account;
    calendars.iter().enumerate().map(first).collect()
}

fn title_or_none(draft: &Draft) -> SharedString {
    if draft.title.is_empty() {
        t!("calendar-untitled")
    } else {
        draft.title.clone().into()
    }
}

/// What a guest is called: their name, else their address.
pub fn name_of(guest: &Guest) -> String {
    match guest.name.is_empty() {
        true => guest.email.clone(),
        false => guest.name.clone(),
    }
}

/// A guest's face and name, without what can be done to them.
pub fn chip(t: &Theme, face: AnyElement, name: &str) -> Div {
    div()
        .flex()
        .items_center()
        .gap(dp(5.))
        .h(dp(24.))
        .pl(dp(2.))
        .pr(dp(1.))
        .max_w(dp(220.))
        .rounded(dp(7.))
        .border_1()
        .border_color(gpui::transparent_black())
        .bg(t.hover)
        .text_color(t.text)
        .child(face)
        .child(div().min_w(dp(0.)).truncate().child(name.to_string()))
}

fn invited(email: &str, name: &str) -> Guest {
    Guest {
        email: email.trim().to_string(),
        name: name.trim().to_string(),
        answer: Answer::Waiting,
        optional: false,
        unreached: false,
    }
}

/// An address nobody reads: the sender of newsletters and receipts is not a guest.
fn is_automatic(address: &str) -> bool {
    let name = address.split('@').next().unwrap_or_default().to_lowercase();
    let name = name.replace(['-', '_', '.'], "");
    [
        "noreply",
        "donotreply",
        "notification",
        "newsletter",
        "mailer",
    ]
    .iter()
    .any(|word| name.contains(word))
}

#[cfg(test)]
mod tests {
    use super::super::elsewhere::tests::edit;
    use super::super::tests::{Cx, on_the_calendar};
    use super::*;

    #[test]
    fn an_accounts_name_is_over_its_first_calendar() {
        let heads = [true, false, true];
        assert_eq!(tops(&heads), [28., 58., 122.]);
        assert!(tops(&[]).is_empty());
    }

    #[test]
    fn a_newsletter_is_not_a_guest() {
        assert!(is_automatic("no-reply@example.com"));
        assert!(!is_automatic("jonah@example.com"));
    }

    #[test]
    fn whole_days_and_hours_are_each_as_they_were_before_the_other() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = on_the_calendar(&mut app);
        cx.simulate_keystrokes("b");
        cx.run_until_parked();
        nimbra.update(cx, |n, cx| {
            let form = n.calendar.form.as_mut().unwrap();
            let hours = form.times();
            form.toggle_all_day();
            form.days = 3;
            let days = form.draft(cx);
            assert_eq!(
                (days.end.moment() - days.start.moment()).num_days(),
                3,
                "three whole days"
            );
            form.toggle_all_day();
            assert_eq!(form.times(), hours);
            form.toggle_all_day();
            assert_eq!(form.draft(cx).end, days.end);
        });
    }

    /// A form with whole days on, and what is chosen in it: its first and last days as written.
    fn written(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> (NaiveDate, NaiveDate, i64) {
        nimbra.read_with(cx, |n, cx| {
            let form = n.calendar.form.as_ref().expect("the form");
            let draft = form.draft(cx);
            let (When::Day(first), When::Day(after)) = (draft.start, draft.end) else {
                panic!("hours")
            };
            (first, form.last_day(), (after - first).num_days())
        })
    }

    fn press(cx: &mut Cx, selector: &'static str) {
        let there = cx.debug_bounds(selector).expect(selector).center();
        cx.simulate_click(there, gpui::Modifiers::default());
        cx.run_until_parked();
    }

    fn whole_days(app: &mut gpui::TestAppContext) -> (Entity<Nimbra>, &mut Cx) {
        let (_one, nimbra, cx) = on_the_calendar(app);
        cx.simulate_keystrokes("b");
        cx.run_until_parked();
        nimbra.update(cx, |n, cx| {
            let form = n.calendar.form.as_mut().unwrap();
            form.move_to(day(2026, 12, 22));
            form.toggle_all_day();
            cx.notify();
        });
        cx.run_until_parked();
        (nimbra, cx)
    }

    fn day(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    #[test]
    fn the_last_of_its_whole_days_is_chosen_in_the_same_month() {
        let mut app = gpui::TestAppContext::single();
        let (nimbra, cx) = whole_days(&mut app);
        let (first, last) = (day(2026, 12, 22), day(2026, 12, 23));
        assert_eq!(written(&nimbra, cx), (first, first, 1), "one day at first");
        press(cx, "calendar-chooser-LastDay");
        press(cx, "form-month 2026-12-23");
        assert_eq!(written(&nimbra, cx), (first, last, 2), "exactly two days");

        // The days before the first are there, and do nothing.
        press(cx, "calendar-chooser-LastDay");
        press(cx, "form-month 2026-12-21");
        assert_eq!(written(&nimbra, cx), (first, last, 2));
        nimbra.read_with(cx, |n, _| {
            let form = n.calendar.form.as_ref().unwrap();
            assert_eq!(form.choosing, Some(Choosing::LastDay), "still to choose");
        });
        press(cx, "form-month 2026-12-22");
        assert_eq!(written(&nimbra, cx), (first, first, 1), "one day again");
    }

    #[test]
    fn both_days_are_whole_in_the_form_of_the_day_panel() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = on_the_calendar(&mut app);
        nimbra.update(cx, |n, cx| {
            n.close_calendar(cx);
            n.toggle_day_panel(cx);
            n.new_event(cx);
            let form = n.calendar.form.as_mut().unwrap();
            assert_eq!(form.place, Where::Panel);
            form.last_for(3);
        });
        cx.run_until_parked();
        let form = cx.debug_bounds("calendar-form-fields").unwrap();
        for which in ["calendar-chooser-Day", "calendar-chooser-LastDay"] {
            let chooser = cx.debug_bounds(which).unwrap();
            assert!(chooser.right() <= form.right(), "{which}");
        }
    }

    #[test]
    fn another_first_day_keeps_how_many_there_are() {
        let mut app = gpui::TestAppContext::single();
        let (nimbra, cx) = whole_days(&mut app);
        let form = |n: &mut Nimbra| n.calendar.form.as_mut().unwrap().end_on(day(2026, 12, 24));
        nimbra.update(cx, |n, _| form(n));
        press(cx, "calendar-chooser-Day");
        press(cx, "form-month 2026-12-30");
        let moved = (day(2026, 12, 30), day(2027, 1, 1), 3);
        assert_eq!(written(&nimbra, cx), moved);
    }

    #[test]
    fn the_arrows_choose_the_last_day_which_is_never_before_the_first() {
        let mut app = gpui::TestAppContext::single();
        let (nimbra, cx) = whole_days(&mut app);
        let first = day(2026, 12, 22);
        // Tab goes from the first day to the last.
        cx.update(|window, cx| {
            let form = nimbra.read(cx).calendar.form.as_ref().unwrap();
            let first = form.chooser_focus(Choosing::Day).clone();
            window.focus(&first, cx);
        });
        cx.run_until_parked();
        cx.simulate_keystrokes("tab");
        cx.run_until_parked();
        cx.update(|window, cx| {
            let form = nimbra.read(cx).calendar.form.as_ref().unwrap();
            assert!(form.chooser_focus(Choosing::LastDay).is_focused(window));
        });
        nimbra.update(cx, |n, cx| n.choose(Choosing::LastDay, cx));
        cx.run_until_parked();
        cx.simulate_keystrokes("down right");
        assert_eq!(written(&nimbra, cx), (first, day(2026, 12, 30), 9));
        cx.simulate_keystrokes("down");
        nimbra.read_with(cx, |n, _| {
            let month = n.calendar.form.as_ref().unwrap().month;
            assert_eq!(month, day(2027, 1, 1), "the month follows");
        });
        cx.simulate_keystrokes("up up up left");
        assert_eq!(written(&nimbra, cx), (first, first, 1));
        cx.simulate_keystrokes("right enter");
        cx.run_until_parked();
        assert_eq!(written(&nimbra, cx), (first, day(2026, 12, 23), 2));
        nimbra.read_with(cx, |n, _| {
            assert_eq!(n.calendar.form.as_ref().unwrap().choosing, None);
        });
    }

    #[test]
    fn its_days_do_not_change_its_hours_nor_move_the_form() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = on_the_calendar(&mut app);
        cx.simulate_keystrokes("b");
        cx.run_until_parked();
        let form = |n: &mut Nimbra, cx: &mut Context<Nimbra>, with: fn(&mut Form)| {
            with(n.calendar.form.as_mut().unwrap());
            cx.notify();
        };
        let hours = nimbra.read_with(cx, |n, _| n.calendar.form.as_ref().unwrap().times());
        nimbra.update(cx, |n, cx| form(n, cx, Form::toggle_all_day));
        cx.run_until_parked();
        let before = cx.debug_bounds("calendar-chooser-Day").unwrap();
        let switch = cx.debug_bounds("calendar-chooser-Reminder").unwrap();
        nimbra.update(cx, |n, cx| {
            form(n, cx, |form| form.end_on(days_away(form.last_day(), 40)));
        });
        cx.run_until_parked();
        assert_eq!(cx.debug_bounds("calendar-chooser-Day").unwrap(), before);
        let below = cx.debug_bounds("calendar-chooser-Reminder").unwrap();
        assert_eq!(below, switch, "as high with many days as with one");
        nimbra.update(cx, |n, cx| form(n, cx, Form::toggle_all_day));
        cx.run_until_parked();
        assert!(cx.debug_bounds("calendar-chooser-LastDay").is_none());
        let form = nimbra.read_with(cx, |n, _| n.calendar.form.as_ref().unwrap().times());
        assert_eq!(form, hours);
    }

    #[test]
    fn an_event_of_whole_days_opens_with_its_last_and_is_saved_with_another() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = on_the_calendar(&mut app);
        let freeze = |n: &Nimbra| {
            let mut events = n.calendar.book.events.iter();
            events.find(|event| event.title == "Code freeze").cloned()
        };
        let event = nimbra.read_with(cx, |n, _| freeze(n)).expect("the event");
        edit(&nimbra, cx, (&event.account, &event.calendar, &event.id));
        let first = day(2026, 12, 21);
        assert_eq!(written(&nimbra, cx), (first, day(2026, 12, 23), 3));
        press(cx, "calendar-chooser-LastDay");
        press(cx, "form-month 2026-12-24");
        nimbra.update(cx, |n, cx| n.save_form(cx));
        cx.run_until_parked();
        let saved = nimbra.read_with(cx, |n, _| freeze(n)).expect("the event");
        assert_eq!(saved.start, When::Day(first));
        assert_eq!(saved.end, When::Day(day(2026, 12, 25)), "the day after");
    }

    #[test]
    fn a_list_of_ends_starts_a_quarter_after_the_start() {
        let start = minute_of(NaiveDate::from_ymd_opt(2026, 12, 22).unwrap(), 600);
        let ends = ends(start);
        assert_eq!((ends[0] - start).num_minutes(), 15);
        assert_eq!((ends[95] - start).num_hours(), 24);
        assert_eq!(quarters().count(), 96);
    }
}
