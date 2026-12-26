//! The calendar's page: its toolbar, and a day, a week or a month.

use nimbra_core::calendar::Answer;

use super::grid::{Look, OnDays, Where, accent, title_of};
use super::layout::{self, first_of_month, is_weekend};
use super::*;
use crate::when;

/// The height of an hour on the page.
pub const HOUR: f32 = 64.;
/// The width the page's title and toolbar need to show the week's number too.
const ROOMY: f32 = 860.;
/// Under this, New event is its plus alone, and the month keeps its name.
const SNUG: f32 = 760.;

impl Nimbra {
    /// The page, in the room of the list and the reading pane.
    pub(in crate::app) fn calendar_page(&mut self, cx: &mut Context<Self>) -> AnyElement {
        self.follow_guests(cx);
        self.calendar.settle();
        let t = self.theme();
        let body = if !self.calendar.is_connected() {
            self.connect_first(&t, cx).into_any_element()
        } else {
            let days = self.calendar.days();
            let look = Look {
                place: Where::Page,
                hour: HOUR,
                names: true,
            };
            match self.calendar.prefs.span {
                Span::Month => self.month_page(&t, &days, cx).into_any_element(),
                _ => self.hours_grid(&t, &days, look, cx).into_any_element(),
            }
        };
        let narrow = self.calendar_room() < ask::PLAN + ROOMY / 2.;
        let plan = self.calendar.is_planning();
        let plan = plan.then(|| self.plan_side(&t, narrow, cx)).flatten();
        div()
            .id("calendar-page")
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .bg(t.surface)
            .on_mouse_move(cx.listener(|this, event: &gpui::MouseMoveEvent, _, cx| {
                this.drag_calendar(Where::Page, event, cx)
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.drop_calendar(cx)),
            )
            .child(self.calendar_bar(&t, cx))
            .children(self.calendar_note(&t, cx))
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_1()
                    .min_h(dp(0.))
                    .child(div().flex().flex_col().flex_1().min_w(dp(0.)).child(body))
                    .children(plan),
            )
            .children(self.form_alone(&t, cx))
            .into_any_element()
    }

    fn calendar_title(&self) -> String {
        let day = self.calendar.day;
        match self.calendar.prefs.span {
            Span::Day => when::day(day, when::FULL_DAY),
            Span::Week => when::day(
                layout::week_start(day, when::week_start()),
                when::MONTH_YEAR,
            ),
            Span::Month => when::day(day, when::MONTH_YEAR),
        }
    }

    /// How wide the page is.
    pub(super) fn calendar_room(&self) -> f32 {
        self.frame.map_or(f32::MAX, |frame| {
            from_screen(frame.size.width) - self.sidebar_width(0.)
        })
    }

