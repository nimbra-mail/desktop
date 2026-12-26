//! The colours the user picks: a calendar's, kept in Nimbra alone, and an event's own. Google
//! keeps the one of an event the user can change; every other is kept here
//! (`CalendarPrefs::event_colors`), by event or by series.

use gpui::FocusHandle;
use nimbra_core::calendar::colors::{COLORS, kept_by};
use nimbra_core::calendar::{Draft, Times};

use super::changes::Change;
use super::form::{Choosing, Form};
use super::prefs::key_of;
use super::sync::Done;
use super::*;

/// The key context of the colours, where they have the keys: on a card and in the sidebar.
pub const CONTEXT: &str = "CalendarColors";
/// The colours on a line in the sidebar, with a calendar's own first.
const A_LINE: usize = 6;
/// A colour's place, and the square in it.
const CELL: f32 = 24.;
const SQUARE: f32 = 16.;

fn name_of(at: usize) -> SharedString {
    match at {
        0 => t!("calendar-color-tomato"),
        1 => t!("calendar-color-flamingo"),
        2 => t!("calendar-color-tangerine"),
        3 => t!("calendar-color-banana"),
        4 => t!("calendar-color-sage"),
        5 => t!("calendar-color-basil"),
        6 => t!("calendar-color-peacock"),
        7 => t!("calendar-color-blueberry"),
        8 => t!("calendar-color-lavender"),
        9 => t!("calendar-color-grape"),
        _ => t!("calendar-color-graphite"),
    }
}

/// How many can be chosen: each of them, and none, which comes first.
pub const CHOICES: usize = COLORS.len() + 1;

/// The one of choice `at`.
pub fn choice(at: usize) -> Option<u32> {
    let color = at.checked_sub(1).and_then(|at| COLORS.get(at));
    color.map(|(_, color)| *color)
}

/// The choice that `color` is.
pub fn choice_of(color: Option<u32>) -> usize {
    let at = COLORS.iter().position(|(_, known)| Some(*known) == color);
    at.map_or(0, |at| at + 1)
}

/// A colour's name, for a value: nothing for its calendar's.
pub fn said(color: Option<u32>) -> Option<SharedString> {
    choice_of(color).checked_sub(1).map(name_of)
}

/// Where the arrows go from choice `at` in a list with "like the calendar" over a line of
/// the others: across the line, or between the two.
pub fn step_in_list(at: usize, across: isize, down: isize) -> usize {
    match (at, down.signum()) {
        (_, -1) => 0,
        (0, 1) => 1,
        _ => at.saturating_add_signed(across).clamp(0, CHOICES - 1),
    }
}

/// The same in lines of `A_LINE`.
fn step_in_lines(at: usize, across: isize, down: isize) -> usize {
    let to = at.checked_add_signed(across + down * A_LINE as isize);
    to.filter(|to| *to < CHOICES).unwrap_or(at)
}

/// The colours of the open card, and where the arrows are in them.
pub struct Coloring {
    of: EventKey,
    at: usize,
    focus: FocusHandle,
}

impl Coloring {
    pub fn about_mut(&mut self) -> &mut EventKey {
        &mut self.of
    }
}

/// The colours under the name being written of a calendar.
pub struct Palette {
    at: usize,
    pub focus: FocusHandle,
    /// The one chosen before, for Esc.
    was: Option<u32>,
    /// They have the keys, and not the name.
    pub has_keys: bool,
}

impl CalendarPrefs {
    /// The colour the user gave a calendar, else its provider's.
    pub fn calendar_color(&self, calendar: &Calendar) -> Option<u32> {
        let key = key_of(&calendar.account, &calendar.id);
        self.colors.get(&key).copied().or(calendar.color)
    }

    fn set_calendar_color(&mut self, key: String, color: Option<u32>) {
        match color {
            Some(color) => self.colors.insert(key, color),
            None => self.colors.remove(&key),
        };
    }

