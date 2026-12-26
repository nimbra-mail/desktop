//! A day beside the mail: a panel on the right of the window, with the next meeting to join and
//! the day's hours. An event being written opens in a pane of its own on the right of the day,
//! without leaving the email it is about.

use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{Animation, Bounds, Pixels, Task};

use super::super::list::READER_MIN;
use super::grid::{Hours, Look, Where, title_of};
use super::*;
use crate::when;

pub(super) const WIDTH: f32 = 352.;
/// The narrowest it gets, to leave an email readable beside it (`READER_MIN`).
const MIN_WIDTH: f32 = 280.;
/// The height of an hour in the panel.
pub const HOUR: f32 = 52.;
/// The next meeting shows from this long before it starts.
const AHEAD: chrono::Duration = chrono::Duration::minutes(30);

/// How long a time picked takes to open into what is sent.
const OPENING: Duration = Duration::from_millis(240);

pub struct DayPanel {
    day: NaiveDate,
    open: bool,
    toggled: Option<Instant>,
    slides: usize,
    /// The width it slides from.
    slid_from: f32,
    /// An event is being written beside the day, as last drawn.
    writing: bool,
    pub hours: Hours,
    /// Where the panel is in the window.
    body: Rc<Cell<Option<Bounds<Pixels>>>>,
    /// The time just picked for a meeting, opening into what is sent: from where, and until
    /// it is over.
    opening: Option<Opening>,
}

struct Opening {
    from: Bounds<Pixels>,
    _over: Task<()>,
}

impl DayPanel {
    pub fn new(today: NaiveDate) -> Self {
        let hours = Hours::default();
        hours.show_from_morning();
        DayPanel {
            day: today,
            open: false,
            toggled: None,
            slides: 0,
            slid_from: 0.,
            writing: false,
            hours,
            body: Rc::default(),
            opening: None,
        }
    }

    pub fn is_opening_ask(&self) -> bool {
        self.opening.is_some()
    }

    pub fn day(&self) -> NaiveDate {
        self.day
    }
}

/// The meeting to say over the hours: one that starts soon, or that is on, to join late. Of
/// several, the one whose start is the nearest: a long one that began a while ago gives way to
/// the next, and one that has just begun does not.
fn next_of(events: Vec<Event>, now: DateTime<Local>) -> Option<Event> {
    events
        .into_iter()
        .filter(|event| !layout::is_long(event) && event.end.moment() > now)
        .filter(|event| event.start.moment() - now <= AHEAD)
        .min_by_key(|event| {
            let away = event.start.moment() - now;
            (
                away.abs(),
                away < chrono::Duration::zero(),
                event.join.is_none(),
            )
        })
}

/// A test finds everything in its place at once.
fn is_animated() -> bool {
    !cfg!(test) && !crate::system::reduces_motion()
}

/// How wide the panel is in a window of `window` points with a sidebar `docked` that wide.
/// `None`: there is no room for an email and a day side by side.
fn width_in(window: f32, docked: f32) -> Option<f32> {
    let left = window - docked - READER_MIN;
    (left >= MIN_WIDTH).then(|| left.min(WIDTH))
}

/// The room of the day and of the event being written beside it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Room {
    day: f32,
    /// 0 with no event being written.
    event: f32,
    /// There is none left for an email: the two are over it, until the event is closed.
    covers: bool,
}

impl Room {
    fn all(self) -> f32 {
        self.day + self.event
    }
}

/// The day gives nothing of its width to the event: the sidebar, the list, then the email do.
fn room_in(window: f32, docked: f32, writing: bool) -> Option<Room> {
    let day = width_in(window, docked)?;
    let left = window - docked;
    Some(if !writing {
        Room {
            day,
            event: 0.,
            covers: false,
        }
    } else if left - READER_MIN >= 2. * WIDTH {
        Room {
            day: WIDTH,
            event: WIDTH,
            covers: false,
        }
    } else {
        Room {
            day: left - WIDTH,
            event: WIDTH,
            covers: true,
        }
    })
}

