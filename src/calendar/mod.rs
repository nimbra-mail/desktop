//! The calendar in Nimbra: the user's own, at Google, Microsoft or Zoho, connected apart
//! from their mail (`nimbra_core::calendar`).
//!
//! It is a page of the main window in place of the list and the reading pane (`page`), and a
//! panel of one day beside the mail (`panel`). Both draw their hours with `grid`. An
//! invitation in an email is answered where it is read (`invitation`), and two meetings at
//! the same time are told apart there (`solve`, `ask`).
//!
//! - `prefs`, `book`, `layout`, `solve`, `changes`: what it knows and works out, apart from
//!   the drawing.
//! - `sync`: reading the accounts, keeping them up to date, and telling them of changes, once
//!   they can no longer be undone (`outbox`).
//! - `assistants`, `assistant_sheet`: what an assistant may read of it, and what one asks to
//!   change, shown to the user first.
//! - `called_off`: whether an invitation was cancelled by a later email.
//! - `colors`: the colours the user picks, for a calendar or an event.
//! - `elsewhere`: an event put on another calendar from its form.
//! - `from_file`: an event of a calendar file, put on a calendar from its email.
//! - `links`: the web links in an event's place and notes, on its card.
//! - `manage`: whole calendars, added to an account or deleted from it.
//! - `names`: the names the user gives, and each provider's logo.
//! - `reminders`: the notification before each meeting.
//! - `repeat`: how a new event comes back, in its form.
//! - `search`: finding an event, in what is kept and at the providers.
//! - `together`: when the guests of the event being written are free.
//! - `sample`: the sample calendar.
//! - `zones`: a second time zone, beside the hours.
//!
//! With Spaces, the switcher in the sidebar filters the calendar without leaving it. It
//! opens on every Space at once; one Space shows its own calendars, and the others' events
//! only as Busy.

mod anew;
mod ask;
mod assistant_sheet;
pub(crate) mod assistants;
mod book;
mod called_off;
mod card;
mod changes;
mod colors;
mod connect;
mod description;
mod duplicate;
mod elsewhere;
mod form;
mod from_file;
mod grid;
mod invitation;
mod keys;
mod layout;
mod links;
mod manage;
mod names;
mod optional;
mod outbox;
mod page;
mod panel;
mod password;
pub(in crate::app) mod prefs;
mod quick;
mod remind;
mod reminders;
mod repeat;
mod sample;
mod screens;
mod search;
mod sentence;
mod series;
mod side;
mod solve;
mod sync;
mod together;
mod zones;

#[cfg(test)]
mod arrival_tests;
#[cfg(test)]
mod available_tests;
#[cfg(test)]
mod called_off_tests;
#[cfg(test)]
mod copies_tests;
#[cfg(test)]
mod links_tests;
#[cfg(test)]
mod manage_tests;
#[cfg(test)]
mod names_tests;
#[cfg(test)]
mod password_tests;
#[cfg(test)]
mod tests;

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use chrono::{DateTime, Local, NaiveDate, Utc};
use gpui::Task;
use nimbra_core::calendar::{
    Calendar, Event, Provider,
    kept::{Agenda, Month},
};

use serde::{Deserialize, Serialize};

use super::reader_keys::AsStop as _;
use super::*;
pub(super) use assistant_sheet::AssistantEvent;
use book::{Book, EventKey, View};
pub(super) use connect::SERVICES;
pub(crate) use keys::{bindings as key_bindings, *};
use layout::days_away;
pub(super) use manage::About;
pub(super) use names::{kept_at, service_logo};
use prefs::{ALL_SPACES, CalendarPrefs, Span};
use solve::Solving;
pub(super) use sync::MailEnd;
pub(super) use zones::{choices as zone_choices, name_of as zone_name};

