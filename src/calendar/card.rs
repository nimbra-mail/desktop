//! An event's card, beside it on the calendar: what it is, who comes, the user's answer, and
//! what they can do to it.

use nimbra_core::calendar::{Answer, Guest, Times, When, last_day, midnight};

use super::changes::Change;
use super::grid::{Where, times_said, title_of};
use super::sync::Done;
use super::*;
use crate::theme::readable_text_on;
use crate::ui::button_wrapping;
use crate::when;

/// The card's width, and the form's and the request's, which hold fields.
pub const WIDTH: f32 = 348.;
pub const WIDE: f32 = 420.;
/// The gap between an event and what opens beside it, and around it in the window.
pub const GAP: f32 = 8.;
/// Where the form is when it stays away from its event: from the top of the page, and from its
/// edge.
pub const APART_TOP: f32 = 58.;
pub const APART: f32 = 14.;
/// The people a card names; the rest are counted.
const NAMED: usize = 8;
/// A meeting this close says how long until it starts.
const SOON: i64 = 60;

/// Where something opens from an event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Left,
    Right,
    /// Over the event's own end: a day alone leaves no room beside it.
    Over,
}

/// The side of the page the form is on while it leaves the hours of its guests in sight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Apart {
    Left,
    Right,
}

/// The side with room for the form beside `column`, of `columns` in a page `room` wide whose
/// hours' names take `gutter`.
fn apart(column: usize, columns: usize, room: f32, gutter: f32) -> Option<Apart> {
    let lane = (room - gutter) / columns as f32;
    let left = gutter + column as f32 * lane;
    let form = APART + WIDE + GAP;
    if left + lane <= room - form {
        Some(Apart::Right)
    } else if left >= form {
        Some(Apart::Left)
    } else {
        None
    }
}

fn side_of(place: Where, column: usize, columns: usize) -> Side {
    match place {
        Where::Panel => Side::Left,
        Where::Page if columns == 1 => Side::Over,
        Where::Page if column * 2 >= columns => Side::Left,
        Where::Page => Side::Right,
    }
}

impl Nimbra {
    /// What opens over the calendar: a card with the window's own edge and shadow, `width`
    /// wide, scrolling when the window is too short for it.
    pub(super) fn sheet_over(
        &self,
        t: &Theme,
        width: f32,
        content: impl IntoElement,
        cx: &App,
    ) -> Stateful<Div> {
        let around = 2. * GAP + self.notices_under(cx);
        let tallest = self
            .frame
            .map_or(600., |frame| from_screen(frame.size.height) - around);
        div()
            .id("calendar-sheet")
            .debug_selector(|| "calendar-sheet".into())
            .occlude()
            .flex()
            .flex_col()
            .w(dp(width))
            .max_h(dp(tallest))
            .overflow_y_scroll()
            .rounded(dp(12.))
            .bg(t.raised)
            .border_1()
            .border_color(t.border_strong)
            .shadow(vec![shadow(t.shadow, 18., 44., -12.)])
            .text_color(t.text)
            .text_size(dp(13.))
            .line_height(dp(18.))
            .font_weight(FontWeight::NORMAL)
            .child(content)
    }

    /// How far up the notices at the bottom of the window reach, or did since what is open
    /// over the calendar opened: they would hide its buttons.
    fn notices_under(&self, cx: &App) -> f32 {
        let lifted = &self.calendar.lifted;
        lifted.set(lifted.get().max(self.notices_reach(cx)));
        lifted.get()
    }

    /// `sheet` with the room of the notices under it, for the window's edge to push it over
    /// them: a margin counts only once something is past that edge.
    pub(super) fn over_notices(&self, sheet: impl IntoElement, cx: &App) -> Div {
        div().pb(dp(self.notices_under(cx))).child(sheet)
    }

    /// Puts `sheet` beside the event it is a child of, whole in the window.
    fn beside(
        &self,
        (place, column): (Where, usize),
        sheet: impl IntoElement,
        cx: &App,
    ) -> AnyElement {
        let columns = match place {
            Where::Panel => 1,
            Where::Page => self.calendar.days().len().min(7),
        };
        let side = side_of(place, column, columns);
        let (anchor, away) = match side {
            Side::Right => (gpui::Anchor::TopLeft, GAP),
            Side::Left => (gpui::Anchor::TopRight, -GAP),
            Side::Over => (gpui::Anchor::TopRight, -2. * GAP),
        };
        div()
            .absolute()
            .top_0()
            .map(|d| match side {
                Side::Left => d.left_0(),
                Side::Right | Side::Over => d.right_0(),
            })
            .child(
                gpui::deferred(
                    gpui::anchored()
                        .anchor(anchor)
                        .offset(gpui::point(crate::ui::to_screen(away), px(0.)))
                        .snap_to_window_with_margin(crate::ui::to_screen(GAP))
                        .child(self.over_notices(sheet, cx)),
                )
                .with_priority(1),
            )
            .into_any_element()
    }