impl Nimbra {
    /// D, and the button over the email.
    pub(in crate::app) fn toggle_day_panel(&mut self, cx: &mut Context<Self>) {
        if self.calendar.open {
            return;
        }
        if self.is_day_panel_shown() {
            self.close_day_panel(cx);
        } else if self.calendar.is_connected() {
            // The day of the invitation being read, else today.
            let now = self.calendar.now();
            let day = self
                .mail_day()
                .filter(|day| *day >= now.date_naive())
                .unwrap_or(now.date_naive());
            self.look_at_day(day, cx);
        } else {
            self.open_calendar(cx);
        }
    }

    /// A day beside the mail, which a sidebar shown in a narrow window makes room for, or on
    /// the calendar's page in a window too narrow for both.
    pub(super) fn look_at_day(&mut self, day: NaiveDate, cx: &mut Context<Self>) {
        if self.sidebar_open
            && self.day_panel_width().is_none()
            && width_in(self.window_width(), 0.).is_some()
        {
            self.narrow_sidebar(cx);
        }
        if self.day_panel_width().is_some() {
            self.open_day_panel(cx);
            self.show_panel_day(day, cx);
        } else {
            self.open_calendar(cx);
            self.show_day(day, cx);
        }
    }

    pub(super) fn open_day_panel(&mut self, cx: &mut Context<Self>) {
        if !self.calendar.panel.open {
            self.slide_day_panel(true);
            self.calendar.panel.hours.show_from_morning();
        }
        self.read_calendars(cx);
        cx.notify();
    }

    pub(super) fn close_day_panel(&mut self, cx: &mut Context<Self>) {
        if self.calendar.panel.open {
            self.slide_day_panel(false);
            self.put_away_form(cx);
            self.calendar.close_over();
            self.pending_focus = Some(self.focus.clone());
            cx.notify();
        }
    }

    /// The time picked in the hours grows into the panel that says what is sent.
    pub(super) fn open_from_hours(&mut self, time: book::Stretch, cx: &mut Context<Self>) {
        let body = self.calendar.panel.body.get();
        let Some((body, block)) = body.zip(self.place_in_panel(time)) else {
            return;
        };
        if !is_animated() {
            return;
        }
        let from = Bounds {
            origin: block.origin - body.origin,
            size: block.size,
        };
        self.calendar.panel.opening = Some(Opening {
            from,
            _over: cx.spawn(async move |this, cx| {
                cx.background_executor().timer(OPENING).await;
                this.update(cx, |this, cx| {
                    this.calendar.panel.opening = None;
                    cx.notify();
                })
                .ok();
            }),
        });
    }

    /// `ask` over the hours, growing from the time picked.
    fn opening_ask(&self, t: &Theme, opening: &Opening, ask: AnyElement) -> AnyElement {
        let Some(body) = self.calendar.panel.body.get() else {
            return ask;
        };
        let (from, whole) = (opening.from, body.size);
        let (lit, raised) = (grid::accent(), t.raised);
        div()
            .absolute()
            .overflow_hidden()
            .occlude()
            .child(
                div()
                    .w(whole.width)
                    .h(whole.height)
                    .child(ask)
                    .with_animation(
                        "day-panel-words",
                        Animation::new(OPENING),
                        // Read once most of the way is done.
                        |words, delta| words.opacity(((delta - 0.4) / 0.6).max(0.)),
                    ),
            )
            .with_animation(
                "day-panel-opening",
                Animation::new(OPENING).with_easing(super::super::sidebar::panel_ease),
                move |d, delta| {
                    let left = 1. - delta;
                    d.left(from.origin.x * left)
                        .top(from.origin.y * left)
                        .w(from.size.width + (whole.width - from.size.width) * delta)
                        .h(from.size.height + (whole.height - from.size.height) * delta)
                        .rounded(dp(7. * left))
                        .bg(crate::theme::mixed(lit, raised, delta))
                },
            )
            .into_any_element()
    }

    fn slide_day_panel(&mut self, open: bool) {
        let room = self.day_room().filter(|_| !open);
        self.slide_day_from(room);
        self.calendar.panel.open = open;
    }

    /// Slides from that room to the one it takes from now on. Over the email, at once.
    fn slide_day_from(&mut self, room: Option<Room>) {
        let panel = &mut self.calendar.panel;
        panel.slides += 1;
        panel.slid_from = room.map_or(0., Room::all);
        let covers = room.is_some_and(|room| room.covers);
        panel.toggled = (is_animated() && !covers).then(Instant::now);
    }