    /// The colour kept here for an event: for this time of it, else for all of them. The
    /// inner one is `None` when it was given its calendar's back.
    fn event_color(&self, event: &Event) -> Option<Option<u32>> {
        let series = event.series.as_deref();
        [Some(event.id.as_str()), series]
            .into_iter()
            .flatten()
            .find_map(|id| self.event_colors.get(&event_key(event, id)).copied())
    }

    /// Keeps the colour of these `times` of an event. `others`: the ids of the times of its
    /// series known here, which lose the one they had by themselves.
    fn keep_event_color<'a>(
        &mut self,
        event: &Event,
        color: Option<u32>,
        times: Times,
        others: impl IntoIterator<Item = &'a str>,
    ) {
        let of_series = event.series.as_deref().filter(|_| times != Times::This);
        for id in others {
            self.event_colors.remove(&event_key(event, id));
        }
        self.event_colors.remove(&event_key(event, &event.id));
        // One time of a series in another colour can have its calendar's.
        let is_over = event.series.as_deref().is_some_and(|series| {
            let key = event_key(event, series);
            self.event_colors.contains_key(&key)
        });
        let key = event_key(event, of_series.unwrap_or(&event.id));
        match color {
            None if of_series.is_some() || !is_over => self.event_colors.remove(&key),
            color => self.event_colors.insert(key, color),
        };
    }
}

/// An event's name in `CalendarPrefs::event_colors`: its calendar's, then its own or its
/// series' `id`.
fn event_key(event: &Event, id: &str) -> String {
    format!("{}/{id}", key_of(&event.account, &event.calendar))
}

/// Gives the events of `agendas` the colours kept here.
pub fn show_kept(prefs: &CalendarPrefs, agendas: &mut BTreeMap<String, Agenda>) {
    let months = agendas.values_mut().flat_map(|a| a.months.values_mut());
    for event in months.flatten() {
        if let Some(color) = prefs.event_color(event) {
            event.color = color;
        }
    }
}

impl Nimbra {
    /// The colour a calendar is drawn in.
    pub(super) fn calendar_color(&self, t: &Theme, calendar: Option<&Calendar>) -> Hsla {
        calendar
            .and_then(|calendar| self.calendar.prefs.calendar_color(calendar))
            .map_or(t.violet, |color| c(color, 1.))
    }

    /// The colour an event is drawn in: its own, else its calendar's.
    pub(super) fn event_color(&self, t: &Theme, event: &Event) -> Hsla {
        let calendar = self.calendar.book.calendar_of(event);
        self.color_or(t, event.color, calendar)
    }

    pub(super) fn color_or(
        &self,
        t: &Theme,
        color: Option<u32>,
        calendar: Option<&Calendar>,
    ) -> Hsla {
        color.map_or_else(|| self.calendar_color(t, calendar), |color| c(color, 1.))
    }

    /// Whether the event's own provider keeps its colour. On someone else's, what a guest
    /// may do is not documented: it is kept here.
    fn is_color_kept_there(&self, event: &Event) -> bool {
        event.mine && self.is_editable(event) && self.service_of(event).is_some_and(kept_by)
    }

    /// The colour of the open event, or of all its times when it repeats. Its guests hear of
    /// nothing.
    fn color_open_event(&mut self, color: Option<u32>, cx: &mut Context<Self>) {
        self.stop_coloring(cx);
        let Some(event) = self.open_event().filter(|e| e.color != color).cloned() else {
            return;
        };
        let times = match event.series {
            Some(_) => Times::All,
            None => Times::This,
        };
        if !self.is_color_kept_there(&event) {
            self.keep_color_here(&event, color, times);
            self.rebuild_calendar_book();
            return;
        }
        let title = grid::title_of(&event);
        let done = Done {
            label: t!("calendar-colored", title = title.as_ref()),
            changes: vec![Change::Update {
                draft: Draft {
                    color,
                    ..Draft::of(&event)
                },
                event: Box::new(event),
                times,
            }],
            ..Done::default()
        };
        self.change_calendar(done, cx);
    }