    /// What is open beside this event: its card.
    pub(super) fn popover_of(
        &self,
        t: &Theme,
        key: &EventKey,
        place: Where,
        column: usize,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let event = self.open_event().filter(|event| key.is(event))?;
        let scroll = {
            let mut card = self.calendar.on_card.borrow_mut();
            card.show(key);
            card.scroll.clone()
        };
        self.calendar.card_stops.begin(&format!("{key:?}"), &scroll);
        let card = self.event_details(t, event, cx);
        let sheet = self.sheet_over(t, WIDTH, card, cx).track_scroll(&scroll);
        Some(self.beside((place, column), self.noting_place(sheet).relative(), cx))
    }

    /// The side of the week the form of an event with guests is on. `None` where it opens
    /// beside its event as any other.
    pub(super) fn form_apart(&self) -> Option<Apart> {
        let form = self.calendar.form.as_ref()?;
        if form.place != Where::Page
            || self.calendar.prefs.span == Span::Month
            || !form.has_guests()
        {
            return None;
        }
        let start = form.times()?.0.date_naive();
        let days = self.calendar.days();
        let column = days.iter().position(|day| *day == start)?;
        apart(column, days.len(), self.calendar_room(), self.page_gutter())
    }

    /// How tall the form may be there. Over a notice it goes up instead, as far as it has to.
    pub(super) fn tallest_apart(&self, cx: &App) -> f32 {
        let around = match self.notices_under(cx) {
            0. => APART_TOP + APART,
            reach => 2. * GAP + reach,
        };
        self.frame
            .map_or(600., |frame| from_screen(frame.size.height) - around)
    }

    /// Whether a time is drawn on the days shown, and not under the form.
    pub(super) fn is_in_sight(&self, (start, _): super::book::Stretch) -> bool {
        let Some(form) = &self.calendar.form else {
            return false;
        };
        if form.place == Where::Page && self.calendar.prefs.span == Span::Month {
            return false;
        }
        let days = self.days_in(form.place);
        let Some(column) = days.iter().position(|day| *day == start.date_naive()) else {
            return false;
        };
        let room = self.calendar_room();
        let gutter = self.page_gutter();
        let lane = (room - gutter) / days.len() as f32;
        let middle = gutter + (column as f32 + 0.5) * lane;
        match self.form_apart() {
            Some(Apart::Right) => middle < room - APART - WIDE,
            Some(Apart::Left) => middle > APART + WIDE,
            None => true,
        }
    }

    /// The form, beside the event being written.
    pub(super) fn form_popover(
        &self,
        t: &Theme,
        column: usize,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let form = self.event_form(t, cx);
        self.beside(
            (Where::Page, column),
            self.sheet_over(t, WIDE, form, cx),
            cx,
        )
    }

    /// Opens an event's card, or puts it away.
    pub(super) fn toggle_event_card(&mut self, key: EventKey, cx: &mut Context<Self>) {
        if self
            .calendar
            .form
            .as_ref()
            .is_some_and(|form| form.is_started(cx))
        {
            return;
        }
        let open = self.calendar.card.as_ref() == Some(&key);
        self.calendar.close_over();
        self.calendar.card = (!open).then_some(key);
        self.pending_focus = Some(self.focus.clone());
        cx.notify();
    }

    /// J and K: the card of the next event shown, or the one before; the first to come when
    /// none is open.
    pub(super) fn step_event(&mut self, by: isize, cx: &mut Context<Self>) {
        let events = self.shown_events(&self.calendar.days());
        if events.is_empty() || self.calendar.form.is_some() {
            return;
        }
        let open = self
            .calendar
            .card
            .as_ref()
            .and_then(|key| events.iter().position(|event| key.is(event)));
        let now = self.calendar.now();
        let at = match open {
            Some(at) => at.saturating_add_signed(by).min(events.len() - 1),
            None => events
                .iter()
                .position(|event| event.end.moment() > now && !layout::is_long(event))
                .unwrap_or(0),
        };
        let event = &events[at];
        self.calendar.card = Some(EventKey::of(event));
        self.calendar.deleting = false;
        self.reveal_on_page(event.start.moment(), event.end.moment());
        cx.notify();
    }

    /// Scrolls the page's hours to a time, when it is not in view already.
    pub(super) fn reveal_on_page(&self, start: DateTime<Local>, end: DateTime<Local>) {
        if let Some((from, to)) = layout::minutes_in(start.date_naive(), start, end) {
            self.calendar.page_hours.reveal(from, to, page::HOUR);
        }
    }

    /// The event whose card is open, while the view and the days shown have it: nothing is
    /// done to one that is not on screen.
    pub(super) fn open_event(&self) -> Option<&Event> {
        let event = self.calendar.book.find(self.calendar.card.as_ref()?)?;
        let (from, to) = self.days_shown()?;
        (event.within(from, to) && self.calendar_shows(event)).then_some(event)
    }