    /// An event is being written in the pane beside the day.
    pub(in crate::app) fn is_writing_beside_mail(&self) -> bool {
        let calendar = &self.calendar;
        let form = calendar.form.as_ref();
        calendar.panel.open && !calendar.open && form.is_some_and(|form| form.place == Where::Panel)
    }

    /// The day and the event being written have the email's room too.
    pub(in crate::app) fn day_covers_mail(&self) -> bool {
        self.is_writing_beside_mail() && self.day_room().is_some_and(|room| room.covers)
    }

    fn day_room(&self) -> Option<Room> {
        self.day_room_in(self.window_width())
    }

    fn day_room_in(&self, window: f32) -> Option<Room> {
        let docked = if self.sidebar_open { self.side_w() } else { 0. };
        room_in(window, docked, self.is_writing_beside_mail())
    }

    fn window_width(&self) -> f32 {
        self.frame.map_or(f32::MAX, |f| from_screen(f.size.width))
    }

    fn is_day_sliding(&self) -> bool {
        let slide = Duration::from_secs_f32(super::super::sidebar::PANEL_SLIDE_SECONDS);
        let toggled = self.calendar.panel.toggled;
        toggled.is_some_and(|at| at.elapsed() < slide)
    }

    pub(super) fn show_panel_day(&mut self, day: NaiveDate, cx: &mut Context<Self>) {
        self.calendar.panel.day = day;
        self.calendar.card = None;
        self.calendar.aimed = None;
        self.read_calendars(cx);
        cx.notify();
    }

    /// How wide the day is, open or not. `None` in a window too narrow for it.
    pub(super) fn day_panel_width(&self) -> Option<f32> {
        self.day_room().map(|room| room.day)
    }

    pub(super) fn is_day_panel_shown(&self) -> bool {
        self.calendar.panel.open && !self.calendar.open && self.day_panel_width().is_some()
    }

    /// The width the day, and an event being written beside it, take from the list and the reading pane.
    pub(in crate::app) fn day_panel_room(&self) -> f32 {
        let room = self.day_room().filter(|_| self.is_day_panel_shown());
        room.map_or(0., Room::all)
    }

    /// The width it takes in a window of `window` points beside a sidebar `docked` that wide,
    /// when it is open and fits.
    pub(in crate::app) fn day_panel_wants(&self, window: f32, docked: f32) -> f32 {
        let calendar = &self.calendar;
        if calendar.panel.open && !calendar.open && width_in(window, docked).is_some() {
            if self.is_writing_beside_mail() {
                2. * WIDTH
            } else {
                WIDTH
            }
        } else {
            0.
        }
    }

    /// A window that got too narrow for the panel goes without it until it is wider: what was
    /// being written in it is put away, as when its calendar leaves the view.
    pub(in crate::app) fn fit_day_panel(&mut self, window: f32, cx: &mut Context<Self>) {
        let calendar = &self.calendar;
        if calendar.panel.open && !calendar.open && self.day_room_in(window).is_none() {
            self.put_away_form(cx);
            self.calendar.card = None;
        }
        // The event's pane slides in and out, unless the day is on its way already.
        let writing = self.is_writing_beside_mail();
        if writing != self.calendar.panel.writing {
            self.calendar.panel.writing = writing;
            if self.calendar.panel.open && !self.is_day_sliding() {
                let docked = if self.sidebar_open { self.side_w() } else { 0. };
                self.slide_day_from(room_in(window, docked, !writing));
            }
        }
    }

