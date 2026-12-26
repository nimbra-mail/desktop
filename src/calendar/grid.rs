//! The hours of one or several days, side by side: the page's day and week, and the day
//! panel. Events are drawn in it, moved by dragging them, and made by dragging over free
//! time. What is dragged follows the pointer by the quarter of an hour, or by whole days over
//! the hours and in a month, and nothing is changed until it is let go.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{Bounds, MouseDownEvent, MouseMoveEvent, Pixels, Point, ScrollHandle, point};
use nimbra_core::calendar::{Answer, When, midnight};

use super::book::Stretch;
use super::layout::{self, Place, is_weekend, minutes_in, quarter};
use super::zones::{self, Beside};
use super::*;
use crate::a11y::spoken_join;
use crate::theme::{mixed, over, readable_text_on};
use crate::when;

/// The room at the left for the hours' names.
pub const GUTTER: f32 = 56.;
/// The room above midnight, for half of its name.
const TOP: f32 = 12.;
/// The first hour in view when the calendar opens.
const MORNING: f32 = 8.;
/// How far the pointer goes before a press is a drag.
const DRAG_FROM: f32 = 4.;
/// How often the hours scroll under what is held at their edge.
const FRAME: Duration = Duration::from_millis(16);
/// The least an event drawn by dragging lasts, in minutes.
const LEAST: u32 = 15;
/// What a click on free time makes, in minutes.
const CLICKED: i64 = 60;
/// The narrowest a day's column has room for more than its events' titles.
const ROOMY_COLUMN: f32 = 120.;
/// What events leave free at the right of their day, however many there are: a press there
/// makes another one over them.
const FREE_EDGE: f32 = 14.;
/// The same while the faces of the guests who are busy are there.
const FACES_EDGE: f32 = 26.;
/// Under this height an event is one line.
const ONE_LINE: f32 = 38.;
/// How much shows of the other events while a meeting is being moved.
const BEHIND: f32 = 0.5;

/// Which of the two grids: what is dragged stays in its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Where {
    Page,
    Panel,
}

/// How a grid is drawn.
#[derive(Clone, Copy)]
pub struct Look {
    pub place: Where,
    /// The height of an hour.
    pub hour: f32,
    /// The days are named above their columns.
    pub names: bool,
}

/// A grid's scroll, and where its days were last drawn.
#[derive(Clone, Default)]
pub struct Hours {
    scroll: ScrollHandle,
    lanes: Rc<Cell<Option<Bounds<Pixels>>>>,
    /// The minute to bring into view once the grid is laid out.
    wanted: Rc<Cell<Option<u32>>>,
}

impl Hours {
    pub fn show_from_morning(&self) {
        self.show_from((MORNING * 60.) as u32);
    }

    /// Scrolls so that `minute` is near the top.
    pub fn show_from(&self, minute: u32) {
        self.wanted.set(Some(minute));
    }

    pub fn offset(&self) -> Point<Pixels> {
        self.scroll.offset()
    }

    /// Scrolls back to where `offset` said it was.
    pub fn go_to(&self, offset: Point<Pixels>) {
        self.wanted.set(None);
        self.scroll.set_offset(offset);
    }

    /// Scrolls to `from`..`to` unless they are in view already.
    pub fn reveal(&self, from: u32, to: u32, hour: f32) {
        let y = |minute: u32| minute as f32 / 60. * hour + TOP;
        let top = -from_screen(self.scroll.offset().y);
        let height = from_screen(self.scroll.bounds().size.height);
        if height <= 0. || y(from) < top + 8. || y(to) > top + height - 8. {
            self.show_from(from.saturating_sub(60));
        }
    }

    #[cfg(test)]
    pub fn width(&self) -> Pixels {
        self.lanes.get().expect("drawn").size.width
    }

    fn settle(&self, hour: f32) {
        if let Some(minute) = self.wanted.take() {
            let y = minute as f32 / 60. * hour;
            self.scroll
                .set_offset(point(px(0.), -crate::ui::to_screen(y)));
        }
    }

    /// The column and the minute under a point of the window.
    fn at(&self, at: Point<Pixels>, days: usize, hour: f32) -> Option<(usize, f32)> {
        let bounds = self.lanes.get()?;
        let across = (at.x - bounds.left()) / bounds.size.width;
        let column = (across * days as f32).floor().clamp(0., days as f32 - 1.) as usize;
        let minutes = from_screen(at.y - bounds.top()) / hour * 60.;
        Some((column, minutes.clamp(0., layout::DAY as f32)))
    }
}

/// What the pointer holds.
pub struct Drag {
    pub place: Where,
    kind: Held,
    from: Point<Pixels>,
    /// Where the pointer is now.
    at: Point<Pixels>,
    moved: bool,
    /// The hours scroll under the pointer, held at their edge.
    scrolling: Option<Task<()>>,
    /// Where it would land.
    start: DateTime<Local>,
    end: DateTime<Local>,
}

#[derive(Clone, Debug)]
enum Held {
    /// Free time, being drawn from this minute of this day.
    Free(NaiveDate, f32),
    /// An event, held on the day this many after its first, and this many minutes in all
    /// after its start.
    Event(EventKey, i64, f32),
    /// The end of an event, on this day.
    End(EventKey, NaiveDate),
    /// An event moved by whole days, at the hours it has: held on this day, from these times.
    Days(EventKey, NaiveDate, Stretch),
    /// One that stays where it is, which is said once it is pulled.
    Fixed(SharedString),
}

/// Which part of an event is pressed.
#[derive(Clone, Copy)]
enum Part {
    Whole,
    End,
}

/// What a view shows on some days, found once for them all.
pub struct OnDays {
    days: Vec<NaiveDate>,
    events: Vec<Event>,
    busy: Vec<Stretch>,
    busy_days: HashSet<NaiveDate>,
}

impl OnDays {
    /// The events drawn above the hours.
    fn long(&self) -> impl Iterator<Item = &Event> {
        self.events.iter().filter(|event| layout::is_long(event))
    }

    /// Those with some of a day, above its hours or on them.
    pub fn on(&self, day: NaiveDate) -> impl Iterator<Item = &Event> {
        self.events.iter().filter(move |event| is_on(event, day))
    }

    /// Whether what is hidden takes some of a day, and nothing more is said of it.
    pub fn is_busy(&self, day: NaiveDate) -> bool {
        self.busy_days.contains(&day) || self.busy_hours(day).next().is_some()
    }

    fn busy_hours(&self, day: NaiveDate) -> impl Iterator<Item = (u32, u32)> {
        self.busy
            .iter()
            .filter_map(move |(start, end)| minutes_in(day, *start, *end))
    }

    /// The days in a row that what is hidden takes whole.
    fn busy_spans(&self) -> Vec<(NaiveDate, NaiveDate)> {
        let mut spans: Vec<(NaiveDate, NaiveDate)> = Vec::new();
        for day in self.days.iter().filter(|day| self.busy_days.contains(day)) {
            match spans.last_mut() {
                Some(last) if days_away(last.1, 1) == *day => last.1 = *day,
                _ => spans.push((*day, *day)),
            }
        }
        spans
    }

    /// Whether what opens from an event opens on `day`: on the first of those shown that it
    /// is on, and there alone.
    pub fn opens_on(&self, event: &Event, day: NaiveDate) -> bool {
        self.days.iter().find(|day| is_on(event, **day)) == Some(&day)
    }
}

fn is_on(event: &Event, day: NaiveDate) -> bool {
    if event.start.is_day() {
        let (first, last) = layout::days_of(event);
        first <= day && day <= last
    } else {
        minutes_in(day, event.start.moment(), event.end.moment()).is_some()
    }
}

impl Drag {
    pub fn is_moving(&self) -> bool {
        self.moved
    }

    pub fn holds(&self, event: &Event) -> bool {
        self.event().is_some_and(|key| key.is(event))
    }

    pub fn event(&self) -> Option<&EventKey> {
        match &self.kind {
            Held::Free(..) | Held::Fixed(_) => None,
            Held::Event(key, ..) | Held::End(key, _) | Held::Days(key, ..) => Some(key),
        }
    }

    pub fn event_mut(&mut self) -> Option<&mut EventKey> {
        match &mut self.kind {
            Held::Free(..) | Held::Fixed(_) => None,
            Held::Event(key, ..) | Held::End(key, _) | Held::Days(key, ..) => Some(key),
        }
    }

    fn is_by_days(&self) -> bool {
        matches!(self.kind, Held::Days(..))
    }