/// Everything about the calendar in the main window.
pub(super) struct CalendarState {
    /// The page is shown, in place of the mail.
    open: bool,
    prefs: CalendarPrefs,
    /// The day looked at: its week or month is the one shown.
    day: NaiveDate,
    /// Every Space at once, rather than the Space shown.
    together: bool,
    /// What is on screen, made from `agendas` as they change.
    book: Book,
    /// Each connected account's calendars and events, by account id.
    agendas: BTreeMap<String, Agenda>,
    sync: sync::Sync,
    called_off: called_off::CalledOff,
    /// The event whose card is open.
    card: Option<EventKey>,
    on_card: RefCell<links::OnCard>,
    /// How far up the notices reached while the card or the form is open: it stays over them,
    /// and does not come down under the pointer as they go.
    lifted: Cell<f32>,
    /// Its links, for the keyboard.
    card_stops: super::reader_keys::Scope,
    /// The card asks before it deletes its event: which times, or that its guests are told.
    deleting: bool,
    /// The colours open on the card.
    coloring: Option<colors::Coloring>,
    /// The list of cities open over the hours.
    zone_picking: Option<zones::Picking>,
    form: Option<form::Form>,
    solving: Option<Solving>,
    /// Where a click would put the meeting being moved: the half hour under the pointer.
    aimed: Option<DateTime<Local>>,
    /// The messages of `solving` that writing help is at work on.
    writing: Vec<ask::Writing>,
    /// The field one message of `solving` is written in, while it is.
    message: Option<ask::Message>,
    drag: Option<grid::Drag>,
    asked: Vec<Asked>,
    /// The last event that could not be saved, or was put away, to write it again.
    unsaved: Option<sync::Unsaved>,
    panel: panel::DayPanel,
    managing: manage::Managing,
    /// The sheet that signs in with a password.
    password: Option<password::PasswordSheet>,
    connecting: Option<connect::Connecting>,
    /// The last sign-in that did not work, and why.
    connect_failed: Option<(nimbra_core::calendar::Service, SharedString)>,
    /// The month the sidebar was turned to, when it is not the page's.
    side_month: Option<NaiveDate>,
    /// The account or calendar being given a name in the sidebar (`names`).
    renaming: Option<names::Renaming>,
    /// The sidebar's row under the pointer: it shows its pencil.
    pointed: Option<SidebarRow>,
    page_hours: grid::Hours,
    /// The search panel, while it is open on the page.
    pub(super) search: Option<search::Search>,
    /// The result it opened, for Esc to go back from.
    visit: Option<search::Visit>,
    /// Where a month's days were last drawn.
    month_cells: Rc<Cell<Option<gpui::Bounds<gpui::Pixels>>>>,
    /// The sample's clock, when it is held.
    held_clock: Option<DateTime<Local>>,
}

/// A meeting its organizer was asked to move, until they do: it is not asked again.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Asked {
    account: String,
    uid: String,
    /// When it is, and when the user would like it.
    was: DateTime<Utc>,
    to: DateTime<Utc>,
}

impl CalendarState {
    pub(super) fn new(demo: bool) -> Self {
        let held_clock = demo.then(sample::held_clock).flatten();
        let today = held_clock.unwrap_or_else(Local::now).date_naive();
        let prefs = if demo {
            CalendarPrefs {
                accounts: sample::accounts(),
                ..CalendarPrefs::default()
            }
        } else {
            prefs::load()
        };
        Self {
            open: false,
            prefs,
            day: today,
            together: true,
            book: Book::default(),
            agendas: BTreeMap::new(),
            sync: sync::Sync::default(),
            called_off: called_off::CalledOff::default(),
            card: None,
            on_card: RefCell::default(),
            lifted: Cell::default(),
            card_stops: Default::default(),
            deleting: false,
            coloring: None,
            zone_picking: None,
            form: None,
            solving: None,
            aimed: None,
            writing: Vec::new(),
            message: None,
            drag: None,
            asked: Vec::new(),
            unsaved: None,
            panel: panel::DayPanel::new(today),
            managing: manage::Managing::default(),
            password: None,
            connecting: None,
            connect_failed: None,
            side_month: None,
            renaming: None,
            pointed: None,
            page_hours: grid::Hours::default(),
            search: None,
            visit: None,
            month_cells: Rc::default(),
            held_clock,
        }
    }

    fn now(&self) -> DateTime<Local> {
        self.held_clock.unwrap_or_else(Local::now)
    }

    fn today(&self) -> NaiveDate {
        self.now().date_naive()
    }

    fn is_connected(&self) -> bool {
        !self.prefs.accounts.is_empty()
    }

    /// The time the user asked for in place of the one `event` has, still unanswered.
    fn asked_of(&self, event: &Event) -> Option<DateTime<Local>> {
        let start = event.start.moment();
        let asked = self.asked.iter().chain(self.sync.outbox.asked());
        asked
            .into_iter()
            .find(|asked| !event.uid.is_empty() && asked.uid == event.uid && asked.was == start)
            .map(|asked| asked.to.with_timezone(&Local))
    }

    /// Whether `event` is what the pointer drags.
    fn is_dragging(&self, event: &Event) -> bool {
        let drag = self.drag.as_ref().filter(|drag| drag.is_moving());
        drag.is_some_and(|drag| drag.holds(event))
    }

    /// With nothing open over the calendar, what opens next has its whole room again.
    fn settle(&self) {
        if self.card.is_none() && self.form.is_none() {
            self.lifted.take();
        }
    }

    /// Puts away what is open over the calendar. The meetings being moved are not: only the
    /// user drops those (`drop_plan`).
    fn close_over(&mut self) {
        self.card = None;
        self.on_card.take();
        self.lifted.take();
        self.deleting = false;
        self.coloring = None;
        self.zone_picking = None;
        self.form = None;
        self.drag = None;
        self.visit = None;
    }