    fn calendar_bar(&self, t: &Theme, cx: &mut Context<Self>) -> Stateful<Div> {
        use chrono::Datelike as _;
        let new_key = crate::shortcuts::shown(&crate::shortcuts::label("new-event"));
        let span = self.calendar.prefs.span;
        let room = self.calendar_room();
        let week = (span == Span::Week && room >= ROOMY).then(|| {
            // The week as the ISO counts it, by its Thursday.
            let monday = layout::week_start(self.calendar.day, chrono::Weekday::Mon);
            overline(
                t!("calendar-week-number", n = monday.iso_week().week()),
                t.text3,
            )
        });
        let rule = || {
            div()
                .flex_none()
                .w(px(1.))
                .h(dp(16.))
                .mx(dp(8.))
                .bg(t.border)
        };
        let words = |glyph: &'static str, label: SharedString, id: &'static str| {
            let hover = t.hover;
            div()
                .id(id)
                .a11y_button(label.clone())
                .flex()
                .flex_none()
                .items_center()
                .gap(dp(8.))
                .h(dp(30.))
                .px(dp(10.))
                .rounded(dp(8.))
                .cursor_pointer()
                .own_press()
                .font_weight(FontWeight::MEDIUM)
                .hover(move |s| s.bg(hover))
                .press(t)
                .when(!glyph.is_empty(), |d| d.child(icon(glyph, 15., t.text2)))
                .child(label)
        };
        let step = |by: i32, glyph: &'static str, id: &'static str, label: SharedString| {
            let key = if by < 0 { "←" } else { "→" };
            icon_button(t, glyph)
                .id(id)
                .role(gpui::Role::Button)
                .labelled_tip(t.dark, label, key)
                .press(t)
                .on_click(cx.listener(move |this, _, _, cx| this.step_calendar(by, cx)))
        };
        let (before, after) = match span {
            Span::Day => (t!("calendar-day-before"), t!("calendar-day-after")),
            Span::Week => (t!("calendar-week-before"), t!("calendar-week-after")),
            Span::Month => (t!("calendar-month-before"), t!("calendar-month-after")),
        };
        let connected = self.calendar.is_connected();
        let earlier = step(-1, "back", "calendar-before", before);
        let later = step(1, "next", "calendar-after", after);
        div()
            .id("calendar-bar")
            .flex()
            .flex_none()
            .items_center()
            .h(dp(crate::ui::top_bar()))
            .pl(dp(24.))
            .pr(dp(14.))
            .border_b_1()
            .border_color(t.border)
            .on_mouse_down(MouseButton::Left, drag_or_zoom)
            .child(
                div()
                    .id("calendar-title")
                    .debug_selector(|| "calendar-title".into())
                    .role(gpui::Role::Heading)
                    .aria_label(self.calendar_title())
                    .min_w(dp(0.))
                    .truncate()
                    .text_size(dp(20.))
                    .line_height(dp(26.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.calendar_title()),
            )
            .children(week.map(|week| div().flex_none().pl(dp(12.)).child(week)))
            // In the room that is left: it takes none of the title's.
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_w(dp(12.))
                    .overflow_hidden()
                    .children(self.calendar_loading(t, room >= ROOMY)),
            )
            .when(connected, |d| {
                d.child(earlier)
                    .child(
                        words("", t!("calendar-today"), "calendar-today")
                            .tooltip(tip(
                                t.dark,
                                when::day(self.calendar.today(), when::FULL_DAY),
                                "T",
                            ))
                            .on_click(cx.listener(|this, _, _, cx| this.go_today(cx))),
                    )
                    .child(later)
                    .child(rule())
                    .child(self.span_choice(t, cx))
                    .child(rule())
                    .child(if room >= SNUG {
                        words("plus", t!("calendar-new-event"), "calendar-new")
                            .when(!new_key.is_empty(), |d| d.child(kbd(t, &new_key)))
                            .on_click(cx.listener(|this, _, _, cx| this.new_event(cx)))
                    } else {
                        icon_button(t, "plus")
                            .id("calendar-new")
                            .role(gpui::Role::Button)
                            .labelled_tip(t.dark, t!("calendar-new-event"), &new_key)
                            .press(t)
                            .on_click(cx.listener(|this, _, _, cx| this.new_event(cx)))
                    })
            })
    }