    fn is_by_hours(&self) -> bool {
        matches!(self.kind, Held::Free(..) | Held::Event(..) | Held::End(..))
    }

    pub fn times(&self) -> Stretch {
        (self.start, self.end)
    }

    /// The pointer is over this minute of `day`.
    fn follow(&mut self, day: NaiveDate, minute: f32) {
        let least = chrono::Duration::minutes(LEAST.into());
        match &self.kind {
            Held::Free(day, from) => {
                let (a, b) = (quarter(from.min(minute)), quarter(from.max(minute)));
                self.start = minute_of(*day, a.min(layout::DAY - LEAST));
                // The clocks may go forward in between.
                self.end = minute_of(*day, b).max(self.start + least);
            }
            Held::Event(_, days, grip) => {
                let length = self.end - self.start;
                let minute = minute + *days as f32 * layout::DAY as f32 - grip;
                let start = quarter(minute).min(layout::DAY - LEAST);
                self.start = minute_of(days_away(day, -days), start);
                self.end = self.start + length;
            }
            Held::End(_, last) => {
                self.end = minute_of(*last, quarter(minute)).max(self.start + least);
            }
            Held::Days(_, from, (start, end)) => {
                let by = (day - *from).num_days();
                (self.start, self.end) = (days_later(*start, by), days_later(*end, by));
            }
            Held::Fixed(_) => {}
        }
    }
}

/// The moment `minute` minutes into `day`, by the clock on the wall.
pub fn minute_of(day: NaiveDate, minute: u32) -> DateTime<Local> {
    use chrono::TimeZone as _;
    if minute >= layout::DAY {
        return midnight(days_away(day, 1));
    }
    day.and_hms_opt(minute / 60, minute % 60, 0)
        .and_then(|time| Local.from_local_datetime(&time).earliest())
        .unwrap_or_else(|| midnight(day) + chrono::Duration::minutes(minute.into()))
}

/// The same time by the clock on the wall, `days` days later.
pub fn days_later(at: DateTime<Local>, days: i64) -> DateTime<Local> {
    use chrono::Timelike as _;
    if days == 0 {
        return at;
    }
    let minute = at.hour() * 60 + at.minute();
    minute_of(days_away(at.date_naive(), days), minute)
}

/// `times` as the start and the end of `event`: whole days when it has no hours.
pub fn whens(event: &Event, (start, end): Stretch) -> (When, When) {
    if event.start.is_day() {
        (When::Day(start.date_naive()), When::Day(end.date_naive()))
    } else {
        (When::At(start.to_utc()), When::At(end.to_utc()))
    }
}

pub fn times_said(start: DateTime<Local>, end: DateTime<Local>) -> String {
    let time = |at| when::local(at, when::TIME);
    t!("reading-event-range", start = time(start), end = time(end)).to_string()
}

/// How an event is drawn.
#[derive(Clone, Copy, PartialEq)]
enum Fill {
    Plain,
    Past,
    /// Not answered yet: a dashed edge.
    Waiting,
    Maybe,
    /// Its card is open, or it is being dragged.
    Open,
}

/// An event's background, and its edge at the left.
fn fill(t: &Theme, tone: Hsla, fill: Fill) -> (Hsla, Hsla) {
    let wash = |part: f32| mixed(t.surface, tone, part);
    match fill {
        Fill::Plain => (wash(0.16), tone),
        Fill::Past => (wash(0.07), wash(0.45)),
        Fill::Waiting | Fill::Maybe => (wash(0.06), tone),
        Fill::Open => (wash(0.3), tone),
    }
}

impl Nimbra {
    fn hours_of(&self, place: Where) -> (&Hours, f32) {
        match place {
            Where::Page => (&self.calendar.page_hours, hour_in(place)),
            Where::Panel => (&self.calendar.panel.hours, hour_in(place)),
        }
    }

    pub(super) fn days_in(&self, place: Where) -> Vec<NaiveDate> {
        match place {
            Where::Page => self.calendar.days(),
            Where::Panel => vec![self.calendar.panel.day()],
        }
    }