    fn keep_color_here(&mut self, event: &Event, color: Option<u32>, times: Times) {
        let events = &self.calendar.book.events;
        let meant = events
            .iter()
            .filter(|e| changes::is_one_of(e, event, times));
        let others: Vec<String> = meant.map(|event| event.id.clone()).collect();
        let prefs = &mut self.calendar.prefs;
        prefs.keep_event_color(event, color, times, others.iter().map(String::as_str));
        self.save_calendar_prefs();
    }

    /// What the form gives an event that its provider does not take a colour for: it is kept
    /// here at once, and the rest is told.
    pub(super) fn draft_without_kept_color(
        &mut self,
        event: &Event,
        draft: Draft,
        times: Times,
    ) -> Draft {
        let is_theirs = !event.mine && self.service_of(event).is_some_and(kept_by);
        if !is_theirs || draft.color == event.color {
            return draft;
        }
        self.keep_color_here(event, draft.color, times);
        self.rebuild_calendar_book();
        Draft {
            color: event.color,
            ..draft
        }
    }

    /// Keeps the colour that `change`, done or about to be, gave an event whose provider
    /// keeps none. `made`: the event as it is there now.
    pub(super) fn keep_color_of(&mut self, change: &Change, made: Option<&Event>) {
        let (event, color, times) = match change {
            Change::Create { draft, .. } | Change::Move { draft, .. } => match made {
                Some(made) if draft.color.is_some() => (made, draft.color, Times::All),
                _ => return,
            },
            Change::Update {
                event,
                draft,
                times,
            } if draft.color != event.color => (&**event, draft.color, *times),
            _ => return,
        };
        let event = event.clone();
        match self.service_of(&event).is_some_and(kept_by) {
            // It has it: nothing chosen here before goes over it.
            true => {
                let prefs = &mut self.calendar.prefs;
                let kept = prefs.event_colors.len();
                let series = event.series.iter().chain([&event.id]);
                let keys = series.map(|id| event_key(&event, id));
                for key in keys {
                    prefs.event_colors.remove(&key);
                }
                if prefs.event_colors.len() != kept {
                    self.save_calendar_prefs();
                }
            }
            false => self.keep_color_here(&event, color, times),
        }
    }

    /// The square of the open card, or its key: the colours under it, or put away.
    pub(super) fn color_open_card(&mut self, cx: &mut Context<Self>) {
        if self.calendar.coloring.is_some() {
            return self.stop_coloring(cx);
        }
        let Some(event) = self.open_event() else {
            return;
        };
        let coloring = Coloring {
            of: EventKey::of(event),
            at: choice_of(event.color),
            focus: cx.focus_handle(),
        };
        self.calendar.deleting = false;
        self.pending_focus = Some(coloring.focus.clone());
        self.calendar.coloring = Some(coloring);
        cx.notify();
    }

    pub(super) fn stop_coloring(&mut self, cx: &mut Context<Self>) {
        if self.calendar.coloring.take().is_some() {
            self.pending_focus = Some(self.focus.clone());
            cx.notify();
        }
    }

    fn step_coloring(&mut self, across: isize, down: isize, cx: &mut Context<Self>) {
        if let Some(coloring) = &mut self.calendar.coloring {
            coloring.at = step_in_list(coloring.at, across, down);
        } else if let Some(palette) = self.calendar.palette() {
            palette.at = step_in_lines(palette.at, across, down);
        }
        cx.notify();
    }

    fn take_color_at_cursor(&mut self, cx: &mut Context<Self>) {
        if let Some(coloring) = &self.calendar.coloring {
            self.color_open_event(choice(coloring.at), cx)
        } else if let Some(at) = self.calendar.palette().map(|palette| palette.at) {
            self.color_calendar(at, cx)
        }
    }

    /// Esc closes the colours of a card; under a name being written, it takes back both.
    fn close_colors(&mut self, cx: &mut Context<Self>) {
        if self.calendar.coloring.is_some() {
            return self.stop_coloring(cx);
        }
        self.stop_renaming(false, cx);
    }