    /// The panel's place in the window's row, sliding as the list's does.
    pub(in crate::app) fn day_panel_slot(
        &self,
        pane: &Entity<super::super::panes::PaneView>,
    ) -> Option<AnyElement> {
        use super::super::sidebar;
        let panel = &self.calendar.panel;
        let moving = self.is_day_sliding();
        if self.calendar.open || (!panel.open && !moving) {
            return None;
        }
        let room = self.day_room()?;
        let slot = div().h_full().overflow_hidden();
        if panel.open && room.covers {
            let pane = super::super::panes::embed(pane);
            return Some(slot.flex_1().min_w(dp(0.)).child(pane).into_any_element());
        }
        let (from, to) = (panel.slid_from, if panel.open { room.all() } else { 0. });
        // As wide as it gets: what is in it slides, and is not laid out again at each step.
        let width = if moving { from.max(to) } else { to };
        let slot = slot.flex_none().child(
            div()
                .w(dp(width))
                .h_full()
                .child(super::super::panes::embed(pane)),
        );
        if !moving {
            return Some(slot.w(dp(width)).into_any_element());
        }
        let slide = Duration::from_secs_f32(sidebar::PANEL_SLIDE_SECONDS);
        Some(
            slot.with_animation(
                ("day-panel-width", panel.slides),
                Animation::new(slide).with_easing(sidebar::panel_ease),
                move |slot, delta| slot.w(dp(from + (to - from) * delta)),
            )
            .into_any_element(),
        )
    }

    /// The button over the email that opens the panel.
    pub(in crate::app) fn day_panel_button(
        &self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let shown = self.is_day_panel_shown();
        self.calendar.is_connected().then(|| {
            icon_button(t, "day-panel")
                .id("day-panel")
                .accessibility_id("reader-day-panel")
                .press(t)
                .role(gpui::Role::Button)
                .aria_expanded(shown)
                .labelled_tip(
                    t.dark,
                    t!("shortcuts-action-day-panel"),
                    crate::shortcuts::label("day-panel"),
                )
                .when(shown, |d| d.bg(t.selected))
                .on_click(cx.listener(|this, _, _, cx| this.toggle_day_panel(cx)))
                .into_any_element()
        })
    }

    /// The next meeting, shown over today's hours: tomorrow's first one too, near midnight.
    pub(super) fn next_meeting(&self) -> Option<Event> {
        let now = self.calendar.now();
        let today = now.date_naive();
        next_of(self.shown_events(&[today, days_away(today, 1)]), now)
    }