    /// The hours of `days`, with what is on them.
    pub(super) fn hours_grid(
        &self,
        t: &Theme,
        days: &[NaiveDate],
        look: Look,
        cx: &mut Context<Self>,
    ) -> Div {
        let (hours, _) = self.hours_of(look.place);
        hours.settle(look.hour);
        let shown = self.on_days_held(look.place, days);
        let today = self.calendar.today();
        let now = self.calendar.now();
        let minute_now = {
            use chrono::Timelike as _;
            now.hour() * 60 + now.minute()
        };
        let y = |minute: u32| minute as f32 / 60. * look.hour + TOP;
        let shows_now = days.contains(&today);
        // The panel beside the mail is too narrow for a second time zone.
        let clock = self.calendar.prefs.second_clock();
        let beside = clock.filter(|_| look.names);
        let beside = beside.and_then(|clock| Beside::on(clock, days, today));
        let beside = beside.as_ref();
        let other_names = beside.map(|beside| {
            let name = |hour: u32| {
                mono(beside.hour_name(hour), t.text2)
                    .text_size(dp(9.5))
                    .absolute()
                    .right(dp(9.))
                    .top(dp(y(hour * 60) - 7.))
            };
            div()
                .relative()
                .flex_none()
                .w(dp(zones::WIDTH))
                .h_full()
                .bg(t.surface)
                .children((0..24).map(name))
        });
        let names = (0..24u32)
            // The time now is written over the hour it is next to.
            .filter(|hour| !shows_now || (hour * 60).abs_diff(minute_now) > 17)
            .map(|hour| {
                mono(when::hour_name(hour), t.text3)
                    .text_size(dp(9.5))
                    .absolute()
                    .right(dp(9.))
                    .top(dp(y(hour * 60) - 7.))
            });
        let now_name = shows_now.then(|| {
            div()
                .absolute()
                .right(dp(5.))
                .top(dp(y(minute_now) - 9.))
                .px(dp(5.))
                .py(dp(2.))
                .rounded(dp(5.))
                .bg(accent())
                .child(
                    mono(when::beside_hours(now), crate::theme::primary_words())
                        .text_size(dp(9.5))
                        .whitespace_nowrap(),
                )
        });
        let lines = (0..24).map(|hour| {
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(dp(y(hour * 60)))
                .h(px(1.))
                .bg(t.border)
        });
        let measured = hours.lanes.clone();
        let offered = self.times_for_all().unwrap_or_default();
        let lanes = div()
            .relative()
            .flex()
            .flex_1()
            .min_w(dp(0.))
            .h_full()
            .id("calendar-lanes")
            .when(self.plan_on(look.place).is_some(), |d| {
                let place = look.place;
                d.cursor_pointer()
                    .on_mouse_move(cx.listener(move |this, event: &MouseMoveEvent, _, cx| {
                        let aimed = this.aim_plan(place, event.position);
                        this.aim_at(aimed, cx)
                    }))
                    .on_scroll(cx.listener(|this, _, _, cx| this.aim_at(None, cx)))
                    .on_hover(cx.listener(|this, over: &bool, _, cx| {
                        if !over {
                            this.aim_at(None, cx)
                        }
                    }))
            })
            .child(
                gpui::canvas(
                    move |mut bounds, _, _| {
                        let top = crate::ui::to_screen(TOP);
                        bounds.origin.y += top;
                        measured.set(Some(bounds));
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            )
            .children(days.iter().enumerate().map(|(column, day)| {
                let place = look.place;
                div()
                    .id(("calendar-lane", column))
                    .relative()
                    .flex_1()
                    .min_w(dp(0.))
                    .h_full()
                    .border_l_1()
                    .border_color(t.border)
                    .when(days.len() > 1 && is_weekend(*day), |d| {
                        d.bg(t.text.opacity(0.022))
                    })
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                            this.press_free_time(place, event.position, cx)
                        }),
                    )
                    .children(self.day_blocks(t, &shown, (column, *day), look, &offered, cx))
                    .when(*day == today, |d| d.child(now_line(t, y(minute_now))))
            }));
        let sheet = div()
            .relative()
            .flex()
            .flex_none()
            .w_full()
            .h(dp(24. * look.hour + TOP))
            .children(lines)
            .children(other_names)
            .child(
                div()
                    .relative()
                    .flex_none()
                    .w(dp(GUTTER))
                    .h_full()
                    .bg(t.surface)
                    .children(names)
                    .children(now_name),
            )
            .child(lanes);
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h(dp(0.))
            .min_w(dp(0.))
            .when(look.names, |d| d.child(self.day_names(t, days, beside, cx)))
            .children(self.zone_change(t, beside))
            .children(self.long_events(t, &shown, look, beside.is_some(), cx))
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h(dp(0.))
                    .child(
                        div()
                            .id(match look.place {
                                Where::Page => "calendar-hours",
                                Where::Panel => "day-hours",
                            })
                            .track_scroll(&hours.scroll)
                            .flex_1()
                            .min_h(dp(0.))
                            .overflow_y_scroll()
                            .child(sheet),
                    )
                    .child(crate::scrollbars::bar(t, &hours.scroll)),
            )
    }

    /// "Mon 21", over each column: a click shows that day alone.
    fn day_names(
        &self,
        t: &Theme,
        days: &[NaiveDate],
        beside: Option<&Beside>,
        cx: &mut Context<Self>,
    ) -> Div {
        use chrono::Datelike as _;
        let today = self.calendar.today();
        let first = days.first().copied().unwrap_or(today);
        let zone = layout::zone_said(minute_of(first, layout::DAY / 2));
        let hover = t.hover;
        div()
            .flex()
            .flex_none()
            .items_center()
            .h(dp(44.))
            .child(self.zone_names(t, beside, zone, cx))
            .children(days.iter().enumerate().map(|(i, &day)| {
                let is_today = day == today;
                let number = day.day().to_string();
                let ink = if is_today { t.accent_text } else { t.text3 };
                div().flex_1().min_w(dp(0.)).px(dp(4.)).child(
                    div()
                        .id(("calendar-day", i))
                        .a11y_button(when::day(day, when::FULL_DAY))
                        .flex()
                        .items_center()
                        .gap(dp(7.))
                        .h(dp(32.))
                        .px(dp(7.))
                        .rounded(dp(8.))
                        .cursor_pointer()
                        .hover(move |s| s.bg(hover))
                        .press(t)
                        .text_color(ink)
                        .child(short_weekday(day))
                        .child(
                            div()
                                .text_size(dp(15.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .map(|d| {
                                    if is_today {
                                        d.flex()
                                            .items_center()
                                            .justify_center()
                                            .size(dp(26.))
                                            .rounded_full()
                                            .text_size(dp(14.))
                                            .bg(accent())
                                            .text_color(crate::theme::primary_words())
                                    } else if is_weekend(day) {
                                        d.text_color(t.text3)
                                    } else {
                                        d.text_color(t.text)
                                    }
                                })
                                .child(number),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.calendar.turn_page(cx);
                            this.set_calendar_span(Span::Day, cx);
                            this.show_day(day, cx);
                        })),
                )
            }))
    }

    /// Events of whole days, in rows over the hours.
    fn long_events(
        &self,
        t: &Theme,
        shown: &OnDays,
        look: Look,
        beside: bool,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        const ROW: f32 = 26.;
        let days = &shown.days;
        let events = shown
            .long()
            .map(|event| (Some(event), layout::days_of(event)));
        let busy = shown.busy_spans().into_iter().map(|span| (None, span));
        let (long, spans): (Vec<Option<&Event>>, Vec<_>) = events.chain(busy).unzip();
        let bars = layout::bars(&spans, days);
        let rows = bars.iter().flatten().map(|bar| bar.row + 1).max();
        if rows.is_none() && !look.names {
            return None;
        }
        let gutter = GUTTER + if beside { zones::WIDTH } else { 0. };
        let count = days.len() as f32;
        let placed = long.into_iter().zip(bars).enumerate();
        let placed: Vec<AnyElement> = placed
            .filter_map(|(i, (event, bar))| {
                let bar = bar?;
                Some(
                    div()
                        .absolute()
                        .left(relative(bar.first as f32 / count))
                        .w(relative(bar.columns as f32 / count))
                        .top(dp(bar.row as f32 * ROW))
                        .h(dp(ROW - 2.))
                        .px(dp(4.))
                        .child(match event {
                            Some(event) => self
                                .long_event(t, event, i, look.place, bar.first, cx)
                                .into_any_element(),
                            None => busy_bar(t).into_any_element(),
                        })
                        .into_any_element(),
                )
            })
            .collect();
        Some(
            div()
                .flex()
                .flex_none()
                .pb(dp(5.))
                .border_b_1()
                .border_color(t.border)
                .child(div().flex_none().w(dp(gutter)))
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .min_w(dp(0.))
                        .h(dp(rows.unwrap_or(0) as f32 * ROW))
                        .children(placed),
                ),
        )
    }

    fn long_event(
        &self,
        t: &Theme,
        event: &Event,
        i: usize,
        place: Where,
        column: usize,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let key = EventKey::of(event);
        let tone = self.event_color(t, event);
        let open = self.calendar.card.as_ref() == Some(&key);
        let waiting = event.answer == Some(Answer::Waiting);
        let past = event.end.moment() <= self.calendar.now();
        let (bg, _) = fill(
            t,
            tone,
            match () {
                _ if open => Fill::Open,
                _ if past => Fill::Past,
                _ if waiting => Fill::Waiting,
                _ => Fill::Plain,
            },
        );
        let ink = if past && !open { t.text3 } else { t.text };
        div()
            .id((
                match place {
                    Where::Page => "calendar-long",
                    Where::Panel => "day-long",
                },
                i,
            ))
            .debug_selector(|| format!("event {}", event.title))
            .a11y_button(event.title.clone())
            .aria_description(t!("reading-event-all-day"))
            .relative()
            .flex()
            .items_center()
            .gap(dp(6.))
            .size_full()
            .px(dp(8.))
            .rounded(dp(6.))
            .bg(bg)
            .cursor_pointer()
            .press_soft()
            .when(waiting, |d| d.border_1().border_dashed().border_color(tone))
            .child(div().flex_none().size(dp(6.)).rounded_full().bg(tone))
            .child(
                div()
                    .min_w(dp(0.))
                    .truncate()
                    .text_size(dp(12.))
                    .text_color(readable_text_on(ink, bg, t.dark))
                    .child(event.title.clone()),
            )
            .on_mouse_down(MouseButton::Left, self.grab(place, &key, Part::Whole, cx))
            .on_click(cx.listener({
                let key = key.clone();
                move |this, _, _, cx| this.click_event(key.clone(), cx)
            }))
            .children(self.popover_of(t, &key, place, column, cx))
    }

    /// The events shown on `days`, by their start.
    pub(super) fn shown_events(&self, days: &[NaiveDate]) -> Vec<Event> {
        let (Some(&first), Some(&last)) = (days.first(), days.last()) else {
            return Vec::new();
        };
        let (from, to) = (midnight(first), midnight(days_away(last, 1)));
        self.in_calendar_view(|book, view| {
            book.shown(view, from, to).into_iter().cloned().collect()
        })
    }

    /// What there is on `days`, as the calendar is looked at now.
    pub(super) fn on_days(&self, days: &[NaiveDate]) -> OnDays {
        let first = days.first().copied().unwrap_or(self.calendar.day);
        let last = days.last().copied().unwrap_or(first);
        let (from, to) = (midnight(first), midnight(days_away(last, 1)));
        self.in_calendar_view(|book, view| OnDays {
            days: days.to_vec(),
            events: book.shown(view, from, to).into_iter().cloned().collect(),
            busy: book.busy(view, from, to),
            busy_days: book.busy_days(view, from, to),
        })
    }

    /// The same, with an event held by whole days where it would land.
    pub(super) fn on_days_held(&self, place: Where, days: &[NaiveDate]) -> OnDays {
        let mut shown = self.on_days(days);
        let drag = self.calendar.drag.as_ref();
        let drag = drag.filter(|drag| drag.moved && drag.is_by_days() && drag.place == place);
        if let Some((drag, key)) = drag.and_then(|drag| Some((drag, drag.event()?))) {
            for event in shown.events.iter_mut().filter(|event| key.is(event)) {
                (event.start, event.end) = whens(event, drag.times());
            }
            shown.events.sort_by_key(|event| event.start.moment());
        }
        shown
    }

    fn day_blocks(
        &self,
        t: &Theme,
        shown: &OnDays,
        (column, day): (usize, NaiveDate),
        look: Look,
        offered: &[Stretch],
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let drag = self
            .calendar
            .drag
            .as_ref()
            .filter(|drag| drag.moved && drag.is_by_hours() && drag.place == look.place);
        let dragged = drag.and_then(Drag::event);
        // Side by side with what is hidden too: that the user is busy is seen beside.
        let mut times: Vec<(Option<&Event>, (u32, u32))> = shown
            .events
            .iter()
            .filter(|event| !layout::is_long(event))
            .filter(|event| !dragged.is_some_and(|key| key.is(event)))
            .filter(|event| !self.is_covered(look.place, event))
            .filter_map(|event| {
                let minutes = minutes_in(day, event.start.moment(), event.end.moment())?;
                Some((Some(event), minutes))
            })
            .collect();
        times.extend(shown.busy_hours(day).map(|minutes| (None, minutes)));
        let minutes: Vec<_> = times
            .iter()
            // As tall as it is drawn, a short event may reach into the next.
            .map(|(_, (from, to))| (*from, (*to).max(from + LEAST)))
            .collect();
        let places = layout::arrange(&minutes);
        let ended = |to: u32| minute_of(day, to) <= self.calendar.now();
        let planning = self.plan_on(look.place).is_some();
        let blocks: Vec<AnyElement> = times
            .iter()
            .zip(places)
            .enumerate()
            .map(|(i, ((event, (_, to)), place))| match event {
                Some(event) => self
                    .event_block(t, event, i, place, (column, day, shown), look, cx)
                    .into_any_element(),
                None => busy_block(t, place, look.hour, ended(*to))
                    // The meetings being moved are what is looked at.
                    .when(planning && !ended(*to), |d| d.opacity(BEHIND))
                    // Not free time: a press on it starts nothing, but for a meeting being
                    // moved, which may go there.
                    .when(!planning, |d| {
                        d.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    })
                    .into_any_element(),
            })
            .collect();
        let events = div()
            .absolute()
            .top_0()
            .bottom_0()
            .left_0()
            .right(dp(match self.has_guests_on(look.place) {
                true => FACES_EDGE,
                false => FREE_EDGE,
            }))
            .children(blocks);
        let (mut blocks, faces) = self.guests_on(t, day, column, look.place);
        blocks.push(events.into_any_element());
        blocks.extend(faces);
        blocks.extend(self.offered_blocks(t, offered, day, look.place, cx));
        blocks.extend(self.plan_blocks(t, day, look, cx));
        blocks.extend(self.aimed_block(t, day, look));
        blocks.extend(self.draft_block(t, day, column, look, cx));
        if let Some(drag) = drag
            && let Some(minutes) = minutes_in(day, drag.start, drag.end)
        {
            blocks.push(self.dragged_block(t, drag, minutes, look.hour));
        }
        blocks
    }

    #[allow(clippy::too_many_arguments)]
    fn event_block(
        &self,
        t: &Theme,
        event: &Event,
        i: usize,
        at: Place,
        (column, day, shown): (usize, NaiveDate, &OnDays),
        look: Look,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let key = EventKey::of(event);
        let calendar = self.calendar.book.calendar_of(event);
        let tone = self.event_color(t, event);
        let open = self.calendar.card.as_ref() == Some(&key);
        let past = event.end.moment() <= self.calendar.now();
        let waiting = event.answer == Some(Answer::Waiting);
        let asked = self.calendar.asked_of(event);
        let kind = match event.answer {
            _ if open => Fill::Open,
            _ if past => Fill::Past,
            Some(Answer::Waiting) => Fill::Waiting,
            Some(Answer::Maybe) => Fill::Maybe,
            _ => Fill::Plain,
        };
        let (bg, edge) = fill(t, tone, kind);
        let (ink, ink2) = if past && !open {
            (t.text3, t.text3)
        } else {
            (t.text, t.text2)
        };
        let (ink, ink2) = (
            readable_text_on(ink, bg, t.dark),
            readable_text_on(ink2, bg, t.dark),
        );
        let height = height_of(at, look.hour);
        let one_line = height < ONE_LINE;
        let alone = at.lanes == 1;
        // In a narrow column the title comes before the rest.
        let roomy = look.place == Where::Panel
            || self.calendar_room() / shown.days.len() as f32 >= ROOMY_COLUMN;
        // Side by side in one, a "…" would leave no room for a single letter.
        let tight = !alone && !roomy;
        let (start, end) = (event.start.moment(), event.end.moment());
        let times = times_said(start, end);
        let marks: Vec<&'static str> = [
            event.series.is_some().then_some("repeat"),
            (event.series.is_none() && event.join.is_some()).then_some("video"),
        ]
        .into_iter()
        .flatten()
        .collect();
        let space = self.space_mark_of(event);
        let under = if let Some(asked) = asked {
            t!(
                "calendar-asked-to-move",
                time = when::local(asked, when::WEEKDAY_TIME)
            )
            .to_string()
        } else if waiting {
            if alone && roomy {
                format!("{times} · {}", t!("calendar-not-answered"))
            } else {
                t!("calendar-not-answered").to_string()
            }
        } else if alone && roomy && !event.place.is_empty() {
            format!("{times} · {}", event.place)
        } else if roomy {
            times.clone()
        } else {
            when::local(start, when::TIME)
        };
        let said = spoken_join(
            [
                Some(when::day(start.date_naive(), when::FULL_DAY)),
                Some(times),
                (!event.place.is_empty()).then(|| event.place.clone()),
                waiting.then(|| t!("calendar-not-answered").to_string()),
                calendar.map(|calendar| self.calendar.prefs.calendar_name(calendar).to_string()),
            ]
            .into_iter()
            .flatten(),
        );
        let title = title_of(event);
        let editable = calendar.is_some_and(|calendar| event.editable(calendar));
        let grab = |part: Part| self.grab(look.place, &key, part, cx);
        let ends_here = minutes_in(days_away(day, 1), start, end).is_none();
        let mark = |name: &str| icon(name, 13., ink2);
        let of_space = |space: &crate::settings::Space| {
            div()
                .flex_none()
                .child(super::super::spaces::space_glyph(space, 13., ink2))
        };
        block(at, look.hour)
            // Where a meeting being moved was: it is drawn where it goes too.
            .when(self.leaves(look.place, event), |d| d.line_through())
            .when(
                !past && !open && self.is_behind_plan(look.place, event),
                |d| d.opacity(BEHIND),
            )
            .id((
                match look.place {
                    Where::Page => "calendar-event",
                    Where::Panel => "day-event",
                },
                column * 1000 + i,
            ))
            .debug_selector(|| format!("event {title}"))
            .a11y_button(title.clone())
            .aria_description(said)
            // A few letters of it are drawn: the rest under the pointer.
            .when(tight, |d| {
                d.tooltip(tip(
                    t.dark,
                    format!("{title} · {}", times_said(start, end)),
                    "",
                ))
            })
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, grab(Part::Whole))
            .on_click(cx.listener({
                let key = key.clone();
                move |this, click, _, cx| this.click_in_hours(look.place, key.clone(), click, cx)
            }))
            .child(
                div()
                    .relative()
                    .flex()
                    .size_full()
                    .overflow_hidden()
                    .rounded(dp(6.))
                    .bg(bg)
                    .text_color(ink)
                    .text_size(dp(12.5))
                    .line_height(dp(17.))
                    .lit_like(t, bg)
                    .map(|d| match kind {
                        Fill::Waiting => d.border_1().border_dashed().border_color(edge),
                        Fill::Open => d.border_1().border_color(edge),
                        Fill::Maybe => d.border_1().border_color(edge.opacity(0.4)),
                        _ => d,
                    })
                    .when(kind != Fill::Waiting, |d| {
                        d.child(
                            div()
                                .absolute()
                                .left_0()
                                .top_0()
                                .bottom_0()
                                .w(dp(3.))
                                .bg(edge),
                        )
                    })
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .min_w(dp(0.))
                            .pl(dp(if tight { 7. } else { 10. }))
                            .pr(dp(if tight { 2. } else { 6. }))
                            .map(|d| {
                                if one_line {
                                    d.items_center().gap(dp(6.))
                                } else {
                                    d.flex_col().py(dp(4.))
                                }
                            })
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(dp(5.))
                                    .min_w(dp(0.))
                                    .when(!one_line, |d| d.w_full())
                                    .child(
                                        div()
                                            .min_w(dp(0.))
                                            .map(|d| cut(d, tight))
                                            .font_weight(FontWeight::MEDIUM)
                                            .when(asked.is_some(), |d| d.line_through())
                                            .child(title),
                                    )
                                    .when(!one_line, |d| d.child(div().flex_1()))
                                    .when(!one_line, |d| {
                                        let space = space.as_ref().filter(|_| roomy);
                                        d.children(space.map(of_space)).when(alone && roomy, |d| {
                                            d.children(marks.iter().map(|name| mark(name)))
                                        })
                                    }),
                            )
                            .map(|d| {
                                if one_line {
                                    d.when(alone && roomy, |d| {
                                        d.child(
                                            meta(when::local(start, when::TIME), ink2).flex_none(),
                                        )
                                        .child(div().flex_1())
                                        .children(space.as_ref().map(of_space))
                                        .children(marks.iter().map(|name| mark(name)))
                                    })
                                } else {
                                    d.child(meta(under, ink2).w_full().map(|d| cut(d, tight)))
                                }
                            }),
                    ),
            )
            // Its end, to make it longer or shorter.
            .when(editable && !one_line && ends_here, |d| {
                d.child(
                    div()
                        .id("end")
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .h(dp(6.))
                        .cursor_ns_resize()
                        .on_mouse_down(MouseButton::Left, grab(Part::End)),
                )
            })
            .children(
                shown
                    .opens_on(event, day)
                    .then(|| self.popover_of(t, &key, look.place, column, cx))
                    .flatten(),
            )
    }

    /// The icon of the Space an event is from, while every Space shows: only for one that is
    /// not the first, or not the one whose mail is shown.
    fn space_mark_of(&self, event: &Event) -> Option<crate::settings::Space> {
        if self.calendar_view_id() != ALL_SPACES || !self.spaces_shown() {
            return None;
        }
        let usual = if self.calendar.open {
            self.settings.spaces.first().map(|space| space.id.as_str())
        } else {
            Some(self.settings.active_space_id())
        };
        let spaces = self.calendar_spaces();
        let of_event = spaces.get(&event.account)?;
        if usual == Some(of_event.as_str()) {
            return None;
        }
        self.settings
            .spaces
            .iter()
            .find(|space| space.id == *of_event)
            .cloned()
    }

    /// The meetings being moved, where they go: each can be dragged from there.
    fn plan_blocks(
        &self,
        t: &Theme,
        day: NaiveDate,
        look: Look,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let Some(solving) = self.plan_on(look.place) else {
            return Vec::new();
        };
        let book = &self.calendar.book;
        let kept = solving.kept(book).zip(solving.kept_at());
        let moving = book.find(&solving.moving);
        let moving = moving.map(|moving| (moving, solving.picked()));
        let moving = moving.filter(|_| !self.is_picked_in(look.place));
        let both = [(kept, false), (moving, true)];
        let aimed = self.aimed();
        both.into_iter()
            .filter_map(|(goes, picked)| {
                let (event, (start, end)) = goes?;
                let (from, to) = minutes_in(day, start, end)?;
                let drag = self.calendar.drag.as_ref().filter(|drag| drag.is_moving());
                if drag.is_some_and(|drag| drag.holds(event)) {
                    return None;
                }
                // The time under the pointer is shown in its place, not over it.
                if picked && aimed.is_some_and(|aimed| overlap(aimed, (start, end))) {
                    return None;
                }
                let title = title_of(event);
                let at = whole(from, to);
                let height = height_of(at, look.hour);
                let tone = self.event_color(t, event);
                let key = EventKey::of(event);
                let (place, this) = (look.place, cx.weak_entity());
                Some(
                    block(at, look.hour)
                        .id(("calendar-goes", usize::from(picked)))
                        .debug_selector(|| format!("goes {title}"))
                        .cursor_grab()
                        .on_mouse_down(MouseButton::Left, move |press, _, cx| {
                            cx.stop_propagation();
                            let (key, part) = (key.clone(), Part::Whole);
                            let press = |this: &mut Self, cx: &mut Context<Self>| {
                                let times = Some((start, end));
                                this.press_event(place, key, part, times, press.position, cx)
                            };
                            this.update(cx, press).ok();
                        })
                        .child(being_placed(t, tone, picked, title, (start, end), height))
                        .into_any_element(),
                )
            })
            .collect()
    }

    /// `event` is one of the meetings being moved, which goes elsewhere.
    fn leaves(&self, place: Where, event: &Event) -> bool {
        let Some(solving) = self.plan_on(place) else {
            return false;
        };
        let kept = solving.kept(&self.calendar.book);
        solving.moving.is(event) && !self.is_picked_in(place)
            || solving.kept_at().is_some() && kept.is_some_and(|kept| EventKey::of(kept).is(event))
    }

    /// `event` is not what is looked at: others are being moved.
    fn is_behind_plan(&self, place: Where, event: &Event) -> bool {
        self.plan_on(place)
            .is_some_and(|solving| !(self.is_picked_in(place) && solving.moving.is(event)))
    }

    /// Where `event` was is under where a meeting being moved goes: it is not drawn there.
    fn is_covered(&self, place: Where, event: &Event) -> bool {
        let Some(solving) = self.plan_on(place).filter(|_| self.leaves(place, event)) else {
            return false;
        };
        let was = (event.start.moment(), event.end.moment());
        let drag = self.calendar.drag.as_ref().filter(|drag| drag.is_moving());
        [
            (!self.is_picked_in(place)).then(|| solving.picked()),
            solving.kept_at(),
            self.aimed(),
            drag.map(Drag::times),
        ]
        .into_iter()
        .flatten()
        .any(|goes| overlap(was, goes))
    }

    /// The meetings being moved, when `place` is where they are.
    fn plan_on(&self, place: Where) -> Option<&Solving> {
        let solving = self.calendar.solving.as_ref()?;
        let is_there = match place {
            Where::Page => solving.shown == solve::Shown::Page,
            Where::Panel => {
                solving.shown == solve::Shown::Hours
                    || solving.shown == solve::Shown::Panel && self.calendar.panel.is_opening_ask()
            }
        };
        is_there.then_some(solving)
    }

    /// The one that moves is being given a time in the day panel: it is still where it is, and
    /// no time is picked yet.
    fn is_picked_in(&self, place: Where) -> bool {
        place == Where::Panel && self.plan_on(place).is_some()
    }

    /// The half hour under a point of the window, for the meeting being moved. None over the
    /// meetings already placed, where it is now, in the past, and under what is open.
    fn aim_plan(&self, place: Where, at: Point<Pixels>) -> Option<DateTime<Local>> {
        let solving = self.plan_on(place)?;
        if self.is_month(place)
            || self.calendar.card.is_some()
            || self.calendar.form.is_some()
            || self.calendar.drag.as_ref().is_some_and(Drag::is_moving)
        {
            return None;
        }
        let (hours, hour) = self.hours_of(place);
        let days = self.days_in(place);
        let (column, minute) = hours.at(at, days.len(), hour)?;
        let under = minute_of(days[column], (minute as u32).min(layout::DAY - 1));
        let is_picked_here = self.is_picked_in(place);
        let picked = (!is_picked_here).then(|| solving.picked());
        let placed = [picked, solving.kept_at()];
        if placed
            .into_iter()
            .flatten()
            .any(|(start, end)| start <= under && under < end)
        {
            return None;
        }
        let start = minute_of(days[column], (minute as u32).min(layout::DAY - 1) / 30 * 30);
        let moving = self.calendar.book.find(&solving.moving);
        let stays = moving.is_some_and(|moving| moving.start.moment() == start);
        let (was, till) = solving.picked();
        let there = (start, start + (till - was));
        // The other meeting that moves is there: the two never share their time.
        let mut on_kept = solving.kept_at().is_some_and(|kept| overlap(kept, there));
        if is_picked_here {
            // Nor the invitation it makes room for: there is nothing to see it by afterwards.
            let kept = solving.kept(&self.calendar.book);
            let met = solving.met_at(&self.calendar.book, there);
            on_kept |= met
                .zip(kept)
                .is_some_and(|(met, kept)| met.is_copy_of(kept));
        }
        (start >= self.calendar.now() && !stays && !on_kept).then_some(start)
    }

    fn aim_at(&mut self, aimed: Option<DateTime<Local>>, cx: &mut Context<Self>) {
        if self.calendar.aimed != aimed {
            self.calendar.aimed = aimed;
            cx.notify();
        }
    }

    /// The time under the pointer, while it shows.
    fn aimed(&self) -> Option<Stretch> {
        let solving = self.plan_on(self.shown_place())?;
        let start = self.calendar.aimed?;
        let is_covered = self.calendar.card.is_some()
            || self.calendar.form.is_some()
            || self.calendar.drag.as_ref().is_some_and(Drag::is_moving);
        let (was, till) = solving.picked();
        (!is_covered).then(|| (start, start + (till - was)))
    }

    /// Under the pointer, the time a click gives the meeting being moved, and whether it is
    /// free.
    fn aimed_block(&self, t: &Theme, day: NaiveDate, look: Look) -> Option<AnyElement> {
        let solving = self.plan_on(look.place)?;
        let there = self.aimed()?;
        let start = there.0;
        let (from, to) = minutes_in(day, there.0, there.1)?;
        let met = solving.met_at(&self.calendar.book, there);
        let said = match met {
            Some(met) if self.calendar_shows(met) && !met.private => {
                format!("{} · {}", t!("calendar-busy"), title_of(met))
            }
            Some(_) => t!("calendar-busy").to_string(),
            None if !self.knows_calendar_between(there) => String::new(),
            None => t!("calendar-free").to_string(),
        };
        // Beside the mail it is the meeting itself that follows the pointer.
        if met.is_none() && self.is_picked_in(look.place) {
            let moving = self.calendar.book.find(&solving.moving)?;
            let at = whole(from, to);
            let height = height_of(at, look.hour);
            return Some(
                block(at, look.hour)
                    .debug_selector(|| "calendar-aimed".into())
                    .child(being_placed(
                        t,
                        t.violet,
                        true,
                        title_of(moving),
                        there,
                        height,
                    ))
                    .into_any_element(),
            );
        }
        let tone = if met.is_some() { t.amber } else { t.violet };
        let bg = mixed(t.surface, tone, 0.18);
        let at = whole(from, to);
        let one_line = height_of(at, look.hour) < ONE_LINE;
        Some(
            block(at, look.hour)
                .debug_selector(|| "calendar-aimed".into())
                .child(
                    div()
                        .flex()
                        .map(|d| {
                            if one_line {
                                d.items_center().gap(dp(6.))
                            } else {
                                d.flex_col().py(dp(3.))
                            }
                        })
                        .size_full()
                        .px(dp(10.))
                        .overflow_hidden()
                        .rounded(dp(6.))
                        .bg(bg)
                        .border_1()
                        .border_color(tone)
                        .text_size(dp(12.5))
                        .line_height(dp(17.))
                        .text_color(t.text)
                        .child(
                            div()
                                .flex_none()
                                .font_weight(FontWeight::MEDIUM)
                                .child(when::local(start, when::TIME)),
                        )
                        .child(
                            meta(said, readable_text_on(tone, bg, t.dark))
                                .min_w(dp(0.))
                                .truncate(),
                        ),
                )
                .into_any_element(),
        )
    }

    /// The event being written, where it would be.
    fn draft_block(
        &self,
        t: &Theme,
        day: NaiveDate,
        column: usize,
        look: Look,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let form = self.calendar.form.as_ref()?;
        let (start, end) = form.times()?;
        let (from, to) = minutes_in(day, start, end)?;
        let calendar = self.calendar.book.calendars.iter().find(|c| form.is_on(c));
        let tone = self.color_or(t, form.color, calendar);
        let title = form.title_or_new(cx);
        let is_beside = look.place == Where::Page && self.form_apart().is_none();
        let host =
            (day == start.date_naive() && is_beside).then(|| self.form_popover(t, column, cx));
        let height = height_of(whole(from, to), look.hour);
        let is_over = self.calendar.book.events.iter().any(|event| {
            let is_itself = form.event().is_some_and(|own| EventKey::of(own).is(event));
            let there = (event.start.moment(), event.end.moment());
            !is_itself && !layout::is_long(event) && overlap(there, (start, end))
        });
        Some(
            block(whole(from, to), look.hour)
                // Over others, it leaves their start in sight.
                .when(is_over, |d| d.left(relative(0.35)).w(relative(0.65)))
                .id("calendar-draft")
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                // Someone else's meeting stays where it is: only its reminder is written.
                .when(!form.is_only_reminder(), |d| {
                    let taken = self.is_someone_busy();
                    d.child(
                        being_placed(t, tone, false, title, (start, end), height)
                            .when(taken, |d| d.border_color(t.amber)),
                    )
                })
                .children(host)
                .into_any_element(),
        )
    }

    fn dragged_block(
        &self,
        t: &Theme,
        drag: &Drag,
        (from, to): (u32, u32),
        hour: f32,
    ) -> AnyElement {
        let (start, end) = drag.times();
        let event = drag.event().and_then(|key| self.calendar.book.find(key));
        let tone = event.map_or(t.violet, |event| self.event_color(t, event));
        let title = event.map_or_else(|| t!("calendar-new-event"), title_of);
        let height = height_of(whole(from, to), hour);
        block(whole(from, to), hour)
            .cursor_grabbing()
            .child(being_placed(t, tone, false, title, (start, end), height))
            .into_any_element()
    }

    fn press_free_time(&mut self, place: Where, at: Point<Pixels>, cx: &mut Context<Self>) {
        let (hours, hour) = self.hours_of(place);
        let days = self.days_in(place);
        let Some((column, minute)) = hours.at(at, days.len(), hour) else {
            return;
        };
        // What was written is not lost to a click beside it.
        if place != Where::Page && self.stop_editing_ask(cx) {
            return;
        }
        let is_over = self.calendar.card.is_some() || self.calendar.form.is_some();
        if !is_over && self.plan_on(place).is_some() {
            if let Some(start) = self.aim_plan(place, at) {
                self.place_at(start, cx);
            }
            return;
        }
        let day = days[column];
        let half_hour = (minute / 30.).floor() as u32 * 30;
        let start = minute_of(day, half_hour.min(layout::DAY - LEAST));
        // With the hours of its guests in sight, a click puts the event being written there.
        let form = self.calendar.form.as_ref();
        // So does one beside an event in the pane next to the day, which hides nothing of it.
        if form.is_some_and(|f| {
            let in_pane = place == Where::Panel && f.times().is_some() && !f.is_only_reminder();
            f.place == place && (in_pane || (f.has_guests() && f.is_started(cx)))
        }) {
            return self.put_form_at(start, cx);
        }
        // A click beside what is open puts it away, and does nothing else.
        if is_over {
            if !self
                .calendar
                .form
                .as_ref()
                .is_some_and(|form| form.is_started(cx))
            {
                self.calendar.close_over();
                self.pending_focus = Some(self.focus.clone());
                cx.notify();
            }
            return;
        }
        self.calendar.drag = Some(Drag {
            place,
            kind: Held::Free(day, minute),
            from: at,
            at,
            moved: false,
            scrolling: None,
            start,
            end: (start + chrono::Duration::minutes(CLICKED)).min(midnight(days_away(day, 1))),
        });
    }

    /// The press on an event, or on its end, that may drag it.
    fn grab(
        &self,
        place: Where,
        key: &EventKey,
        part: Part,
        cx: &Context<Self>,
    ) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + use<> {
        let (key, this) = (key.clone(), cx.weak_entity());
        move |press, _, cx| {
            cx.stop_propagation();
            let press = |this: &mut Self, cx: &mut Context<Self>| {
                this.press_event(place, key.clone(), part, None, press.position, cx)
            };
            this.update(cx, press).ok();
        }
    }

    /// The press on an event's name in a month.
    pub(super) fn grab_in_month(
        &self,
        key: &EventKey,
        cx: &Context<Self>,
    ) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + use<> {
        self.grab(Where::Page, key, Part::Whole, cx)
    }

    /// A click on an event opens its card, but for the one that ends a drag: it comes before
    /// what is dragged lands.
    pub(super) fn click_event(&mut self, key: EventKey, cx: &mut Context<Self>) {
        if !self.calendar.drag.as_ref().is_some_and(Drag::is_moving) {
            self.toggle_event_card(key, cx)
        }
    }

    /// A click on an event in the hours. While a meeting is being moved, the pointer puts it
    /// there, and only the keyboard opens the card.
    fn click_in_hours(
        &mut self,
        place: Where,
        key: EventKey,
        click: &gpui::ClickEvent,
        cx: &mut Context<Self>,
    ) {
        let is_dragged = self.calendar.drag.as_ref().is_some_and(Drag::is_moving);
        if is_dragged || !matches!(click, gpui::ClickEvent::Mouse(_)) {
            return self.click_event(key, cx);
        }
        match self.aim_plan(place, click.position()) {
            Some(start) => {
                self.calendar.drag = None;
                self.place_at(start, cx)
            }
            None if self.is_picked_in(place) => {}
            None => self.click_event(key, cx),
        }
    }

    /// Where a meeting at `time` is drawn in the day panel, in the window.
    pub(super) fn place_in_panel(&self, (start, end): Stretch) -> Option<Bounds<Pixels>> {
        let (hours, hour) = self.hours_of(Where::Panel);
        let lanes = hours.lanes.get()?;
        let (from, to) = minutes_in(self.calendar.panel.day(), start, end)?;
        let at = whole(from, to);
        let y = crate::ui::to_screen(from as f32 / 60. * hour);
        Some(Bounds {
            origin: point(lanes.left(), lanes.top() + y),
            size: gpui::size(lanes.size.width, crate::ui::to_screen(height_of(at, hour))),
        })
    }

    fn is_month(&self, place: Where) -> bool {
        place == Where::Page && self.calendar.prefs.span == Span::Month
    }

    /// The day under a point of the window, in a month or over the hours.
    fn day_under(&self, place: Where, at: Point<Pixels>) -> Option<NaiveDate> {
        let days = self.days_in(place);
        if self.is_month(place) {
            let cells = self.calendar.month_cells.get()?;
            let part = |along: Pixels, whole: Pixels, count: usize| {
                let n = (along / whole * count as f32).floor();
                n.clamp(0., count as f32 - 1.) as usize
            };
            let column = part(at.x - cells.left(), cells.size.width, 7);
            let row = part(at.y - cells.top(), cells.size.height, days.len() / 7);
            return days.get(row * 7 + column).copied();
        }
        let (hours, hour) = self.hours_of(place);
        let (column, _) = hours.at(at, days.len(), hour)?;
        days.get(column).copied()
    }

    /// The day of the month that what is dragged is over.
    pub(super) fn month_day_held_over(&self) -> Option<NaiveDate> {
        let drag = self.calendar.drag.as_ref()?;
        (drag.moved && self.is_month(drag.place))
            .then(|| self.day_under(drag.place, drag.at))
            .flatten()
    }

    fn press_event(
        &mut self,
        place: Where,
        key: EventKey,
        part: Part,
        // Where it goes already, when that is what is pressed.
        times: Option<Stretch>,
        at: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        let calendar = &self.calendar;
        // What is being written elsewhere would be lost.
        if calendar.form.as_ref().is_some_and(|f| f.is_started(cx)) {
            return;
        }
        let Some(event) = calendar.book.find(&key) else {
            return;
        };
        if self.is_calendar_event_leaving(event) {
            // It can be in a moment: what is in the way does not wait for its Undo.
            let waits = calendar.sync.outbox.held_in_the_way(event);
            if let Some(serial) = waits {
                self.send_calendar_now(serial, cx);
            }
            return;
        }
        let solving = calendar.solving.as_ref();
        let moving = solving.is_some_and(|solving| {
            let kept = solving
                .keep
                .as_ref()
                .filter(|_| solving.kept_at().is_some());
            solving.moving == key || kept.is_some_and(|(kept, _)| *kept == key)
        });
        let (start, end) = times.unwrap_or((event.start.moment(), event.end.moment()));
        let days = self.days_in(place);
        let by_days = layout::is_long(event) || self.is_month(place);
        // Over a single day's hours there is no other day to go to.
        if by_days && days.len() == 1 {
            return;
        }
        // A meeting someone else organizes is put elsewhere to ask them for it.
        let kind = if !moving && !self.is_editable(event) && !self.can_move(event) {
            let why = self.nobody_to_ask(event);
            Held::Fixed(why.unwrap_or_else(|| t!("calendar-change-refused")))
        } else if by_days {
            let Some(day) = self.day_under(place, at) else {
                return;
            };
            Held::Days(key, day, (start, end))
        } else {
            let (hours, hour) = self.hours_of(place);
            let Some((column, minute)) = hours.at(at, days.len(), hour) else {
                return;
            };
            let day = days[column];
            match part {
                Part::Whole => {
                    use chrono::Timelike as _;
                    let later = (day - start.date_naive()).num_days();
                    let starts = start.hour() * 60 + start.minute();
                    let grip = later as f32 * layout::DAY as f32 + minute - starts as f32;
                    Held::Event(key, later, grip)
                }
                Part::End => Held::End(key, day),
            }
        };
        self.calendar.drag = Some(Drag {
            place,
            kind,
            from: at,
            at,
            moved: false,
            scrolling: None,
            start,
            end,
        });
    }

    /// The pointer moved over the calendar, with the button held or not.
    pub(super) fn drag_calendar(
        &mut self,
        place: Where,
        event: &MouseMoveEvent,
        cx: &mut Context<Self>,
    ) {
        let Some(mut drag) = self.calendar.drag.take().filter(|d| d.place == place) else {
            return;
        };
        if event.pressed_button != Some(MouseButton::Left) {
            // Let go outside the window.
            cx.notify();
            return;
        }
        drag.at = event.position;
        let gone = event.position - drag.from;
        let far = from_screen(gone.x.abs()).max(from_screen(gone.y.abs()));
        if !drag.moved && far >= DRAG_FROM {
            drag.moved = true;
            if let Held::Fixed(why) = &drag.kind {
                self.notice = Some(why.clone());
                cx.notify();
            }
            // Its card was about where it was.
            self.calendar.card = None;
            self.calendar.deleting = false;
        }
        self.calendar.drag = Some(drag);
        self.follow_pointer(cx);
        self.scroll_under_pointer(cx);
    }

    /// Puts what is dragged where the pointer is.
    fn follow_pointer(&mut self, cx: &mut Context<Self>) {
        let drag = self.calendar.drag.as_ref();
        let Some(drag) = drag.filter(|drag| drag.moved) else {
            return;
        };
        let to = if drag.is_by_days() {
            self.day_under(drag.place, drag.at).map(|day| (day, 0.))
        } else {
            let days = self.days_in(drag.place);
            let (hours, hour) = self.hours_of(drag.place);
            let under = hours.at(drag.at, days.len(), hour);
            under.map(|(column, minute)| (days[column], minute))
        };
        if let (Some(drag), Some((day, minute))) = (&mut self.calendar.drag, to) {
            drag.follow(day, minute);
            cx.notify();
        }
    }

    /// Held near the top or the bottom of the hours, what is dragged gets to those out of
    /// view: they scroll for as long as it is there.
    fn scroll_under_pointer(&mut self, cx: &mut Context<Self>) {
        let drag = self.calendar.drag.as_ref();
        let Some(drag) = drag.filter(|d| d.moved && d.is_by_hours() && d.scrolling.is_none())
        else {
            return;
        };
        let (hours, _) = self.hours_of(drag.place);
        if !crate::edge_scroll::scrolls(&hours.scroll, drag.at.y, crate::ui::zoom()) {
            return;
        }
        let scrolling = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(FRAME).await;
                let more = this.update(cx, |this, cx| this.scroll_a_frame(cx));
                if !more.unwrap_or_default() {
                    break;
                }
            }
        });
        if let Some(drag) = &mut self.calendar.drag {
            drag.scrolling = Some(scrolling);
        }
    }

    /// One step of it. Whether there is more to come.
    fn scroll_a_frame(&mut self, cx: &mut Context<Self>) -> bool {
        // The hours were drawn since the last step: another one is under the pointer.
        self.follow_pointer(cx);
        let Some(drag) = &self.calendar.drag else {
            return false;
        };
        let (hours, _) = self.hours_of(drag.place);
        let zoom = crate::ui::zoom();
        let went = crate::edge_scroll::step(&hours.scroll, drag.at.y, zoom, FRAME);
        if went == px(0.) {
            if let Some(drag) = &mut self.calendar.drag {
                drag.scrolling = None;
            }
            return false;
        }
        cx.notify();
        true
    }

    /// The button is let go: what was dragged lands, and a plain click on free time starts
    /// an event there.
    pub(super) fn drop_calendar(&mut self, cx: &mut Context<Self>) {
        let Some(drag) = self.calendar.drag.take() else {
            return;
        };
        cx.notify();
        let times = drag.times();
        if matches!(drag.kind, Held::Free(..)) {
            self.new_event_at(times, cx);
            return;
        }
        let Some(key) = drag.event().cloned() else {
            return;
        };
        if !drag.moved {
            return;
        }
        let Some(event) = self.calendar.book.find(&key).cloned() else {
            return;
        };
        if (event.start.moment(), event.end.moment()) != times {
            self.move_event(event, times, cx);
        }
    }
}