    /// The actions of the keys while `el` has the colours.
    fn with_color_keys(&self, el: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        el.key_context(CONTEXT)
            .on_action(cx.listener(|this, _: &DateBefore, _, cx| this.step_coloring(-1, 0, cx)))
            .on_action(cx.listener(|this, _: &DateAfter, _, cx| this.step_coloring(1, 0, cx)))
            .on_action(cx.listener(|this, _: &ChoicePrev, _, cx| this.step_coloring(0, -1, cx)))
            .on_action(cx.listener(|this, _: &ChoiceNext, _, cx| this.step_coloring(0, 1, cx)))
            .on_action(cx.listener(|this, _: &ChoiceTake, _, cx| this.take_color_at_cursor(cx)))
            .on_action(cx.listener(|this, _: &CloseForm, _, cx| this.close_colors(cx)))
            .on_action(cx.listener(|this, _: &LeaveColors, _, cx| {
                if this.calendar.coloring.is_some() {
                    return this.stop_coloring(cx);
                }
                this.stop_renaming(true, cx);
            }))
    }

    /// The square of a card's head, that opens its colours.
    pub(super) fn color_square(
        &self,
        t: &Theme,
        event: &Event,
        key: &'static str,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let hover = t.hover;
        let coloring = self.calendar.coloring.as_ref();
        let coloring = coloring.filter(|coloring| coloring.of.is(event));
        div()
            .id("calendar-color")
            .debug_selector(|| "calendar-color".into())
            .role(gpui::Role::Button)
            .labelled_tip(t.dark, t!("calendar-color"), key)
            .aria_expanded(coloring.is_some())
            .when_some(said(event.color), |d, said| d.aria_value(said))
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(dp(22.))
            .mt(dp(-1.))
            .ml(dp(-5.))
            .mr(dp(-5.))
            .rounded(dp(6.))
            .cursor_pointer()
            .own_press()
            .when(coloring.is_some(), |d| d.bg(t.selected))
            .when(coloring.is_none(), |d| d.hover(move |s| s.bg(hover)))
            .child(
                div()
                    .size(dp(12.))
                    .rounded(dp(4.))
                    .bg(self.event_color(t, event)),
            )
            .on_click(cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.color_open_card(cx)
            }))
            .children(coloring.map(|coloring| self.color_popup(t, event, coloring, cx)))
    }

    fn color_popup(
        &self,
        t: &Theme,
        event: &Event,
        coloring: &Coloring,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let calendar = self.calendar.book.calendar_of(event);
        let note = self.color_note(self.is_color_kept_there(event));
        let list = self.color_list(t, calendar, event.color, coloring.at, note, cx, {
            |this, at, cx| this.color_open_event(choice(at), cx)
        });
        let list = list
            .id("calendar-colors")
            .role(gpui::Role::ListBox)
            .aria_label(t!("calendar-color"))
            .track_focus(&coloring.focus)
            .occlude()
            .rounded(dp(10.))
            .bg(t.raised)
            .border_1()
            .border_color(t.border_strong)
            .shadow(vec![shadow(t.shadow, 12., 32., -10.)])
            .on_mouse_down_out(cx.listener(|this, _, _, cx| this.stop_coloring(cx)));
        div()
            .absolute()
            .left_0()
            .top(dp(26.))
            .child(
                gpui::deferred(
                    gpui::anchored()
                        .snap_to_window_with_margin(crate::ui::to_screen(8.))
                        .child(self.with_color_keys(list, cx)),
                )
                .with_priority(2),
            )
            .into_any_element()
    }

    /// Where a colour goes: to Google, or no further than here.
    fn color_note(&self, is_there: bool) -> SharedString {
        match is_there {
            true => t!("calendar-color-at-google"),
            false => t!("calendar-color-here"),
        }
    }

    /// "Like the calendar", the others on a line, and where the one chosen goes.
    #[allow(clippy::too_many_arguments)]
    fn color_list(
        &self,
        t: &Theme,
        calendar: Option<&Calendar>,
        now: Option<u32>,
        at: usize,
        note: SharedString,
        cx: &mut Context<Self>,
        take: impl Fn(&mut Self, usize, &mut Context<Self>) + Clone + 'static,
    ) -> Div {
        let hover = t.hover;
        let own = take.clone();
        let like = div()
            .id("calendar-color-own")
            .role(gpui::Role::ListBoxOption)
            .aria_label(t!("calendar-color-as-calendar"))
            .aria_selected(now.is_none())
            .when(at == 0, |d| d.aria_active_descendant())
            .flex()
            .items_center()
            .gap(dp(9.))
            .h(dp(30.))
            .px(dp(8.))
            .rounded(dp(7.))
            .cursor_pointer()
            .own_press()
            .when(at == 0, |d| d.bg(t.selected))
            .when(at != 0, |d| d.hover(move |s| s.bg(hover)))
            .child(
                div()
                    .size(dp(12.))
                    .rounded(dp(4.))
                    .bg(self.calendar_color(t, calendar)),
            )
            .child(div().flex_1().child(t!("calendar-color-as-calendar")))
            .when(now.is_none(), |d| d.child(icon("check", 14., t.text)))
            .on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                own(this, 0, cx)
            }));
        let squares = (1..CHOICES).map(|i| {
            let color = c(choice(i).unwrap_or_default(), 1.);
            let take = take.clone();
            square(t, i, color, name_of(i - 1), (choice_of(now) == i, at == i))
                .role(gpui::Role::ListBoxOption)
                .aria_selected(choice_of(now) == i)
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    take(this, i, cx)
                }))
        });
        div()
            .p(dp(4.))
            .child(like)
            .child(div().flex().px(dp(2.)).py(dp(4.)).children(squares))
            .child(
                meta(note, t.text2)
                    .px(dp(8.))
                    .pt(dp(2.))
                    .pb(dp(6.))
                    // On two lines rather than wider than the colours.
                    .max_w(dp(CELL * (CHOICES - 1) as f32)),
            )
    }

    /// The arrows in the form's colours. Whether they were open.
    pub(super) fn step_form_color(
        &mut self,
        across: isize,
        down: isize,
        cx: &mut Context<Self>,
    ) -> bool {
        let form = self.calendar.form.as_mut();
        let Some(form) = form.filter(|form| form.choosing == Some(Choosing::Color)) else {
            return false;
        };
        form.at = step_in_list(form.at, across, down);
        cx.notify();
        true
    }

    /// The colour in the form, at the end of its calendar's row: its square once it has one.
    pub(super) fn color_chooser(
        &self,
        t: &Theme,
        form: &Form,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let value = said(form.color).unwrap_or_else(|| t!("calendar-color"));
        self.chooser(t, form, Choosing::Color, value, cx)
            .debug_selector(|| "calendar-form-color".into())
            .flex_none()
    }

    /// The list of the form's colours.
    pub(super) fn form_colors(&self, t: &Theme, form: &Form, cx: &mut Context<Self>) -> AnyElement {
        let mut calendars = self.calendar.book.calendars.iter();
        let calendar = calendars.find(|calendar| form.is_on(calendar));
        let is_theirs = form.event().is_some_and(|event| !event.mine);
        let note = self.color_note(kept_by(form.service) && !is_theirs);
        self.color_list(
            t,
            calendar,
            form.color,
            form.at,
            note,
            cx,
            |this, at, cx| this.take_choice(at, cx),
        )
        .id("calendar-choices")
        .role(gpui::Role::ListBox)
        .aria_label(t!("calendar-color"))
        .into_any_element()
    }

    /// The colours for a calendar whose name is written.
    pub(super) fn palette_for(&self, row: &SidebarRow, cx: &mut Context<Self>) -> Option<Palette> {
        let SidebarRow::OneCalendar { account, id } = row else {
            return None;
        };
        let was = self
            .calendar
            .prefs
            .colors
            .get(&key_of(account, id))
            .copied();
        Some(Palette {
            at: choice_of(was),
            focus: cx.focus_handle(),
            was,
            has_keys: false,
        })
    }

    /// Gives the calendar whose name is written the colour of choice `at`: its provider's for
    /// the first.
    fn color_calendar(&mut self, at: usize, cx: &mut Context<Self>) {
        let of = self.calendar.renaming.as_ref().map(|r| r.of.clone());
        let Some(SidebarRow::OneCalendar { account, id }) = of else {
            return;
        };
        if let Some(palette) = self.calendar.palette() {
            palette.at = at;
        }
        let key = key_of(&account, &id);
        self.calendar.prefs.set_calendar_color(key, choice(at));
        self.save_calendar_prefs();
        cx.notify();
    }

    /// The colour a calendar had before its name and its colour were being chosen.
    pub(super) fn take_back_calendar_color(&mut self, row: &SidebarRow, palette: &Palette) {
        if let SidebarRow::OneCalendar { account, id } = row {
            let key = key_of(account, id);
            self.calendar.prefs.set_calendar_color(key, palette.was);
            self.save_calendar_prefs();
        }
    }

    /// The colours under the name being written.
    pub(super) fn calendar_palette(
        &self,
        t: &Theme,
        row: &SidebarRow,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        let SidebarRow::OneCalendar { account, id } = row else {
            return None;
        };
        let now = choice_of(
            self.calendar
                .prefs
                .colors
                .get(&key_of(account, id))
                .copied(),
        );
        let mut calendars = self.calendar.book.calendars.iter();
        let own = calendars.find(|c| c.id == *id && c.account == *account)?;
        let service = self
            .calendar
            .prefs
            .accounts
            .iter()
            .find(|a| a.id == *account);
        let service = service.map_or("", |account| account.service.name());
        let squares = (0..CHOICES).map(|i| {
            let color = choice(i).or(own.color);
            let color = color.map_or(t.violet, |color| c(color, 1.));
            let name = match i {
                0 => t!("calendar-color-of", service = service),
                i => name_of(i - 1),
            };
            square(
                t,
                i,
                color,
                name,
                (now == i, palette.has_keys && palette.at == i),
            )
            .role(gpui::Role::RadioButton)
            .aria_toggled(match now == i {
                true => gpui::Toggled::True,
                false => gpui::Toggled::False,
            })
            .on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.color_calendar(i, cx)
            }))
        });
        let group = div()
            .id("calendar-palette")
            .role(gpui::Role::RadioGroup)
            .aria_label(t!("calendar-color"))
            .track_focus(&palette.focus)
            .flex()
            .flex_wrap()
            .w(dp(CELL * A_LINE as f32))
            .children(squares);
        Some(self.with_color_keys(group, cx))
    }
}