    fn span_choice(&self, t: &Theme, cx: &mut Context<Self>) -> Stateful<Div> {
        let shown = self.calendar.prefs.span;
        let hover = t.hover;
        div()
            .id("calendar-span")
            .role(gpui::Role::RadioGroup)
            .aria_label(t!("calendar-span"))
            .flex()
            .flex_none()
            .gap(dp(2.))
            .children(Span::ALL.into_iter().enumerate().map(|(i, span)| {
                let (label, key) = match span {
                    Span::Day => (t!("calendar-day"), "D"),
                    Span::Week => (t!("calendar-week"), "W"),
                    Span::Month => (t!("calendar-month"), "M"),
                };
                let on = span == shown;
                div()
                    .id(("calendar-span", i))
                    .role(gpui::Role::RadioButton)
                    .labelled_tip(t.dark, label.clone(), key)
                    .aria_toggled(if on {
                        gpui::Toggled::True
                    } else {
                        gpui::Toggled::False
                    })
                    .flex()
                    .items_center()
                    .h(dp(30.))
                    .px(dp(10.))
                    .rounded(dp(8.))
                    .cursor_pointer()
                    .own_press()
                    .map(|d| {
                        if on {
                            d.bg(t.selected)
                                .text_color(t.text)
                                .font_weight(FontWeight::SEMIBOLD)
                        } else {
                            d.text_color(t.text2).hover(move |s| s.bg(hover))
                        }
                    })
                    .child(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.calendar.turn_page(cx);
                        this.set_calendar_span(span, cx)
                    }))
            }))
    }

    pub(super) fn go_today(&mut self, cx: &mut Context<Self>) {
        self.calendar.turn_page(cx);
        self.calendar.page_hours.show_from_morning();
        let today = self.calendar.today();
        self.show_day(today, cx);
    }

    /// Beside the title, while days that look free may not be: they were not read yet.
    /// `named`, its words are written, where there is room for them.
    pub(super) fn calendar_loading(&self, t: &Theme, named: bool) -> Option<Stateful<Div>> {
        self.is_calendar_loading().then(|| {
            let words = t!("calendar-loading");
            let sign = icon("loader-circle", 10., t.text3);
            div()
                .id("calendar-loading")
                .debug_selector(|| "calendar-loading".into())
                .role(gpui::Role::Status)
                .aria_label(words.clone())
                .flex()
                .items_center()
                .gap(dp(6.))
                .pl(dp(if named { 12. } else { 2. }))
                .child(crate::ui::spinning(
                    sign,
                    std::time::Duration::from_millis(900),
                ))
                .when(named, |d| {
                    d.child(meta(words, t.text3).min_w(dp(0.)).truncate())
                })
        })
    }

    /// An account that could not be read, over the days: what is wrong and the way out.
    pub(super) fn calendar_note(&self, t: &Theme, cx: &mut Context<Self>) -> Option<Div> {
        let (account, trouble) = self.calendar_trouble()?;
        let signed_out = trouble == sync::Trouble::SignedOut;
        let name = self.calendar.prefs.account_label(account);
        let words = t!(
            "calendar-trouble-of",
            name = name,
            trouble = trouble.words()
        );
        let account = account.clone();
        Some(
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(dp(10.))
                .px(dp(24.))
                .py(dp(6.))
                .border_b_1()
                .border_color(t.border)
                .bg(t.hover)
                .child(icon("alert", 14., t.amber))
                .child(names::service_logo(t, account.service, 14.))
                .child(
                    meta(words.clone(), t.text2)
                        .id("calendar-trouble")
                        .role(gpui::Role::Status)
                        .aria_label(words)
                        .min_w(dp(0.))
                        .truncate(),
                )
                .child(div().flex_1())
                .child(if signed_out {
                    button(
                        t,
                        ButtonKind::Secondary,
                        &t!("settings-account-sign-in-again"),
                        None,
                    )
                    .id("calendar-sign-in-again")
                    .a11y_button(t!("settings-account-sign-in-again"))
                    .press_soft()
                    .on_click(
                        cx.listener(move |this, _, _, cx| {
                            this.connect_calendar_again(&account, cx)
                        }),
                    )
                } else {
                    button(t, ButtonKind::Secondary, &t!("calendar-try-again"), None)
                        .id("calendar-try-again")
                        .a11y_button(t!("calendar-try-again"))
                        .press_soft()
                        .on_click(cx.listener(|this, _, _, cx| this.reload_calendars(cx)))
                }),
        )
    }

    fn month_page(&self, t: &Theme, days: &[NaiveDate], cx: &mut Context<Self>) -> Div {
        let shown = self.on_days_held(Where::Page, days);
        let over = self.month_day_held_over();
        let weeks = days.chunks(7);
        let rows = weeks.enumerate().map(|(row, week)| {
            div()
                .flex()
                .flex_1()
                .min_h(dp(0.))
                .border_t_1()
                .border_color(t.border)
                .children(week.iter().enumerate().map(|(i, day)| {
                    let cell = self.month_cell(t, &shown, *day, row * 7 + i, cx);
                    // Where what is dragged would land.
                    cell.when(over == Some(*day), |d| d.bg(t.selected))
                }))
                .into_any_element()
        });
        let rows: Vec<AnyElement> = rows.collect();
        let measured = self.calendar.month_cells.clone();
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h(dp(0.))
            .child(div().flex().flex_none().h(dp(30.)).items_center().children(
                days.iter().take(7).map(|day| {
                    div()
                        .flex_1()
                        .min_w(dp(0.))
                        .px(dp(11.))
                        .child(meta(grid::short_weekday(*day), t.text3))
                }),
            ))
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h(dp(0.))
                    .child(
                        gpui::canvas(
                            move |bounds, _, _| measured.set(Some(bounds)),
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .size_full(),
                    )
                    .children(rows),
            )
    }

    fn month_cell(
        &self,
        t: &Theme,
        shown: &OnDays,
        day: NaiveDate,
        i: usize,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        use chrono::Datelike as _;
        const LINE: f32 = 19.;
        let events: Vec<&Event> = shown.on(day).collect();
        let count = events.len();
        let busy = shown.is_busy(day);
        let is_open = |event: &Event| {
            let card = self.calendar.card.as_ref();
            let open = card.is_some_and(|key| key.is(event)) && shown.opens_on(event, day);
            // Nor is the one being dragged ever left out.
            open || self.calendar.is_dragging(event)
        };
        // As many lines as the cell has room for, one of them for what is left over.
        let rows = self.calendar.days().len() / 7;
        let height = self
            .frame
            .map_or(600., |frame| from_screen(frame.size.height) - 81.);
        let room = (((height / rows as f32) - 34.) / LINE).floor().max(1.) as usize;
        let room = room - usize::from(busy).min(room - 1);
        let events = in_a_cell(events, room, is_open);
        let more = count - events.len();
        let today = day == self.calendar.today();
        let out = first_of_month(day) != first_of_month(self.calendar.day);
        let hover = t.hover;
        let dot = |tone: Hsla| div().flex_none().size(dp(6.)).rounded_full().bg(tone);
        div()
            .id(("calendar-cell", i))
            .a11y_button(when::day(day, when::FULL_DAY))
            .aria_description(t!("calendar-events", n = count))
            .flex()
            .flex_col()
            .flex_1()
            .min_w(dp(0.))
            .h_full()
            .gap(dp(1.))
            .p(dp(5.))
            .overflow_hidden()
            .border_l_1()
            .border_color(t.border)
            .cursor_pointer()
            .when(is_weekend(day), |d| d.bg(t.text.opacity(0.022)))
            .hover(move |s| s.bg(hover))
            .child(
                div().flex().flex_none().h(dp(24.)).child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .min_w(dp(22.))
                        .h(dp(22.))
                        .rounded_full()
                        .text_size(dp(12.))
                        .map(|d| match (today, out) {
                            (true, _) => d
                                .bg(accent())
                                .text_color(crate::theme::primary_words())
                                .font_weight(FontWeight::SEMIBOLD),
                            (_, true) => d.text_color(t.text3),
                            _ => d.font_weight(FontWeight::SEMIBOLD),
                        })
                        .child(day.day().to_string()),
                ),
            )
            .when(busy, |d| {
                d.child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap(dp(6.))
                        .h(dp(LINE - 1.))
                        .px(dp(5.))
                        .child(
                            div()
                                .flex_none()
                                .size(dp(6.))
                                .rounded(dp(2.))
                                .border_1()
                                .border_color(t.text3),
                        )
                        .child(meta(t!("calendar-busy"), t.text2).truncate()),
                )
            })
            .children(events.into_iter().enumerate().map(|(n, event)| {
                let key = EventKey::of(event);
                let tone = self.event_color(t, event);
                let waiting = event.answer == Some(Answer::Waiting);
                let long = layout::is_long(event);
                let dragged = self.calendar.is_dragging(event);
                let open = dragged || self.calendar.card.as_ref() == Some(&key);
                let past = event.end.moment() <= self.calendar.now();
                let time = (!long).then(|| when::local(event.start.moment(), when::TIME));
                div()
                    .id(("calendar-mark", n))
                    .debug_selector(|| format!("event {}", title_of(event)))
                    .a11y_button(title_of(event))
                    .aria_description(time.clone().unwrap_or_default())
                    .relative()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(dp(6.))
                    .h(dp(LINE - 1.))
                    .px(dp(5.))
                    .rounded(dp(5.))
                    .map(|d| match (long, open) {
                        (_, true) => d.bg(crate::theme::mixed(t.surface, tone, 0.3)),
                        (true, _) => d.bg(crate::theme::mixed(t.surface, tone, 0.16)),
                        _ => d.hover(move |s| s.bg(hover)),
                    })
                    .child(if waiting {
                        dot(gpui::transparent_black()).border_1().border_color(tone)
                    } else {
                        dot(tone)
                    })
                    .child(
                        meta(title_of(event), if past { t.text3 } else { t.text })
                            .flex_1()
                            .min_w(dp(0.))
                            .truncate(),
                    )
                    .children(time.map(|time| mono(time, t.text3).text_size(dp(9.5)).flex_none()))
                    .when(dragged, |d| d.cursor_grabbing())
                    .on_mouse_down(MouseButton::Left, self.grab_in_month(&key, cx))
                    .on_click(cx.listener({
                        let key = key.clone();
                        move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.click_event(key.clone(), cx)
                        }
                    }))
                    .children(
                        shown
                            .opens_on(event, day)
                            .then(|| self.popover_of(t, &key, Where::Page, i % 7, cx))
                            .flatten(),
                    )
            }))
            .when(more > 0, |d| {
                d.child(
                    meta(t!("calendar-more", n = more), t.text3)
                        .flex_none()
                        .px(dp(5.)),
                )
            })
            .on_click(cx.listener(move |this, _, _, cx| {
                if this.calendar.card.is_some() {
                    this.calendar.close_over();
                    cx.notify();
                    return;
                }
                this.calendar.page_hours.show_from_morning();
                this.set_calendar_span(Span::Day, cx);
                this.show_day(day, cx);
            }))
    }
}

