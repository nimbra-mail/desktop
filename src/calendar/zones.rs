//! A second time zone on the calendar: its hours in a column of their own beside the usual
//! ones, by day and by week. It is picked by its city, over the column or in Settings.

use gpui::ScrollHandle;
use nimbra_core::calendar::clocks::{self, Clock};
use nimbra_core::contacts::fold;

use super::*;
use crate::input::{InputEvent, TextInput};
use crate::when;

/// How wide its column is.
pub const WIDTH: f32 = 60.;
/// A row of the list, and how much of it shows at once.
const ROW: f32 = 30.;
const LIST: f32 = 240.;

/// The list of cities, open under the names of the zones.
pub struct Picking {
    input: Entity<TextInput>,
    /// The row the arrows are on.
    at: usize,
    scroll: ScrollHandle,
    _heard: gpui::Subscription,
}

/// What a clock says on some days, beside the one here.
pub struct Beside {
    pub clock: Clock,
    /// How many minutes it is ahead of the one here.
    ahead: i32,
    /// Its distance to GMT, in minutes.
    from_gmt: i32,
    /// The first of the days on which the two are not as far apart.
    changes: Option<NaiveDate>,
}

/// The minutes `clock` is ahead of the one here at noon on `day`, and of GMT.
fn ahead(clock: Clock, day: NaiveDate) -> (i32, i32) {
    let noon = grid::minute_of(day, layout::DAY / 2);
    let there = clock.ahead(noon.to_utc());
    (there - noon.offset().local_minus_utc() / 60, there)
}

impl Beside {
    /// On `days`: as it is on `today` when that is one of them, else on the first.
    pub fn on(clock: Clock, days: &[NaiveDate], today: NaiveDate) -> Option<Beside> {
        let day = days.iter().find(|day| **day == today).or(days.first())?;
        let (now, from_gmt) = ahead(clock, *day);
        // From the first that differs from the one before.
        let pairs = days.iter().zip(days.iter().skip(1));
        let mut changes =
            pairs.filter(|(one, next)| ahead(clock, **one).0 != ahead(clock, **next).0);
        Some(Beside {
            clock,
            ahead: now,
            from_gmt,
            changes: changes.next().map(|(_, day)| *day),
        })
    }

    /// Its time when it is `hour` here: "7 AM", "07:00", or "12:30" half an hour away.
    pub fn hour_name(&self, hour: u32) -> String {
        let minute = (hour as i32 * 60 + self.ahead).rem_euclid(layout::DAY as i32) as u32;
        match (minute / 60, minute % 60) {
            (hour, 0) => when::hour_name(hour),
            (hour, minute) => when::clock(hour, minute, when::TIME),
        }
    }
}

/// The cities that have what was typed, or whose distance to GMT it is, then "None" when it
/// is that. Every choice when nothing is.
fn found(typed: &str, picked: Option<Clock>, now: DateTime<Utc>) -> Vec<Option<Clock>> {
    let typed = fold(typed.trim()).replace('−', "-");
    if typed.is_empty() {
        return choices(picked);
    }
    let has = |clock: &Clock| {
        let city = fold(&clock.city());
        city.starts_with(&typed)
            || city.contains(&format!(" {typed}"))
            || fold(&layout::gmt_said(clock.ahead(now))) == typed
    };
    let none = fold(&name_of(None)).starts_with(&typed).then_some(None);
    let cities = clocks::all().into_iter().filter(has).map(Some);
    cities.chain(none).collect()
}

/// A clock's name in the lists: its city, or that there is none.
pub fn name_of(clock: Option<Clock>) -> SharedString {
    clock.map_or_else(|| t!("calendar-zone-none"), |clock| clock.city().into())
}

/// Every choice: none, the city picked, then the others. Both are in sight as a list opens.
pub fn choices(picked: Option<Clock>) -> Vec<Option<Clock>> {
    let others = clocks::all().into_iter().map(Some);
    let others = others.filter(|clock| *clock != picked);
    let first = std::iter::once(None).chain(picked.map(Some));
    first.chain(others).collect()
}

impl CalendarPrefs {
    /// The clock beside the one here. One this version does not know is none.
    pub fn second_clock(&self) -> Option<Clock> {
        Clock::named(self.second_zone.as_deref()?)
    }
}