fn overlap(one: Stretch, other: Stretch) -> bool {
    one.0 < other.1 && other.0 < one.1
}

fn now_line(t: &Theme, y: f32) -> Div {
    div()
        .absolute()
        .left(px(-1.))
        .right_0()
        .top(dp(y - 1.))
        .h(dp(2.))
        .bg(t.violet)
        .child(
            div()
                .absolute()
                .left(dp(-3.))
                .top(dp(-3.))
                .size(dp(8.))
                .rounded_full()
                .bg(t.violet),
        )
}

/// An event being drawn, dragged or written, `height` tall. `lit` is the one whose time is
/// being picked.
fn being_placed(
    t: &Theme,
    tone: Hsla,
    lit: bool,
    title: SharedString,
    (start, end): Stretch,
    height: f32,
) -> Div {
    let (bg, edge, ink, ink2) = if lit {
        let ink = crate::theme::primary_words();
        (accent(), t.violet, ink, ink)
    } else {
        let bg = mixed(t.surface, tone, 0.26);
        (bg, tone, t.text, readable_text_on(t.text2, bg, t.dark))
    };
    let one_line = height < ONE_LINE;
    let times = if one_line {
        when::local(start, when::TIME)
    } else {
        times_said(start, end)
    };
    div()
        .flex()
        .map(|d| {
            if one_line {
                d.items_center().gap(dp(6.))
            } else {
                d.flex_col().py(dp(3.))
            }
        })
        .size_full()
        .px(dp(10.))
        .overflow_hidden()
        .rounded(dp(6.))
        .bg(bg)
        .border_1()
        .border_color(edge)
        .text_color(ink)
        .shadow(vec![shadow(t.shadow, 6., 18., -4.)])
        .text_size(dp(12.5))
        .line_height(dp(17.))
        .child(
            div()
                .min_w(dp(0.))
                .when(!one_line, |d| d.w_full())
                .truncate()
                .font_weight(FontWeight::MEDIUM)
                .child(title),
        )
        .child(meta(times, ink2).map(|d| {
            if one_line {
                d.flex_none()
            } else {
                d.w_full().truncate()
            }
        }))
}