    /// Meetings are being moved, seen or not.
    fn is_planning(&self) -> bool {
        self.solving.is_some()
    }

    /// Forgets the meetings being moved, and what was written about them.
    fn drop_plan(&mut self) {
        self.solving = None;
        self.aimed = None;
        self.message = None;
        self.writing.clear();
    }

    /// Puts away what is open over the days left behind, but for an event being written.
    fn turn_page(&mut self, cx: &App) {
        let written = self.form.take_if(|form| form.is_started(cx));
        self.close_over();
        self.form = written;
    }

    /// The days the page shows.
    fn days(&self) -> Vec<NaiveDate> {
        let starts = crate::when::week_start();
        match self.prefs.span {
            Span::Day => vec![self.day],
            Span::Week => layout::week(self.day, starts),
            Span::Month => layout::month(self.day, starts, None),
        }
    }
}

impl Nimbra {
    /// Whether the calendar's page is what the window shows.
    pub(super) fn on_calendar(&self) -> bool {
        self.calendar.open
    }

    /// The search field looks for events: on the page, once there is a calendar.
    pub(super) fn searches_calendar(&self) -> bool {
        self.calendar.open && self.calendar.is_connected()
    }

    /// The calendar's row in the sidebar, its key and the command bar.
    pub(super) fn open_calendar(&mut self, cx: &mut Context<Self>) {
        self.leave_sidebar(cx);
        if self.calendar.open {
            return;
        }
        self.menu = None;
        self.calendar.close_over();
        self.calendar.open = true;
        self.calendar.together = true;
        self.calendar.page_hours.show_from_morning();
        self.pending_focus = Some(self.focus.clone());
        self.read_calendars(cx);
        cx.notify();
    }

    /// Back to the mail, where it was.
    pub(super) fn close_calendar(&mut self, cx: &mut Context<Self>) {
        if !self.calendar.open {
            return;
        }
        self.stop_renaming(true, cx);
        self.calendar.open = false;
        self.calendar.message = None;
        self.calendar.close_over();
        self.pending_focus = Some(self.focus.clone());
        cx.notify();
    }

    fn save_calendar_prefs(&self) {
        if !self.is_demo() {
            prefs::save(self.calendar.prefs.clone());
        }
    }

    /// `ALL_SPACES`, or the Space whose calendars show.
    fn calendar_view_id(&self) -> &str {
        if self.calendar.together || !self.spaces_shown() {
            ALL_SPACES
        } else {
            self.settings.active_space_id()
        }
    }

    /// Settings › Calendar: the Space an account's calendars are in.
    pub(super) fn calendar_space_of(&self, account: &str) -> String {
        let mut spaces = self.calendar_spaces();
        spaces.remove(account).unwrap_or_default()
    }

    pub(super) fn set_calendar_space(
        &mut self,
        account: &str,
        space: &str,
        cx: &mut Context<Self>,
    ) {
        let spaces = &mut self.calendar.prefs.spaces;
        spaces.insert(account.to_string(), space.to_string());
        self.save_calendar_prefs();
        self.calendar_view_changed(cx);
    }

    /// Settings › Calendar: how many calendars an account has.
    pub(super) fn calendars_in(&self, account: &str) -> usize {
        let calendars = self.calendar.book.calendars.iter();
        calendars.filter(|c| c.account == account).count()
    }

    /// The Space each calendar account is in: the one picked in Settings, else that of the
    /// mail account with its address, else the first. Empty without Spaces.
    fn calendar_spaces(&self) -> HashMap<String, String> {
        if !self.spaces_shown() {
            return HashMap::new();
        }
        self.calendar
            .prefs
            .accounts
            .iter()
            .map(|account| {
                let picked = self
                    .calendar
                    .prefs
                    .spaces
                    .get(&account.id)
                    .filter(|id| self.settings.spaces.iter().any(|space| space.id == **id))
                    .cloned();
                let space = picked.unwrap_or_else(|| {
                    let mail = self.mail_account_of(&account.email);
                    self.settings
                        .space_of(mail.map_or("", |mail| mail.id.as_str()))
                        .to_string()
                });
                (account.id.clone(), space)
            })
            .collect()
    }

    /// The mail account with this address, whose name signs what the calendar sends.
    fn mail_account_of(&self, email: &str) -> Option<&crate::settings::AccountRef> {
        self.settings.accounts.iter().find(|account| {
            account
                .addresses()
                .iter()
                .any(|address| address.eq_ignore_ascii_case(email))
        })
    }