impl CalendarState {
    fn palette(&mut self) -> Option<&mut Palette> {
        self.renaming.as_mut()?.palette.as_mut()
    }
}

/// One colour to choose, by its name for a screen reader and under the pointer. `on`: the
/// one chosen. `at`: the arrows are on it.
fn square(
    t: &Theme,
    i: usize,
    color: Hsla,
    name: SharedString,
    (on, at): (bool, bool),
) -> Stateful<Div> {
    let hover = t.hover;
    let ink = match color.l > 0.62 {
        true => gpui::black(),
        false => gpui::white(),
    };
    div()
        .id(("calendar-color", i))
        .debug_selector(move || format!("calendar-color-{i}"))
        .labelled_tip(t.dark, name, "")
        .when(at, |d| d.aria_active_descendant())
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(dp(CELL))
        .rounded(dp(7.))
        .cursor_pointer()
        .own_press()
        .when(at, |d| d.bg(t.selected))
        .when(!at, |d| d.hover(move |s| s.bg(hover)))
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .size(dp(SQUARE + 6.))
                .rounded(dp(7.))
                .border(dp(1.5))
                .border_color(if on { color } else { gpui::transparent_black() })
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(dp(SQUARE))
                        .rounded(dp(5.))
                        .bg(color)
                        .when(on, |d| d.child(icon("check", 10., ink))),
                ),
        )
}

#[cfg(test)]
#[path = "colors_tests.rs"]
mod tests;