/// The lines over time taken by what is not shown.
fn hatch(t: &Theme) -> gpui::Background {
    let zoom = crate::ui::zoom();
    gpui::pattern_slash(t.border_strong, zoom * 1.5, zoom * 6.)
}

/// Whole days taken by what is not shown, above the hours.
fn busy_bar(t: &Theme) -> Div {
    div()
        .relative()
        .flex()
        .items_center()
        .size_full()
        .overflow_hidden()
        .rounded(dp(6.))
        .bg(t.surface)
        .border_1()
        .border_color(t.border_strong)
        .child(div().absolute().inset_0().bg(hatch(t)))
        .child(
            div()
                .relative()
                .mx(dp(3.))
                .px(dp(5.))
                .rounded(dp(4.))
                .bg(t.surface)
                .child(
                    meta(t!("calendar-busy"), t.text2)
                        .line_height(dp(17.))
                        .font_weight(FontWeight::MEDIUM),
                ),
        )
}

/// Time taken by what is not shown: hatched, and only "Busy".
fn busy_block(t: &Theme, at: Place, hour: f32, past: bool) -> Div {
    block(at, hour).when(past, |d| d.opacity(0.7)).child(
        div()
            .relative()
            .flex()
            .size_full()
            .overflow_hidden()
            .rounded(dp(6.))
            .bg(t.surface)
            .border_1()
            .border_color(t.border_strong)
            .child(div().absolute().inset_0().bg(hatch(t)))
            .child(
                div()
                    .relative()
                    .h(dp(17.))
                    .m(dp(3.))
                    .px(dp(5.))
                    .rounded(dp(4.))
                    .bg(t.surface)
                    .child(
                        meta(t!("calendar-busy"), t.text2)
                            .line_height(dp(17.))
                            .font_weight(FontWeight::MEDIUM),
                    ),
            ),
    )
}