    /// The day, and the event being written on its right.
    pub(in crate::app) fn day_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        self.follow_guests(cx);
        let t = self.theme();
        let width = self.day_panel_width().unwrap_or(WIDTH);
        let event = self
            .is_writing_beside_mail()
            .then(|| self.event_pane(&t, cx));
        div()
            .flex()
            .size_full()
            .bg(t.surface)
            .child(
                div()
                    .flex_none()
                    .w(dp(width))
                    .h_full()
                    .child(self.day_pane(&t, cx)),
            )
            .children(event)
            .into_any_element()
    }

    fn event_pane(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let named = self.form_named();
        let bar = div()
            .flex()
            .flex_none()
            .items_center()
            .h(dp(crate::ui::top_bar()))
            .pl(dp(16.))
            .pr(dp(10.))
            .border_b_1()
            .border_color(t.border)
            .child(
                div()
                    .id("event-pane-title")
                    .role(gpui::Role::Heading)
                    .aria_label(named.clone())
                    .flex_1()
                    .min_w(dp(0.))
                    .truncate()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(named),
            )
            .child(
                icon_button(t, "x")
                    .id("event-pane-close")
                    .debug_selector(|| "event-pane-close".into())
                    .role(gpui::Role::Button)
                    .press(t)
                    .labelled_tip(t.dark, t!("calendar-close"), "Esc")
                    .on_click(cx.listener(|this, _, _, cx| this.cancel_form(cx))),
            );
        div()
            .id("event-pane")
            .debug_selector(|| "event-pane".into())
            .flex()
            .flex_col()
            .flex_none()
            .w(dp(WIDTH))
            .h_full()
            .border_l_1()
            .border_color(t.border)
            .child(bar)
            .child(self.event_form(t, cx).flex_1())
            .into_any_element()
    }

    fn day_pane(&mut self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        self.calendar.settle();
        let day = self.calendar.panel.day;
        let today = self.calendar.today();
        let writing = self.is_writing_beside_mail();
        let plan = self.calendar.solving.as_ref().filter(|_| !writing);
        let picks = plan.filter(|plan| plan.shown == solve::Shown::Hours);
        let picks = picks.and_then(|plan| self.calendar.book.find(&plan.moving));
        let ask = plan
            .filter(|plan| plan.shown == solve::Shown::Panel)
            .and_then(|_| self.plan_side(t, false, cx));
        let opening = self.calendar.panel.opening.as_ref();
        let ask = match (ask, opening) {
            (Some(ask), None) => return self.panel_body(t).child(ask).into_any_element(),
            (ask, _) => ask.zip(opening),
        };
        let ask = ask.map(|(ask, opening)| self.opening_ask(t, opening, ask.into_any_element()));
        let step = |by: i64, glyph: &'static str, id: &'static str, label: SharedString| {
            icon_button(t, glyph)
                .id(id)
                .role(gpui::Role::Button)
                .labelled_tip(t.dark, label, "")
                .press(t)
                .on_click(cx.listener(move |this, _, _, cx| {
                    let day = days_away(this.calendar.panel.day, by);
                    this.show_panel_day(day, cx)
                }))
        };
        let title = when::day(day, when::FULL_WEEKDAY_DAY_MONTH);
        let bar = div()
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .h(dp(crate::ui::top_bar()))
            .pl(dp(18.))
            .pr(dp(10.))
            .border_b_1()
            .border_color(t.border)
            .child(
                div()
                    .id("day-panel-title")
                    .debug_selector(|| "day-panel-title".into())
                    .role(gpui::Role::Heading)
                    .aria_label(title.clone())
                    .flex_1()
                    .min_w(dp(0.))
                    .truncate()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(title),
            )
            // In the margin before the title, which keeps its room.
            .children(
                self.calendar_loading(t, false)
                    .map(|sign| sign.absolute().left(dp(3.))),
            )
            .child(step(
                -1,
                "back",
                "day-panel-before",
                t!("calendar-day-before"),
            ))
            .child(step(1, "next", "day-panel-after", t!("calendar-day-after")))
            .child(
                icon_button(t, "x")
                    .id("day-panel-close")
                    .debug_selector(|| "day-panel-close".into())
                    .role(gpui::Role::Button)
                    .press(t)
                    .map(|d| {
                        if picks.is_some() {
                            d.labelled_tip(t.dark, t!("calendar-plan-drop"), "Esc")
                                .on_click(cx.listener(|this, _, _, cx| this.drop_plan(cx)))
                        } else {
                            let key = crate::shortcuts::label("day-panel");
                            d.labelled_tip(t.dark, t!("calendar-close"), key)
                                .on_click(cx.listener(|this, _, _, cx| this.close_day_panel(cx)))
                        }
                    }),
            );
        let of_mail = self.mail_day().filter(|day| *day != today);
        let tabs = picks.is_none() && ask.is_none() && (day != today || of_mail.is_some());
        let tabs = tabs.then(|| {
            let mut tabs = vec![(today, None, t!("calendar-today"))];
            let shown = |day: NaiveDate| SharedString::from(when::day(day, when::WEEKDAY_DAY));
            match of_mail {
                Some(of_mail) => tabs.push((of_mail, Some("mail"), shown(of_mail))),
                None => tabs.push((day, None, shown(day))),
            }
            self.day_tabs(t, tabs, cx)
        });
        let next = (day == today && !writing && picks.is_none() && ask.is_none())
            .then(|| self.next_meeting())
            .flatten()
            .map(|event| self.next_meeting_card(t, &event, cx));
        let look = Look {
            place: Where::Panel,
            hour: HOUR,
            names: false,
        };
        let hours = self.hours_grid(t, &[day], look, cx);
        let foot = div()
            .flex()
            .flex_none()
            .px(dp(12.))
            .py(dp(9.))
            .border_t_1()
            .border_color(t.border);
        let foot = match picks {
            Some(moving) => foot
                .px(dp(18.))
                .child(div().py(dp(6.)).child(self.where_to_click(t, moving))),
            None => foot.child(
                button(t, ButtonKind::Ghost, "", None)
                    .id("day-panel-new")
                    .a11y_button(t!("calendar-new-event"))
                    .px(dp(10.))
                    .press_soft()
                    .child(icon("plus", 14., t.text2))
                    .child(t!("calendar-new-event"))
                    .children(
                        Some(crate::shortcuts::label("new-event"))
                            .filter(|key| !key.is_empty())
                            .map(|key| kbd(t, &key)),
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.new_event(cx))),
            ),
        };
        self.panel_body(t)
            .on_mouse_move(cx.listener(|this, event: &gpui::MouseMoveEvent, _, cx| {
                this.drag_calendar(Where::Panel, event, cx)
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.drop_calendar(cx)),
            )
            .child(bar)
            .children(tabs)
            .children(next)
            .child(hours)
            .when(!writing, |d| d.child(foot))
            .children(ask)
            .into_any_element()
    }

    /// "Click the new time for Pricing review", its name in bold.
    fn where_to_click(&self, t: &Theme, moving: &Event) -> Div {
        let title = title_of(moving);
        let words = t!("calendar-click-new-time", title = title.as_ref()).to_string();
        let bold = words.find(title.as_ref()).map(|at| {
            let style = gpui::HighlightStyle {
                color: Some(t.text),
                font_weight: Some(FontWeight::SEMIBOLD),
                ..Default::default()
            };
            (at..at + title.len(), style)
        });
        div()
            .text_color(t.text2)
            .child(gpui::StyledText::new(words).with_highlights(bold))
    }

    fn panel_body(&self, t: &Theme) -> Stateful<Div> {
        let measured = self.calendar.panel.body.clone();
        div()
            .id("day-panel-body")
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .border_l_1()
            .border_color(t.border)
            .bg(t.surface)
            .child(
                gpui::canvas(move |at, _, _| measured.set(Some(at)), |_, _, _, _| {})
                    .absolute()
                    .size_full(),
            )
    }

    /// Today, and the day the email is about: one press apart.
    fn day_tabs(
        &self,
        t: &Theme,
        tabs: Vec<(NaiveDate, Option<&'static str>, SharedString)>,
        cx: &mut Context<Self>,
    ) -> Div {
        let shown = self.calendar.panel.day;
        let hover = t.hover;
        div()
            .flex()
            .flex_none()
            .gap(dp(4.))
            .px(dp(12.))
            .py(dp(8.))
            .children(
                tabs.into_iter()
                    .enumerate()
                    .map(|(i, (day, glyph, label))| {
                        let on = day == shown;
                        div()
                            .id(("day-tab", i))
                            .role(gpui::Role::Tab)
                            .aria_label(label.clone())
                            .aria_selected(on)
                            .flex()
                            .items_center()
                            .gap(dp(6.))
                            .h(dp(28.))
                            .px(dp(10.))
                            .rounded(dp(8.))
                            .cursor_pointer()
                            .own_press()
                            .map(|d| {
                                if on {
                                    d.bg(t.selected).font_weight(FontWeight::MEDIUM)
                                } else {
                                    d.text_color(t.text2).hover(move |s| s.bg(hover))
                                }
                            })
                            .children(glyph.map(|glyph| icon(glyph, 13., t.text2)))
                            .child(label)
                            .on_click(
                                cx.listener(move |this, _, _, cx| this.show_panel_day(day, cx)),
                            )
                    }),
            )
    }

    fn next_meeting_card(&self, t: &Theme, event: &Event, cx: &mut Context<Self>) -> Div {
        let left = event.start.moment() - self.calendar.now();
        let time = when::local(event.start.moment(), when::TIME);
        let said = if left > chrono::Duration::zero() {
            let soon = t!("calendar-starts-in", n = left.num_minutes());
            format!("{soon} · {time}")
        } else {
            t!("calendar-under-way").to_string()
        };
        let key = EventKey::of(event);
        let end = match &event.join {
            Some(link) => {
                let link = link.clone();
                Some(
                    button(t, ButtonKind::Primary, &t!("calendar-join"), None)
                        .id("next-meeting-join")
                        .debug_selector(|| "next-meeting-join".into())
                        .a11y_button(t!("calendar-join"))
                        .aria_description(link.clone())
                        .tooltip(tip(t.dark, link.clone(), ""))
                        .press_soft()
                        .on_click(move |_, _, cx| cx.open_url(&link))
                        .into_any_element(),
                )
            }
            None => Some(event.place.trim())
                .filter(|place| !place.is_empty())
                .map(|place| {
                    meta(place.to_string(), t.text2)
                        .debug_selector(|| "next-meeting-place".into())
                        .max_w(gpui::relative(0.45))
                        .truncate()
                        .into_any_element()
                }),
        };
        div().px(dp(14.)).pt(dp(12.)).pb(dp(4.)).child(
            div()
                .flex()
                .items_center()
                .gap(dp(10.))
                .px(dp(12.))
                .py(dp(10.))
                .rounded(dp(10.))
                .bg(t.hover)
                .border_1()
                .border_color(t.border)
                .child(
                    div()
                        .id("next-meeting")
                        .a11y_button(title_of(event))
                        .aria_description(said.clone())
                        .flex_1()
                        .min_w(dp(0.))
                        .cursor_pointer()
                        .child(
                            div()
                                .truncate()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(title_of(event)),
                        )
                        .child(meta(said, t.text2))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.toggle_event_card(key.clone(), cx)
                        })),
                )
                .children(end),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::super::book::tests::{at, event};
    use super::*;

    #[test]
    fn the_next_meeting_shows_from_half_an_hour_before_until_it_ends() {
        let review = event(("work", "team"), "review", at(22, 11, 0), at(22, 12, 0));
        let is_shown = |now| next_of(vec![review.clone()], now).is_some();
        assert!(!is_shown(at(22, 10, 29)));
        assert!(!is_shown(at(22, 10, 30) - chrono::Duration::seconds(1)));
        for now in [at(22, 10, 30), at(22, 11, 0), at(22, 11, 59)] {
            assert!(is_shown(now), "{now}");
        }
        assert!(!is_shown(at(22, 12, 0)));
        // A day away is not a meeting to go to.
        let away = event(("work", "team"), "away", at(22, 0, 0), at(23, 0, 0));
        assert!(next_of(vec![away], at(22, 10, 30)).is_none());
    }

    #[test]
    fn a_long_meeting_gives_way_to_the_next_and_one_just_begun_does_not() {
        let workshop = event(("work", "team"), "workshop", at(22, 9, 0), at(22, 13, 0));
        let review = event(("work", "team"), "review", at(22, 11, 0), at(22, 11, 30));
        let next = event(("work", "team"), "next", at(22, 11, 30), at(22, 12, 0));
        let said = |now| {
            let events = vec![workshop.clone(), review.clone(), next.clone()];
            next_of(events, now).unwrap().title
        };
        assert_eq!(said(at(22, 10, 29)), "workshop");
        assert_eq!(said(at(22, 10, 30)), "review");
        // Two minutes late, it can still be joined.
        assert_eq!(said(at(22, 11, 2)), "review");
        assert_eq!(said(at(22, 11, 20)), "next");
        assert_eq!(said(at(22, 12, 0)), "workshop");
    }

    #[test]
    fn the_panel_gets_narrower_before_an_email_does_then_goes() {
        assert_eq!(width_in(1480., 232.), Some(WIDTH));
        assert_eq!(width_in(READER_MIN + WIDTH, 0.), Some(WIDTH));
        assert_eq!(width_in(READER_MIN + 300., 0.), Some(300.));
        assert_eq!(width_in(READER_MIN + MIN_WIDTH, 0.), Some(MIN_WIDTH));
        assert_eq!(width_in(READER_MIN + MIN_WIDTH - 1., 0.), None);
        // A sidebar shown by hand takes the panel's room, never the email's.
        assert_eq!(width_in(READER_MIN + MIN_WIDTH + 100., 232.), None);
    }

    #[test]
    fn an_event_opens_beside_a_whole_day_and_covers_an_email_with_no_room_left() {
        let room = |window, docked| room_in(window, docked, true).unwrap();
        for (window, docked) in [(1480., 0.), (1480., 253.), (READER_MIN + 2. * WIDTH, 0.)] {
            let two = room(window, docked);
            assert_eq!((two.day, two.event, two.covers), (WIDTH, WIDTH, false));
        }
        // Then the two have the whole room, which the day fills.
        let over = room(READER_MIN + 2. * WIDTH - 1., 0.);
        assert!(over.covers && over.day > WIDTH);
        assert_eq!(over.all(), READER_MIN + 2. * WIDTH - 1.);
        // In the smallest window with a day beside the mail, neither is squeezed.
        let least = room(READER_MIN + MIN_WIDTH, 0.);
        assert!(least.day >= MIN_WIDTH && least.event == WIDTH);
        assert_eq!(room_in(1480., 0., false).unwrap().all(), WIDTH);
    }
}