    /// From when to when the calendar is looked at: the page's days, else the panel's.
    fn days_shown(&self) -> Option<(DateTime<Local>, DateTime<Local>)> {
        let days = self.days_in(self.shown_place());
        let (first, last) = (days.first()?, days.last()?);
        Some((midnight(*first), midnight(days_away(*last, 1))))
    }

    /// Someone else's meeting the user was asked to come to, not over yet.
    fn is_invitation(&self, event: &Event) -> bool {
        let calendar = self.calendar.book.calendar_of(event);
        event.answer.is_some()
            && !event.mine
            && event.end.moment() > self.calendar.now()
            && calendar.is_some_and(|calendar| calendar.own)
    }

    /// Whether the user can say here if they come.
    pub(super) fn is_answerable(&self, event: &Event) -> bool {
        let calendar = self.calendar.book.calendar_of(event);
        self.is_invitation(event) && calendar.is_some_and(|calendar| calendar.answers)
    }

    /// Which times of a repeating meeting an answer given on the calendar is for: all of
    /// them until one of them has an answer, then the one it is given on.
    pub(super) fn times_to_answer(&self, event: &Event) -> Times {
        if self.calendar.book.is_series_waiting(event) {
            Times::All
        } else {
            Times::This
        }
    }

    /// An event on its way to another calendar: until it has an id there, nothing can be done
    /// to it. To a new one something can: it goes with it, or follows it. Nor to a time of a
    /// series being changed, which can have another id and another place in it once that is done.
    pub(super) fn is_calendar_event_leaving(&self, event: &Event) -> bool {
        let outbox = &self.calendar.sync.outbox;
        (changes::is_not_made_yet(event) && !outbox.takes_changes(&event.id))
            || outbox
                .changes()
                .any(|change| change.changes_series_of(event))
    }

    /// Whether its times can be changed here.
    pub(super) fn is_editable(&self, event: &Event) -> bool {
        self.calendar
            .book
            .calendar_of(event)
            .is_some_and(|calendar| event.editable(calendar))
            && !self.is_calendar_event_leaving(event)
    }

    pub(super) fn answer_event(
        &mut self,
        event: &Event,
        answer: Answer,
        times: Times,
        cx: &mut Context<Self>,
    ) {
        if event.answer == Some(answer) || !self.is_answerable(event) {
            return;
        }
        let name = event.organizer.as_ref().map(solve::first_name);
        let label = match (answer, name) {
            (Answer::Yes, Some(name)) => t!("calendar-said-yes", name = name),
            (Answer::Maybe, Some(name)) => t!("calendar-said-maybe", name = name),
            (Answer::No, Some(name)) => t!("calendar-said-no", name = name),
            _ => t!("calendar-answered"),
        };
        let label = match said_times(event, times) {
            Some(which) => format!("{label} · {which}").into(),
            None => label,
        };
        let done = Done {
            label,
            changes: vec![Change::Answer {
                event: Box::new(event.clone()),
                answer,
                times,
            }],
            ..Done::default()
        };
        self.change_calendar(done, cx);
        if answer == Answer::No {
            self.calendar.card = None;
        }
        cx.notify();
    }

    /// Y, M and N on the open card.
    pub(super) fn answer_open_event(&mut self, answer: Answer, cx: &mut Context<Self>) -> bool {
        let Some(event) = self.open_event().cloned() else {
            return false;
        };
        let can = self.is_answerable(&event);
        if can {
            let times = self.times_to_answer(&event);
            self.answer_event(&event, answer, times, cx);
        }
        can
    }

    /// Deletes the open event; one that repeats asks which of its times first, and one with
    /// guests says they are told.
    pub(super) fn delete_open_event(&mut self, times: Option<Times>, cx: &mut Context<Self>) {
        let Some(event) = self.open_event().cloned() else {
            return;
        };
        if !self.is_editable(&event) {
            return;
        }
        if times.is_none() && (event.series.is_some() || !event.guests.is_empty()) {
            self.calendar.deleting = !self.calendar.deleting;
            cx.notify();
            return;
        }
        self.calendar.close_over();
        self.delete_event(event, times.unwrap_or(Times::This), cx);
    }

    /// Deletes these `times` of `event`, which the user said yes to.
    pub(super) fn delete_event(&mut self, event: Event, times: Times, cx: &mut Context<Self>) {
        let title = title_of(&event);
        let done = Done {
            label: t!("calendar-deleted", title = title.as_ref()),
            changes: vec![Change::Delete {
                event: Box::new(event),
                times,
            }],
            ..Done::default()
        };
        self.change_calendar(done, cx);
    }