/// The height of an hour in a grid.
fn hour_in(place: Where) -> f32 {
    match place {
        Where::Page => page::HOUR,
        Where::Panel => panel::HOUR,
    }
}

/// An element in a day's column, from this minute.
pub fn from_hour(place: Where, minute: u32) -> Div {
    div()
        .absolute()
        .top(dp(minute as f32 / 60. * hour_in(place) + TOP))
}

/// An element over these minutes of a day's column, from edge to edge of its hours.
pub fn over_hours(place: Where, from: u32, to: u32) -> Div {
    from_hour(place, from).h(dp((to - from) as f32 / 60. * hour_in(place)))
}

fn whole(from: u32, to: u32) -> Place {
    Place {
        from,
        to,
        lane: 0,
        lanes: 1,
    }
}

fn height_of(at: Place, hour: f32) -> f32 {
    ((at.to - at.from) as f32 / 60. * hour - 2.).max(17.)
}

/// An element at an event's place in its day's column.
fn block(at: Place, hour: f32) -> Div {
    let share = 1. / at.lanes as f32;
    div()
        .absolute()
        .left(relative(at.lane as f32 * share))
        .w(relative(share))
        .top(dp(at.from as f32 / 60. * hour + TOP + 1.))
        .h(dp(height_of(at, hour)))
        .px(dp(3.))
}