impl Nimbra {
    pub(in crate::app) fn set_second_clock(
        &mut self,
        clock: Option<Clock>,
        cx: &mut Context<Self>,
    ) {
        self.calendar.prefs.second_zone = clock.map(|clock| clock.name().to_string());
        self.save_calendar_prefs();
        cx.notify();
    }

    /// Opens the list of cities, or puts it away.
    pub(super) fn pick_zone(&mut self, cx: &mut Context<Self>) {
        if self.stop_picking_zone(cx) {
            return;
        }
        let t = self.theme();
        let input = cx.new(|cx| {
            let mut input =
                TextInput::translated(cx, || t!("calendar-zone-city"), t.text3, t.violet);
            input.set_label(t!("settings-calendar-zone"));
            input
        });
        let heard = cx.subscribe(&input, |this, _, event, cx| match event {
            InputEvent::Changed => this.step_zone(None, cx),
            InputEvent::Down => this.step_zone(Some(1), cx),
            InputEvent::Up => this.step_zone(Some(-1), cx),
            InputEvent::Enter => {
                let at = this
                    .calendar
                    .zone_picking
                    .as_ref()
                    .map(|picking| picking.at);
                this.take_zone(at.unwrap_or(0), cx)
            }
            InputEvent::Tab | InputEvent::BackTab => drop(this.stop_picking_zone(cx)),
            _ => {}
        });
        self.pending_focus = Some(gpui::Focusable::focus_handle(input.read(cx), cx));
        // The city picked is right under "None" (`choices`).
        let at = usize::from(self.calendar.prefs.second_clock().is_some());
        self.calendar.zone_picking = Some(Picking {
            input,
            at,
            scroll: ScrollHandle::new(),
            _heard: heard,
        });
        cx.notify();
    }

    /// Whether it was open.
    pub(super) fn stop_picking_zone(&mut self, cx: &mut Context<Self>) -> bool {
        let was = self.calendar.zone_picking.take().is_some();
        if was {
            self.pending_focus = Some(self.focus.clone());
            cx.notify();
        }
        was
    }

    /// The cities in the open list.
    fn zones_found(&self, cx: &App) -> Vec<Option<Clock>> {
        let picking = self.calendar.zone_picking.as_ref();
        let typed = picking.map(|picking| picking.input.read(cx).text());
        found(
            &typed.unwrap_or_default(),
            self.calendar.prefs.second_clock(),
            self.calendar.now().to_utc(),
        )
    }

    /// The arrows; `None` for the first row, as what is typed changes.
    fn step_zone(&mut self, by: Option<isize>, cx: &mut Context<Self>) {
        let count = self.zones_found(cx).len();
        if let Some(picking) = &mut self.calendar.zone_picking {
            let at = by.map_or(0, |by| picking.at.saturating_add_signed(by));
            picking.at = at.min(count.saturating_sub(1));
            let row = picking.at as f32 * ROW;
            let top = -crate::ui::from_screen(picking.scroll.offset().y);
            let to = top.clamp((row + ROW - LIST).max(0.), row);
            let offset = gpui::point(px(0.), -crate::ui::to_screen(to));
            picking.scroll.set_offset(offset);
        }
        cx.notify();
    }

    fn take_zone(&mut self, at: usize, cx: &mut Context<Self>) {
        if let Some(clock) = self.zones_found(cx).get(at).copied() {
            self.stop_picking_zone(cx);
            self.set_second_clock(clock, cx);
        }
    }

    /// How wide the names of the hours are on the page, with those of the second zone.
    pub(super) fn page_gutter(&self) -> f32 {
        let second = self.calendar.prefs.second_clock();
        grid::GUTTER + second.map_or(0., |_| WIDTH)
    }