    /// Where an invitation is answered when it cannot be here: its page at the provider.
    pub(super) fn answer_elsewhere(
        &self,
        t: &Theme,
        event: &Event,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        if !self.is_invitation(event) || self.is_answerable(event) {
            return None;
        }
        let page = event.page.clone()?;
        let service = self.service_of(event)?;
        let label = t!("calendar-answer-at", service = service.name());
        Some(
            button(t, ButtonKind::Secondary, &label, None)
                .id("calendar-answer-at")
                .reader_stop(self.key_stop("calendar-answer-at", cx), 9., t.violet)
                .a11y_button(label)
                .press_soft()
                .child(icon("external", 13., t.text2))
                .on_click(move |_, _, cx| {
                    cx.stop_propagation();
                    cx.open_url(&page)
                }),
        )
    }

    /// Yes, Maybe and No, the one said marked. `keys`: their keys work, and show unless the
    /// row is `tight`.
    pub(super) fn answer_buttons(
        &self,
        t: &Theme,
        event: &Event,
        times: Times,
        keys: bool,
        tight: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let said = event.answer;
        let answers = [
            (Answer::Yes, t!("calendar-yes"), "Y"),
            (Answer::Maybe, t!("calendar-maybe"), "M"),
            (Answer::No, t!("calendar-no"), "N"),
        ];
        div()
            .id("calendar-answers")
            .role(gpui::Role::RadioGroup)
            .aria_label(t!("calendar-going"))
            .flex()
            .flex_wrap()
            .gap(dp(6.))
            .children(
                answers
                    .into_iter()
                    .enumerate()
                    .map(|(i, (answer, label, key))| {
                        let on = said == Some(answer);
                        let event = event.clone();
                        let works = keys
                            && (self.on_calendar()
                                || crate::shortcuts::is_free_in_mail(&key.to_lowercase()));
                        let hint = (works && !on && !tight).then_some(key);
                        button(t, ButtonKind::Secondary, &label, hint)
                            .id(("calendar-answer", i))
                            .debug_selector(move || format!("calendar-answer-{i}"))
                            .when(tight, |d| d.px(dp(10.)))
                            .reader_stop(self.key_stop(("calendar-answer", i), cx), 9., t.violet)
                            .role(gpui::Role::RadioButton)
                            .aria_label(label)
                            .when(works, |d| d.aria_keyshortcuts(key))
                            .aria_toggled(if on {
                                gpui::Toggled::True
                            } else {
                                gpui::Toggled::False
                            })
                            .press_soft()
                            .when(on, |d| {
                                d.bg(crate::theme::mixed(t.surface, t.violet, 0.16))
                                    .border_color(t.violet)
                                    .child(icon("check", 14., t.accent_text))
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                this.answer_event(&event, answer, times, cx)
                            }))
                    }),
            )
    }

    /// What is already at an event's time, that it would clash with: one that nobody was asked
    /// to move first.
    pub(super) fn clash_with(&self, event: &Event) -> Option<&Event> {
        if event.free {
            return None;
        }
        let book = &self.calendar.book;
        book.clashes(Some(event), event.start, event.end)
            .into_iter()
            .min_by_key(|met| self.calendar.asked_of(met).is_some())
    }

    /// Whether the user is free at an event's time, and what is there when they are not. What
    /// this view hides is only said to take their time. Nothing is said of a time whose day
    /// is not read yet, nor of an event that takes none.
    pub(super) fn availability(&self, t: &Theme, event: &Event) -> Option<Div> {
        if event.free {
            return None;
        }
        let met = self.clash_with(event);
        let time = (event.start.moment(), event.end.moment());
        if met.is_none() && !self.knows_calendar_between(time) {
            return None;
        }
        let (dot, words, under) = match met {
            None => (t.mint, t!("calendar-free-then"), None),
            Some(met) => {
                let mut under = when_met(met, event.start);
                if self.calendar_shows(met) {
                    if let Some(calendar) = self.calendar.book.calendar_of(met) {
                        under =
                            format!("{under} · {}", self.calendar.prefs.calendar_name(calendar));
                    }
                    if let Some(to) = self.calendar.asked_of(met) {
                        let time = when::local(to, when::WEEKDAY_TIME);
                        under = t!("calendar-asked-to-move", time = time).to_string();
                    }
                }
                (t.amber, self.met_said(met), Some(under))
            }
        };
        Some(
            div()
                .flex()
                .flex_col()
                .gap(dp(2.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(dp(8.))
                        .child(div().flex_none().size(dp(7.)).rounded_full().bg(dot))
                        .child(
                            div()
                                .min_w(dp(0.))
                                .font_weight(FontWeight::MEDIUM)
                                .child(words),
                        ),
                )
                .children(under.map(|under| meta(under, t.text2).pl(dp(15.)))),
        )
    }

    /// "Conflict with Pricing review", or that the user is busy when the view hides it.
    pub(super) fn met_said(&self, met: &Event) -> SharedString {
        if self.calendar_shows(met) {
            let title = title_of(met);
            t!("calendar-conflict", title = title.as_ref())
        } else {
            t!("calendar-busy-then")
        }
    }

    /// The way out of a clash, while the invitation is not answered: saying yes to these
    /// `times` of it and moving the meeting it falls on, or asking for another time for it.
    pub(super) fn way_out(
        &self,
        t: &Theme,
        event: &Event,
        times: Times,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        let way = self.way_out_of(event, times)?;
        let has_key = self.calendar.open && self.calendar.card.is_some();
        Some(self.way_out_button(t, way, has_key, cx))
    }

    /// The button of a way out, with Return beside it when that takes it.
    pub(super) fn way_out_button(
        &self,
        t: &Theme,
        (keep, moving, label): (Option<solve::Kept>, EventKey, SharedString),
        has_key: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        // Which one it moves is said right over it.
        let is_yes = matches!(keep, Some((_, solve::Gets::Yes(_))));
        let words = if is_yes {
            t!("calendar-yes-and-move-other")
        } else {
            label.clone()
        };
        button_wrapping(t, ButtonKind::Secondary, &words, has_key.then_some("↵"))
            .id("calendar-solve")
            .debug_selector(|| "calendar-solve".into())
            .reader_stop(self.key_stop("calendar-solve", cx), 9., t.violet)
            .a11y_button(label)
            .press_soft()
            .on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.solve(keep.clone(), moving.clone(), cx)
            }))
    }

    /// Return on the open card, or on a meeting put on top of another: the way out it offers.
    pub(super) fn solve_open_event(&mut self, cx: &mut Context<Self>) {
        let card = &self.calendar.card;
        let way = match self.calendar.solving.as_ref().filter(|_| card.is_none()) {
            Some(solving) => self.way_out_of_placed(solving),
            None => self
                .open_event()
                .and_then(|event| self.way_out_of(event, self.times_to_answer(event))),
        };
        if let Some((keep, moving, _)) = way {
            self.solve(keep, moving, cx);
        }
    }

    /// In place of the way out of an invitation that meets something else: nobody can be
    /// asked for another time.
    pub(super) fn no_way_out(&self, t: &Theme, event: &Event) -> Option<Div> {
        let waits = event.answer == Some(Answer::Waiting) && self.is_invitation(event);
        let is_stuck = waits
            && self.clash_with(event).is_some()
            && self
                .way_out_of(event, self.times_to_answer(event))
                .is_none();
        let why = self.nobody_to_ask(event).filter(|_| is_stuck)?;
        Some(meta(why, t.text2).debug_selector(|| "calendar-nobody-to-ask".into()))
    }

    /// What `way_out` does: the invitation kept (if it is) with the times of it that get a
    /// yes, the meeting to move, and the words of the button.
    fn way_out_of(
        &self,
        event: &Event,
        times: Times,
    ) -> Option<(Option<solve::Kept>, EventKey, SharedString)> {
        if event.answer != Some(Answer::Waiting) || !self.is_invitation(event) {
            return None;
        }
        let met = self.clash_with(event)?;
        if self.calendar.asked_of(met).is_some() {
            return None;
        }
        let movable = self.calendar_shows(met) && self.can_move(met);
        if movable && self.is_answerable(event) {
            let title = title_of(met);
            let label = if self.is_editable(met) {
                t!("calendar-say-yes-and-move", title = title.as_ref())
            } else {
                t!("calendar-say-yes-and-ask", title = title.as_ref())
            };
            let keep = (EventKey::of(event), solve::Gets::Yes(times));
            return Some((Some(keep), EventKey::of(met), label));
        }
        if !self.can_move(event) {
            return None;
        }
        let name = event.to_ask().map(solve::first_name)?;
        let label = t!("calendar-suggest-another-time", name = name);
        Some((None, EventKey::of(event), label))
    }

    fn event_details(&self, t: &Theme, event: &Event, cx: &mut Context<Self>) -> Stateful<Div> {
        let calendar = self.calendar.book.calendar_of(event);
        let now = self.calendar.now();
        let past = event.end.moment() <= now;
        let minutes = (event.start.moment() - now).num_minutes();
        let soon = !event.start.is_day() && (0..=SOON).contains(&minutes);
        let editable = self.is_editable(event);
        let remindable = self.is_only_remindable(event);
        let title = title_of(event);
        let answerable = self.is_answerable(event);
        // The page's keys are the mail's own in the panel.
        let key = |key: &'static str| if self.calendar.open { key } else { "" };
        let close = icon_button(t, "x")
            .id("calendar-card-close")
            .role(gpui::Role::Button)
            .labelled_tip(t.dark, t!("calendar-close"), "Esc")
            .press(t)
            .on_click(cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                if !this.leave_found_event(cx) {
                    this.calendar.close_over();
                }
                cx.notify();
            }));
        let head = div()
            .flex()
            .items_start()
            .gap(dp(10.))
            .child(self.color_square(t, event, key("⇧C"), cx))
            .child(
                div()
                    .flex_1()
                    .min_w(dp(0.))
                    .child(
                        div()
                            .text_size(dp(15.))
                            .line_height(dp(20.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(title.clone()),
                    )
                    .child(meta(when_said(event), t.text2).mt(dp(2.))),
            )
            .child(
                div()
                    .flex()
                    .flex_none()
                    .mt(dp(-5.))
                    .mr(dp(-6.))
                    .when(editable, |d| {
                        d.child(
                            icon_button(t, "pencil")
                                .id("calendar-edit")
                                .role(gpui::Role::Button)
                                .labelled_tip(t.dark, t!("calendar-edit"), key("E"))
                                .press(t)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    cx.stop_propagation();
                                    this.edit_open_event(cx)
                                })),
                        )
                    })
                    .when(remindable, |d| {
                        d.child(
                            icon_button(t, "bell")
                                .id("calendar-edit")
                                .role(gpui::Role::Button)
                                .labelled_tip(t.dark, t!("calendar-edit-reminder"), key("E"))
                                .press(t)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    cx.stop_propagation();
                                    this.edit_open_event(cx)
                                })),
                        )
                    })
                    .child(
                        icon_button(t, "copy")
                            .id("calendar-duplicate")
                            .role(gpui::Role::Button)
                            .labelled_tip(t.dark, t!("calendar-duplicate"), key("⇧D"))
                            .press(t)
                            .on_click(cx.listener(|this, _, _, cx| {
                                cx.stop_propagation();
                                this.duplicate_open_event(cx)
                            })),
                    )
                    .when(editable, |d| {
                        d.child(
                            icon_button(t, "trash")
                                .id("calendar-delete")
                                .role(gpui::Role::Button)
                                .labelled_tip(t.dark, t!("calendar-delete"), key("⌫"))
                                .press(t)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    cx.stop_propagation();
                                    this.delete_open_event(None, cx)
                                })),
                        )
                    })
                    .child(close),
            );
        let fact = |glyph: &str, content: AnyElement| {
            div()
                .flex()
                .items_start()
                .gap(dp(10.))
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .justify_center()
                        .w(dp(12.))
                        .pt(dp(2.))
                        .child(icon(glyph, 14., t.text3)),
                )
                .child(div().flex_1().min_w(dp(0.)).child(content))
        };
        let words = |text: String| div().child(text).into_any_element();
        let join = event.join.clone().filter(|_| !past).map(|link| {
            let kind = if soon {
                ButtonKind::Primary
            } else {
                ButtonKind::Secondary
            };
            div()
                .flex()
                .items_center()
                .gap(dp(10.))
                .pl(dp(22.))
                .child(
                    button(t, kind, &t!("reading-event-join"), None)
                        .id("calendar-join")
                        .a11y_button(t!("reading-event-join"))
                        .aria_description(link.clone())
                        .tooltip(tip(t.dark, link.clone(), ""))
                        .press_soft()
                        .on_click(move |_, _, cx| {
                            cx.stop_propagation();
                            cx.open_url(&link)
                        }),
                )
                .when(soon, |d| {
                    d.child(meta(t!("calendar-starts-in", n = minutes), t.text2))
                })
        });
        let account = self
            .calendar
            .prefs
            .accounts
            .iter()
            .find(|account| account.id == event.account);
        let of_calendar = calendar.map(|calendar| {
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(dp(6.))
                .child(self.calendar.prefs.calendar_name(calendar).to_string())
                .children(account.map(|account| self.account_named(t, account, calendar)))
                .into_any_element()
        });
        let asked = self.calendar.asked_of(event).map(|to| {
            let time = when::local(to, when::WEEKDAY_TIME);
            words(t!("calendar-asked-to-move", time = time).to_string())
        });
        let waiting = event.answer == Some(Answer::Waiting);
        let body = div()
            .flex()
            .flex_col()
            .gap(dp(10.))
            .p(dp(16.))
            .child(head)
            .children(join)
            .children(
                (waiting && self.is_invitation(event))
                    .then(|| self.availability(t, event))
                    .flatten()
                    .map(|words| words.pl(dp(22.))),
            )
            .children(of_calendar.map(|content| fact("calendar", content)))
            .children(asked.map(|content| fact("clock", content)))
            .when(!event.place.is_empty(), |d| {
                d.child(fact("map-pin", self.card_place(t, &event.place, cx)))
            })
            .children(
                self.card_notes(t, &event.notes, cx)
                    .map(|notes| fact("pencil", notes)),
            )
            .children(
                event
                    .reminder
                    .map(|minutes| match event.start.is_day() {
                        true => remind::said(Some(minutes), true).to_string(),
                        false => reminder_said(minutes),
                    })
                    .map(|said| fact("bell", words(said))),
            )
            .children(self.people_of(t, event).map(|people| fact("users", people)))
            .children(
                self.way_out(t, event, self.times_to_answer(event), cx)
                    .map(|button| div().flex().pl(dp(22.)).child(button)),
            )
            .children(self.no_way_out(t, event).map(|why| why.pl(dp(22.))));
        div()
            .id("calendar-card")
            .role(gpui::Role::Dialog)
            .aria_label(title)
            .child(body)
            .when(self.calendar.deleting, |d| {
                d.child(self.before_deleting(t, event, cx))
            })
            .when(answerable && !self.calendar.deleting, |d| {
                let times = self.times_to_answer(event);
                let which = said_times(event, times);
                d.child(
                    foot(t)
                        .child(
                            div()
                                .flex_1()
                                .child(meta(t!("calendar-going"), t.text2))
                                .children(which.map(|which| meta(which, t.text2))),
                        )
                        .child(self.answer_buttons(t, event, times, true, false, cx)),
                )
            })
            .when(!self.calendar.deleting, |d| {
                d.children(self.answer_elsewhere(t, event, cx).map(|button| {
                    let said = match event.answer {
                        Some(Answer::Yes) => t!("calendar-yes"),
                        Some(Answer::Maybe) => t!("calendar-maybe"),
                        Some(Answer::No) => t!("calendar-no"),
                        Some(Answer::Waiting) | None => t!("calendar-not-answered"),
                    };
                    let going = format!("{} {said}", t!("calendar-going"));
                    foot(t).child(meta(going, t.text2).flex_1()).child(button)
                }))
            })
    }

    /// What deleting an event does, before it is: its guests are told, and of one that
    /// repeats, which times go.
    fn before_deleting(&self, t: &Theme, event: &Event, cx: &mut Context<Self>) -> Div {
        if self.is_choosing_times() {
            return foot(t).child(self.times_to_delete(t, event, cx).flex_1());
        }
        let guests = match event.guests.as_slice() {
            [] => None,
            _ if !self.calendar.book.tells_guests(event) => Some(t!("calendar-guests-not-told")),
            [one] => Some(t!(
                "calendar-gets-cancellation",
                name = solve::first_name(one)
            )),
            many => Some(t!("calendar-get-cancellations", n = many.len())),
        };
        let label = t!("calendar-delete");
        let said = match &guests {
            Some(guests) => format!("{label}. {guests}").into(),
            None => label.clone(),
        };
        foot(t)
            .child(
                div()
                    .flex_1()
                    .min_w(dp(if guests.is_some() { 160. } else { 64. }))
                    .children(guests.map(|guests| meta(guests, t.text2))),
            )
            .child(
                button(
                    t,
                    ButtonKind::Secondary,
                    &label,
                    self.calendar.open.then_some("↵"),
                )
                .id("delete-it")
                .flex_none()
                .ml_auto()
                .a11y_button(said)
                .press_soft()
                .on_click(cx.listener(|this, _, _, cx| {
                    cx.stop_propagation();
                    this.delete_open_event(Some(Times::This), cx)
                })),
            )
    }

    /// Who comes, with what each said. Of an invitation to the user alone, whose it is.
    fn people_of(&self, t: &Theme, event: &Event) -> Option<AnyElement> {
        let organizer = event.organizer.as_ref();
        let is_alone = event.guests.is_empty();
        if is_alone && (organizer.is_none() || event.answer.is_none()) {
            return None;
        }
        // A calendar can be the organizer, and is nobody who comes.
        let host = organizer.filter(|who| !who.is_calendar());
        let is_organizer =
            |guest: &Guest| organizer.is_some_and(|o| o.email.eq_ignore_ascii_case(&guest.email));
        let mut guests: Vec<&Guest> = event.guests.iter().filter(|g| !is_organizer(g)).collect();
        guests.sort_by_key(|guest| guest.optional);
        let others = guests.len() + usize::from(host.is_some());
        let yes =
            guests.iter().filter(|g| g.answer == Answer::Yes).count() + usize::from(host.is_some());
        let waiting = guests
            .iter()
            .filter(|g| g.answer == Answer::Waiting)
            .count();
        let row = |guest: &Guest, said: SharedString, ink: Hsla| {
            let name = form::name_of(guest);
            div()
                .flex()
                .items_center()
                .gap(dp(8.))
                .h(dp(26.))
                .child(self.guest_face(guest, 20.))
                .child(div().flex_1().min_w(dp(0.)).truncate().child(name))
                .child(meta(said, readable_text_on(ink, t.raised, t.dark)).flex_none())
        };
        let answered = |guest: &Guest| match guest.answer {
            Answer::Yes => (t!("calendar-yes"), t.mint),
            Answer::Maybe => (t!("calendar-maybe"), t.text2),
            Answer::No => (t!("calendar-no"), t.rose),
            Answer::Waiting => (t!("calendar-waiting"), t.text3),
        };
        let left = guests.len().saturating_sub(NAMED);
        let mut count = t!("calendar-people", n = others).to_string();
        for (n, said) in [
            (yes, t!("calendar-count-yes", n = yes)),
            (waiting, t!("calendar-count-waiting", n = waiting)),
        ] {
            if n > 0 {
                count = format!("{count} · {said}");
            }
        }
        Some(
            div()
                .flex()
                .flex_col()
                .children((!is_alone).then(|| {
                    div()
                        .debug_selector(|| "calendar-people".into())
                        .mb(dp(4.))
                        .child(count)
                }))
                .children(organizer.map(|who| {
                    row(who, t!("calendar-organizer"), t.text2)
                        .debug_selector(|| "calendar-organizer".into())
                }))
                .children(guests.iter().take(NAMED).enumerate().map(|(i, guest)| {
                    let (said, ink) = answered(guest);
                    let is_first = guest.optional && (i == 0 || !guests[i - 1].optional);
                    let head = meta(t!("calendar-optional"), t.text2).pt(dp(6.)).pb(dp(2.));
                    div()
                        .children(is_first.then_some(head))
                        .child(row(guest, said, ink))
                }))
                .when(left > 0, |d| {
                    d.child(meta(t!("calendar-more", n = left), t.text2).mt(dp(4.)))
                })
                .into_any_element(),
        )
    }

    pub(super) fn guest_face(&self, guest: &Guest, size: f32) -> AnyElement {
        let label = if guest.name.is_empty() {
            &guest.email
        } else {
            &guest.name
        };
        avatar(
            crate::data::tone_of(&guest.email, label),
            &crate::data::initials(label),
            size,
        )
        .into_any_element()
    }
}