/// Words on one line, cut where they stop: with a "…", or without in a `tight` place.
fn cut(words: Div, tight: bool) -> Div {
    if tight {
        words.overflow_hidden().whitespace_nowrap()
    } else {
        words.truncate()
    }
}

/// An event's title, or what stands for one it has not, or that may not be read.
pub fn title_of(event: &Event) -> SharedString {
    if event.private && event.title.is_empty() {
        t!("calendar-busy")
    } else if event.title.trim().is_empty() {
        t!("calendar-untitled")
    } else {
        event.title.clone().into()
    }
}

/// "Mon", in the language shown.
pub fn short_weekday(day: NaiveDate) -> String {
    when::day(day, when::SHORT_WEEKDAY)
}

/// "Thu 24 · 14:00", as the columns name their days.
pub fn day_and_time(at: DateTime<Local>) -> String {
    use chrono::Datelike as _;
    let day = at.date_naive();
    format!(
        "{} {} · {}",
        short_weekday(day),
        day.day(),
        when::local(at, when::TIME)
    )
}

/// The deep accent that white words read on: today, and the time picked.
pub fn accent() -> Hsla {
    c(crate::theme::primary_button().0, 1.)
}

/// A block's own look under the pointer: its colour, a little firmer.
trait LitLike: InteractiveElement + Sized {
    fn lit_like(self, t: &Theme, bg: Hsla) -> Self {
        let lit = over(t.hover, bg);
        self.hover(move |s| s.bg(lit))
    }
}