    /// Runs `with` on the calendar as it is looked at now.
    fn in_calendar_view<T>(&self, with: impl FnOnce(&Book, &View) -> T) -> T {
        let spaces = self.calendar_spaces();
        let view = View {
            prefs: &self.calendar.prefs,
            id: self.calendar_view_id(),
            spaces: &spaces,
        };
        with(&self.calendar.book, &view)
    }

    /// An event the view shows whole, or `None` when its calendar is hidden: only that the
    /// user is busy may be said of it.
    fn calendar_shows(&self, event: &Event) -> bool {
        self.in_calendar_view(|book, view| book.calendar_of(event).is_some_and(|c| view.shows(c)))
    }

    /// The Space switcher on the calendar's page: the Space's calendars (`Some`), or every
    /// Space's. The page stays.
    pub(super) fn filter_calendar(&mut self, space: Option<&str>, cx: &mut Context<Self>) {
        self.calendar.together = space.is_none();
        if let Some(space) = space {
            // The mail goes to that Space too: it is there once the calendar closes.
            self.calendar.open = false;
            self.switch_space(space, cx);
            self.calendar.open = true;
        }
        self.calendar_view_changed(cx);
    }

    /// Other calendars show now. What was open may be of one that is hidden: it is put away,
    /// as nothing is done to an event that is not on screen.
    pub(super) fn calendar_view_changed(&mut self, cx: &mut Context<Self>) {
        self.stop_renaming(true, cx);
        self.calendar.turn_page(cx);
        self.put_away_form_out_of_view(cx);
        self.calendar_search_typed(cx);
        cx.notify();
    }

    /// The page shows every Space's calendars at once.
    pub(super) fn calendar_together(&self) -> bool {
        self.calendar.open && self.calendar.together
    }

    /// The next Space's calendars (`by` 1) or the ones before (-1), every Space at once
    /// coming between the last and the first.
    pub(super) fn step_calendar_space(&mut self, by: isize, cx: &mut Context<Self>) {
        let spaces = &self.settings.spaces;
        let count = spaces.len() as isize;
        let at = if self.calendar.together {
            count
        } else {
            let now = self.settings.active_space_id();
            spaces.iter().position(|s| s.id == now).unwrap_or(0) as isize
        };
        let next = (at + by).rem_euclid(count + 1) as usize;
        let space = spaces.get(next).map(|space| space.id.clone());
        self.filter_calendar(space.as_deref(), cx);
    }

    /// Invitations waiting for an answer: the count on the calendar's row.
    pub(super) fn calendar_waiting(&self) -> usize {
        let now = self.calendar.now();
        self.in_calendar_view(|book, view| book.to_answer(view, now))
    }

    /// A backup's calendars: its accounts beside those connected here, to sign in to again,
    /// and what it chose about them.
    pub(super) fn import_calendar_prefs(&mut self, kept: CalendarPrefs, cx: &mut Context<Self>) {
        if self.is_demo() {
            return;
        }
        self.calendar.close_over();
        self.calendar.prefs = kept.restored_over(&self.calendar.prefs);
        self.save_calendar_prefs();
        self.read_calendars(cx);
        cx.notify();
    }

    pub(super) fn calendar_prefs(&self) -> &CalendarPrefs {
        &self.calendar.prefs
    }

    /// Shows `day` on the page, and reads what is around it.
    fn show_day(&mut self, day: NaiveDate, cx: &mut Context<Self>) {
        self.calendar.day = day;
        self.calendar.side_month = None;
        self.calendar.card = None;
        self.read_calendars(cx);
        cx.notify();
    }

    fn set_calendar_span(&mut self, span: Span, cx: &mut Context<Self>) {
        self.calendar.prefs.span = span;
        self.save_calendar_prefs();
        self.calendar.card = None;
        self.read_calendars(cx);
        cx.notify();
    }

    /// The day, week or month before (-1) or after (1).
    fn step_calendar(&mut self, by: i32, cx: &mut Context<Self>) {
        self.calendar.turn_page(cx);
        let day = self.calendar.day;
        let day = match self.calendar.prefs.span {
            Span::Day => days_away(day, by.into()),
            Span::Week => days_away(day, i64::from(by) * 7),
            Span::Month => layout::months_away(layout::first_of_month(day), by),
        };
        self.show_day(day, cx);
    }

    pub(super) fn toggle_calendar_shown(
        &mut self,
        account: &str,
        id: &str,
        cx: &mut Context<Self>,
    ) {
        let view = self.calendar_view_id().to_string();
        let calendars = &self.calendar.book.calendars;
        let Some(calendar) = calendars
            .iter()
            .find(|calendar| calendar.id == id && calendar.account == account)
        else {
            return;
        };
        let on = !self.calendar.prefs.shows(&view, calendar);
        self.calendar.prefs.show(&view, calendar, on);
        self.save_calendar_prefs();
        self.calendar_view_changed(cx);
    }
}