/// The strip at the bottom of a card, for what is decided there.
fn foot(t: &Theme) -> Div {
    div()
        .flex()
        .items_center()
        .flex_wrap()
        .gap(dp(8.))
        .px(dp(16.))
        .py(dp(10.))
        .border_t_1()
        .border_color(t.border)
}

/// Which times of a repeating meeting an answer is for. Nothing for one that does not repeat.
pub fn said_times(event: &Event, times: Times) -> Option<SharedString> {
    event.series.as_ref().map(|_| match times {
        Times::All => t!("calendar-every-time"),
        Times::Following => t!("calendar-times-following"),
        Times::This => t!("calendar-this-time"),
    })
}

/// When `met` is, for something that starts `at` a time: its hours, with its day when it is on
/// another one too.
pub fn when_met(met: &Event, at: When) -> String {
    let (start, end) = (met.start.moment(), met.end.moment());
    let day = at.moment().date_naive();
    if met.start.is_day() || start.date_naive() != day || end.date_naive() != day {
        when_said(met)
    } else {
        times_said(start, end)
    }
}

/// "Thu, Dec 24 · 14:00 – 15:00", or the days of one that lasts whole days.
pub fn when_said(event: &Event) -> String {
    let (start, end) = (event.start.moment(), event.end.moment());
    let day = |day: NaiveDate| when::day(day, when::FULL_DAY);
    if event.start.is_day() {
        let (first, last) = (start.date_naive(), last_day(end.date_naive()));
        return if last > first {
            t!("reading-event-range", start = day(first), end = day(last)).to_string()
        } else {
            format!("{} · {}", day(first), t!("reading-event-all-day"))
        };
    }
    if layout::is_long(event) || end.date_naive() != start.date_naive() {
        let at = |at| when::local(at, when::WEEKDAY_DAY_TIME);
        return t!("reading-event-range", start = at(start), end = at(end)).to_string();
    }
    format!("{} · {}", day(start.date_naive()), times_said(start, end))
}