impl LitLike for Div {}

#[cfg(test)]
mod tests {
    use super::super::book::tests::{at, event};
    use super::*;

    fn drag(kind: Held, start: DateTime<Local>, end: DateTime<Local>) -> Drag {
        Drag {
            place: Where::Page,
            kind,
            from: point(px(0.), px(0.)),
            at: point(px(0.), px(0.)),
            moved: true,
            scrolling: None,
            start,
            end,
        }
    }

    #[test]
    fn an_event_over_midnight_keeps_its_length_wherever_it_is_held() {
        let night = event(("home", "personal"), "train", at(22, 22, 0), at(23, 7, 0));
        let (start, end) = (night.start.moment(), night.end.moment());
        let day = |n| at(n, 0, 0).date_naive();
        // By its evening, an hour in: to the day after, half an hour later.
        let mut held = drag(Held::Event(EventKey::of(&night), 0, 60.), start, end);
        held.follow(day(23), 23.5 * 60.);
        assert_eq!(held.times(), (at(23, 22, 30), at(24, 7, 30)));
        // By its morning, at five: an hour earlier.
        let mut held = drag(Held::Event(EventKey::of(&night), 1, 7. * 60.), start, end);
        held.follow(day(23), 4. * 60.);
        assert_eq!(held.times(), (at(22, 21, 0), at(23, 6, 0)));
        // Its end is dragged on the day it ends.
        let mut held = drag(Held::End(EventKey::of(&night), day(23)), start, end);
        held.follow(day(23), 8. * 60.);
        assert_eq!(held.times(), (start, at(23, 8, 0)));
    }

    #[test]
    fn a_card_opens_once_from_an_event_on_two_days() {
        let night = event(("home", "personal"), "train", at(22, 22, 0), at(23, 7, 0));
        let days = |first: u32| OnDays {
            days: (first..first + 3)
                .map(|n| at(n, 0, 0).date_naive())
                .collect(),
            events: vec![night.clone()],
            busy: Vec::new(),
            busy_days: HashSet::new(),
        };
        let opens = |shown: OnDays| -> Vec<NaiveDate> {
            let days = shown.days.iter().copied();
            days.filter(|day| shown.opens_on(&night, *day)).collect()
        };
        assert_eq!(opens(days(21)), [at(22, 0, 0).date_naive()]);
        // Its first evening before the days shown: on the morning after.
        assert_eq!(opens(days(23)), [at(23, 0, 0).date_naive()]);
    }
}