    /// Over the hours: the zone of each column, which opens the list of cities.
    pub(super) fn zone_names(
        &self,
        t: &Theme,
        beside: Option<&Beside>,
        here: String,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let hover = t.hover;
        let said = beside.map_or_else(
            || here.clone(),
            |beside| {
                format!(
                    "{}, {}",
                    beside.clock.city(),
                    layout::gmt_said(beside.from_gmt)
                )
            },
        );
        let small = |words: String, ink| mono(words, ink).text_size(dp(9.5)).line_height(dp(13.));
        let picking = self.calendar.zone_picking.as_ref();
        div()
            .id("calendar-zone")
            .debug_selector(|| "calendar-zone".into())
            .role(gpui::Role::Button)
            .labelled_tip(t.dark, t!("settings-calendar-zone"), "")
            .aria_value(said)
            .aria_expanded(picking.is_some())
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .h(dp(32.))
            .w(dp(grid::GUTTER + beside.map_or(0., |_| WIDTH)))
            .rounded(dp(8.))
            .cursor_pointer()
            .own_press()
            .when(picking.is_some(), |d| d.bg(t.selected))
            .when(picking.is_none(), |d| d.hover(move |s| s.bg(hover)))
            .children(beside.map(|beside| {
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .items_end()
                    .w(dp(WIDTH))
                    .pr(dp(9.))
                    .child(
                        small(beside.clock.city(), t.text2)
                            .max_w(dp(WIDTH - 10.))
                            .truncate(),
                    )
                    .child(small(layout::gmt_said(beside.from_gmt), t.text2))
            }))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .justify_end()
                    .w(dp(grid::GUTTER))
                    .pr(dp(9.))
                    .child(small(here, t.text3)),
            )
            .on_click(cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.pick_zone(cx)
            }))
            .children(picking.map(|picking| self.zone_list(t, picking, cx)))
    }

    fn zone_list(&self, t: &Theme, picking: &Picking, cx: &mut Context<Self>) -> AnyElement {
        let hover = t.hover;
        let now = self.calendar.prefs.second_clock();
        let at_moment = self.calendar.now().to_utc();
        let rows = self
            .zones_found(cx)
            .into_iter()
            .enumerate()
            .map(|(i, clock)| {
                let name = name_of(clock);
                let offset = clock.map(|clock| layout::gmt_said(clock.ahead(at_moment)));
                let at = i == picking.at;
                div()
                    .id(("calendar-zone-option", i))
                    .role(gpui::Role::ListBoxOption)
                    .aria_label(name.clone())
                    .when_some(offset.clone(), |d, offset| d.aria_description(offset))
                    .aria_selected(clock == now)
                    .when(at, |d| d.aria_active_descendant())
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(dp(9.))
                    .h(dp(ROW))
                    .px(dp(8.))
                    .rounded(dp(7.))
                    .cursor_pointer()
                    .when(at, |d| d.bg(t.selected))
                    .when(!at, |d| d.hover(move |s| s.bg(hover)))
                    .child(div().flex_1().min_w(dp(0.)).truncate().child(name))
                    .children(offset.map(|offset| meta(offset, t.text2).flex_none()))
                    .when(clock == now, |d| d.child(icon("check", 14., t.text)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.take_zone(i, cx)
                    }))
            });
        let list = div()
            .id("calendar-zones")
            .role(gpui::Role::ListBox)
            .aria_label(t!("settings-calendar-zone"))
            .max_h(dp(LIST))
            .overflow_y_scroll()
            .track_scroll(&picking.scroll)
            .children(rows);
        let popup = div()
            .id("calendar-zone-list")
            .occlude()
            .w(dp(264.))
            .p(dp(4.))
            .rounded(dp(10.))
            .bg(t.raised)
            .border_1()
            .border_color(t.border_strong)
            .shadow(vec![shadow(t.shadow, 12., 32., -10.)])
            .child(
                div()
                    .flex()
                    .items_center()
                    .h(dp(34.))
                    .px(dp(8.))
                    .mb(dp(4.))
                    .border_b_1()
                    .border_color(t.border)
                    .child(picking.input.clone()),
            )
            .child(list)
            .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                this.stop_picking_zone(cx);
            }));
        div()
            .absolute()
            .left(dp(6.))
            .top(dp(36.))
            .child(
                gpui::deferred(
                    gpui::anchored()
                        .snap_to_window_with_margin(crate::ui::to_screen(8.))
                        .child(popup),
                )
                .with_priority(2),
            )
            .into_any_element()
    }

    /// Said under the days when the clocks of one of the two zones change among them.
    pub(super) fn zone_change(&self, t: &Theme, beside: Option<&Beside>) -> Option<Div> {
        let beside = beside?;
        let day = when::day(beside.changes?, when::FULL_DAY);
        let city = beside.clock.city();
        let words = t!("calendar-zone-changes", city = city, day = day);
        Some(meta(words, t.text2).flex_none().px(dp(12.)).pb(dp(6.)))
    }
}

#[cfg(test)]
#[path = "zones_tests.rs"]
mod tests;