fn reminder_said(minutes: u32) -> String {
    match minutes {
        0 => t!("calendar-reminder-start"),
        m if m.is_multiple_of(24 * 60) => t!("calendar-reminder-days", n = m / (24 * 60)),
        m if m.is_multiple_of(60) => t!("calendar-reminder-hours", n = m / 60),
        m => t!("calendar-reminder-minutes", n = m),
    }
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_card_opens_on_the_side_with_room() {
        assert_eq!(side_of(Where::Page, 0, 7), Side::Right);
        assert_eq!(side_of(Where::Page, 3, 7), Side::Right);
        assert_eq!(side_of(Where::Page, 4, 7), Side::Left);
        assert_eq!(side_of(Where::Page, 0, 1), Side::Over);
        assert_eq!(side_of(Where::Panel, 0, 1), Side::Left);
    }

    #[test]
    fn a_form_with_guests_leaves_its_event_in_sight() {
        use super::super::grid::GUTTER;
        assert_eq!(apart(1, 7, 1100., GUTTER), Some(Apart::Right));
        assert_eq!(apart(6, 7, 1100., GUTTER), Some(Apart::Left));
        // No side has room for it.
        assert_eq!(apart(3, 7, 700., GUTTER), None);
        assert_eq!(apart(0, 1, 1100., GUTTER), None);
        // A second time zone takes some of it.
        let days = |gutter| apart(2, 7, 880., gutter);
        assert_eq!(days(GUTTER), Some(Apart::Right));
        assert_eq!(days(GUTTER + super::super::zones::WIDTH), None);
    }
}