/// The events a month's day has the room to name, on `room` lines of which one says how many
/// are left out. What repeats is left out first: it is known by heart. The one whose card is
/// open is always there, for its card to open from.
fn in_a_cell(
    mut events: Vec<&Event>,
    room: usize,
    is_open: impl Fn(&Event) -> bool,
) -> Vec<&Event> {
    let by_hour = |event: &&Event| (!layout::is_long(event), event.start.moment());
    if events.len() > room {
        let fits = (room - 1).max(events.iter().any(|event| is_open(event)).into());
        events.sort_by_key(|event| {
            let (timed, start) = by_hour(event);
            let known = timed && event.series.is_some();
            (!is_open(event), timed, known, start)
        });
        events.truncate(fits);
    }
    events.sort_by_key(by_hour);
    events
}

#[cfg(test)]
mod tests {
    use super::super::book::tests::{at, event};
    use super::*;

    #[test]
    fn a_full_day_leaves_out_what_repeats_and_never_the_event_open() {
        let named = |id: &str, hour| event(("work", "team"), id, at(22, hour, 0), at(22, hour, 30));
        let mut standup = named("standup", 9);
        standup.series = Some("standup".into());
        let day = [
            standup,
            named("review", 11),
            named("lunch", 13),
            named("call", 16),
        ];
        let cell = |room, open: &str| -> Vec<String> {
            let events = in_a_cell(day.iter().collect(), room, |event| event.id == open);
            events.into_iter().map(|event| event.id.clone()).collect()
        };
        assert_eq!(cell(4, ""), ["standup", "review", "lunch", "call"]);
        assert_eq!(cell(3, ""), ["review", "lunch"]);
        assert_eq!(cell(3, "call"), ["review", "call"]);
        assert_eq!(cell(2, "standup"), ["standup"]);
        assert_eq!(cell(1, "call"), ["call"]);
        assert!(cell(1, "").is_empty());
    }
}
