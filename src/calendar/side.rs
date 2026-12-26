//! The sidebar on the calendar's page: the way back to the mail, a small month to go
//! anywhere, and the calendars, shown or hidden.

use std::rc::Rc;

use nimbra_core::calendar::Account;

use super::layout::{first_of_month, months_away};
use super::*;
use crate::when;

/// What picking a day does, and what turning to another month does.
pub type OnDay = Rc<dyn Fn(&mut Nimbra, NaiveDate, &mut Context<Nimbra>)>;
pub type OnMonth = OnDay;

/// A month of small days, to pick one from.
pub struct MiniMonth {
    pub id: &'static str,
    pub month: NaiveDate,
    /// The days marked: the ones the page shows, or the one picked.
    pub picked: (NaiveDate, NaiveDate),
    /// The first day that can be picked; any without.
    pub from: Option<NaiveDate>,
    pub on_day: OnDay,
    pub on_month: OnMonth,
}

/// A row of the calendars' list.
const ROW: f32 = 30.;

/// A calendar's box: its colour when it shows, only its edge when it does not.
pub fn tick(t: &Theme, tone: Hsla, on: bool) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(dp(14.))
        .rounded(dp(4.))
        .border_1()
        .border_color(tone)
        .when(on, |d| {
            let ink = if tone.l > 0.72 {
                t.sidebar
            } else {
                gpui::white()
            };
            d.bg(tone).child(icon("check", 10., Hsla { a: 1., ..ink }))
        })
}

impl Nimbra {
    pub(super) fn mini_month(&self, t: &Theme, month: MiniMonth, cx: &mut Context<Self>) -> Div {
        use chrono::Datelike as _;
        const DAY: f32 = 28.;
        let MiniMonth {
            id,
            month,
            picked,
            from,
            on_day,
            on_month,
        } = month;
        let days = layout::month(month, when::week_start(), Some(6));
        let today = self.calendar.today();
        let hover = t.hover;
        let turn = |by: i32, glyph: &'static str, name: &'static str, label: SharedString| {
            let on_month = on_month.clone();
            let to = months_away(month, by);
            icon_button(t, glyph)
                .size(dp(26.))
                .id((id, usize::from(by > 0)))
                .debug_selector(move || name.into())
                .a11y_button(label)
                .press(t)
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    on_month(this, to, cx)
                }))
        };
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .items_center()
                    .h(dp(28.))
                    .pl(dp(8.))
                    .child(
                        div()
                            .flex_1()
                            .min_w(dp(0.))
                            .truncate()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(when::day(month, when::MONTH_YEAR)),
                    )
                    .child(turn(
                        -1,
                        "back",
                        "month-before",
                        t!("calendar-month-before"),
                    ))
                    .child(turn(1, "next", "month-after", t!("calendar-month-after"))),
            )
            .child(
                div()
                    .flex()
                    .h(dp(20.))
                    .items_center()
                    .children(days.iter().take(7).map(|day| {
                        let name: String = grid::short_weekday(*day).chars().take(1).collect();
                        div()
                            .flex()
                            .flex_1()
                            .justify_center()
                            .child(overline(name.to_uppercase(), t.text3))
                    })),
            )
            .children(days.chunks(7).enumerate().map(|(row, week)| {
                let marked = week
                    .iter()
                    .any(|day| *day >= picked.0 && *day <= picked.1 && picked.0 != picked.1);
                div()
                    .flex()
                    .h(dp(DAY))
                    .items_center()
                    .when(marked, |d| {
                        d.child(
                            div()
                                .absolute()
                                .left_0()
                                .right_0()
                                .h(dp(DAY - 2.))
                                .rounded(dp(7.))
                                .bg(t.hover),
                        )
                    })
                    .relative()
                    .children(week.iter().enumerate().map(|(i, &day)| {
                        let on_day = on_day.clone();
                        let is_today = day == today;
                        let is_picked = picked.0 == picked.1 && day == picked.0;
                        let out = first_of_month(day) != month;
                        let is_early = from.is_some_and(|from| day < from);
                        div().relative().flex().flex_1().justify_center().child(
                            div()
                                .id((id, 10 + row * 7 + i))
                                .a11y_button(when::day(day, when::FULL_DAY))
                                .aria_selected(is_picked)
                                .flex()
                                .items_center()
                                .justify_center()
                                .size(dp(24.))
                                .rounded_full()
                                .own_press()
                                .text_size(dp(12.))
                                .debug_selector(move || format!("{id} {day}"))
                                .map(|d| match (is_today, is_picked) {
                                    (true, _) => d
                                        .bg(grid::accent())
                                        .text_color(crate::theme::primary_words())
                                        .font_weight(FontWeight::SEMIBOLD),
                                    (_, true) => d
                                        .border_1()
                                        .border_color(t.violet)
                                        .font_weight(FontWeight::SEMIBOLD),
                                    _ => d
                                        .text_color(if out { t.text3 } else { t.text })
                                        .when(!is_early, |d| d.hover(move |s| s.bg(hover))),
                                })
                                .child(day.day().to_string())
                                .map(|d| match is_early {
                                    true => d.aria_disabled(true).opacity(0.4),
                                    false => d.cursor_pointer(),
                                })
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    cx.stop_propagation();
                                    if !is_early {
                                        on_day(this, day, cx)
                                    }
                                })),
                        )
                    }))
            }))
    }

    /// Under the search field on the calendar's page, in place of the mailboxes.
    pub(in crate::app) fn calendar_side(
        &self,
        t: &Theme,
        cursor: &Option<SidebarRow>,
        cx: &mut Context<Self>,
    ) -> Div {
        let days = self.calendar.days();
        let picked = match self.calendar.prefs.span {
            Span::Month => (self.calendar.day, self.calendar.day),
            _ => (
                days.first().copied().unwrap_or(self.calendar.day),
                days.last().copied().unwrap_or(self.calendar.day),
            ),
        };
        let month = MiniMonth {
            id: "side-month",
            month: self
                .calendar
                .side_month
                .unwrap_or_else(|| first_of_month(self.calendar.day)),
            picked,
            from: None,
            on_day: Rc::new(|this, day, cx| {
                this.calendar.turn_page(cx);
                this.calendar.page_hours.show_from_morning();
                this.show_day(day, cx);
            }),
            on_month: Rc::new(|this, month, cx| {
                this.calendar.side_month = Some(month);
                cx.notify();
            }),
        };
        div()
            .flex()
            .flex_col()
            .flex_none()
            .child(self.mini_month(t, month, cx).mt(dp(10.)))
            .children(self.calendar_groups(t, cursor, cx))
            .when(
                self.calendar.is_connected() && self.hides_a_calendar(),
                |d| {
                    d.child(
                        meta(t!("calendar-hidden-show-busy"), t.text2)
                            .px(dp(10.))
                            .pt(dp(10.)),
                    )
                },
            )
            // Room under the last row.
            .pb(dp(12.))
    }

    /// The calendars the view is about, by the account they are in.
    fn listed_calendars(&self) -> Vec<(&Account, Vec<&Calendar>)> {
        let spaces = self.calendar_spaces();
        let view = View {
            prefs: &self.calendar.prefs,
            id: self.calendar_view_id(),
            spaces: &spaces,
        };
        let accounts = self.calendar.prefs.accounts.iter();
        accounts
            .map(|account| {
                let calendars = self.calendar.book.calendars.iter();
                let listed = calendars
                    .filter(|calendar| calendar.account == account.id && view.lists(calendar))
                    .collect();
                (account, listed)
            })
            .filter(|(_, listed): &(_, Vec<_>)| !listed.is_empty())
            .collect()
    }

    /// One of the calendars listed is hidden.
    pub(super) fn hides_a_calendar(&self) -> bool {
        let view = self.calendar_view_id();
        self.listed_calendars()
            .iter()
            .flat_map(|(_, listed)| listed)
            .any(|calendar| !self.calendar.prefs.shows(view, calendar))
    }

    /// The rows the arrows walk under the calendar's own, as `calendar_side` draws them.
    pub(in crate::app) fn calendar_side_rows(&self) -> Vec<SidebarRow> {
        if !self.on_calendar() || !self.calendar.is_connected() {
            return Vec::new();
        }
        let mut rows = Vec::new();
        for (account, listed) in self.listed_calendars() {
            rows.push(SidebarRow::CalendarAccount(account.id.clone()));
            if !self.calendar.prefs.folded.contains(&account.id) {
                rows.extend(listed.into_iter().map(row_of));
            }
        }
        rows
    }

    /// Folds an account's calendars away (`Some(true)`), back, or the other way than they are.
    /// The keys stay on their row, or on the account's when theirs folded away.
    pub(in crate::app) fn fold_calendar_account(
        &mut self,
        account: &str,
        fold: Option<bool>,
        cx: &mut Context<Self>,
    ) {
        self.stop_renaming(true, cx);
        let folded = &mut self.calendar.prefs.folded;
        let fold = fold.unwrap_or(!folded.contains(account));
        if fold == folded.contains(account) {
            return;
        }
        let was = self.calendar_row_at_cursor();
        let folded = &mut self.calendar.prefs.folded;
        if fold {
            folded.insert(account.to_string());
        } else {
            folded.remove(account);
        }
        self.save_calendar_prefs();
        if let Some(was) = was {
            let title = SidebarRow::CalendarAccount(account.to_string());
            if !self.put_cursor_on(&was) {
                self.put_cursor_on(&title);
            }
        }
        self.move_fold(&fold_key(account), cx);
        cx.notify();
    }

    /// The sidebar's row the keys are on, while they are there.
    fn calendar_row_at_cursor(&self) -> Option<SidebarRow> {
        (self.pane == Pane::Sidebar)
            .then(|| self.sidebar_now().rows().get(self.sidebar_cursor).cloned())
            .flatten()
    }

    /// Whether the row is there to be on.
    fn put_cursor_on(&mut self, row: &SidebarRow) -> bool {
        let at = self.sidebar_now().rows().iter().position(|r| r == row);
        if let Some(at) = at {
            self.sidebar_cursor = at;
            self.reveal_cursor.set(true);
        }
        at.is_some()
    }

    /// ← in the sidebar: folds the account, or goes up to it from one of its calendars.
    pub(super) fn fold_at_cursor(&mut self, cx: &mut Context<Self>) {
        match self.calendar_row_at_cursor() {
            Some(SidebarRow::CalendarAccount(id)) => {
                self.fold_calendar_account(&id, Some(true), cx)
            }
            Some(SidebarRow::OneCalendar { account, .. }) => {
                self.put_cursor_on(&SidebarRow::CalendarAccount(account));
                cx.notify();
            }
            // In the Space switcher: the Space before.
            _ => self.focus_sidebar(cx),
        }
    }

    /// → in the sidebar: unfolds the account, or goes back to the page.
    pub(super) fn unfold_at_cursor(&mut self, cx: &mut Context<Self>) {
        match self.calendar_row_at_cursor() {
            Some(SidebarRow::CalendarAccount(id)) if self.calendar.prefs.folded.contains(&id) => {
                self.fold_calendar_account(&id, Some(false), cx)
            }
            _ => self.leave_sidebar(cx),
        }
    }

    /// E in the sidebar: the name of the account or calendar the keys are on.
    pub(super) fn rename_at_cursor(&mut self, cx: &mut Context<Self>) {
        if let Some(row) = self.calendar_row_at_cursor() {
            self.start_renaming(row, cx);
        }
    }

    /// The calendars of the view, under the account they are in.
    fn calendar_groups(
        &self,
        t: &Theme,
        cursor: &Option<SidebarRow>,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let mut rows = Vec::new();
        let mut n = 0;
        for (i, (account, listed)) in self.listed_calendars().into_iter().enumerate() {
            let folded = self.calendar.prefs.folded.contains(&account.id);
            let moving = self.fold_number(&fold_key(&account.id));
            let title = self.calendar_account_row(t, account, &listed, (i, moving), cursor, cx);
            rows.push(div().flex_none().pt(dp(8.)).child(title).into_any_element());
            for calendar in listed {
                n += 1;
                if folded && moving.is_none() {
                    continue;
                }
                let row = self.calendar_row(t, calendar, n, cursor, cx);
                rows.push(match moving {
                    Some(fold) => {
                        let id = ("calendar-fold", fold * 1000 + n);
                        super::super::sidebar::folding_row(row, id, !folded, ROW)
                    }
                    None => row,
                });
            }
        }
        rows
    }

    /// A row's place for its button and what comes after it, lit under the pointer.
    fn side_row(
        &self,
        t: &Theme,
        id: (&'static str, usize),
        place: &SidebarRow,
        cursor: &Option<SidebarRow>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let hover = t.hover;
        let row = div()
            .id(id)
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .h(dp(ROW))
            .pr(dp(6.))
            .rounded(dp(8.))
            .hover(move |s| s.bg(hover))
            .on_hover(cx.listener({
                let place = place.clone();
                move |this, over: &bool, _, cx| {
                    let pointed = &mut this.calendar.pointed;
                    if *over {
                        *pointed = Some(place.clone());
                    } else {
                        pointed.take_if(|row| *row == place);
                    }
                    cx.notify();
                }
            }));
        let row = match About::row(place) {
            Some(about) => self.with_calendar_menu(row, about, cursor.as_ref() == Some(place), cx),
            None => row,
        };
        self.cursor_on(row, t, cursor, place.clone(), false, 8.)
    }

    /// Whether a row's buttons show: under the pointer, and with the keys on it.
    fn shows_buttons(&self, place: &SidebarRow, cursor: &Option<SidebarRow>) -> bool {
        cursor.as_ref() == Some(place) || self.calendar.pointed.as_ref() == Some(place)
    }

    /// The pencil at the end of a row: there under the pointer and with the keys on the row,
    /// and always for a screen reader.
    fn rename_button(
        &self,
        t: &Theme,
        id: (&'static str, usize),
        name: &str,
        place: &SidebarRow,
        cursor: &Option<SidebarRow>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let keyed = cursor.as_ref() == Some(place);
        let shown = self.shows_buttons(place, cursor);
        let (place, hover) = (place.clone(), t.hover);
        div()
            .id(id)
            .role(gpui::Role::Button)
            .labelled_tip(
                t.dark,
                t!("calendar-rename", name = name),
                if keyed { "E" } else { "" },
            )
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .h(dp(24.))
            .w(dp(if shown { 24. } else { 0. }))
            .rounded(dp(6.))
            .cursor_pointer()
            .own_press()
            .hover(move |s| s.bg(hover))
            .press(t)
            .child(icon("pencil", 13., t.text2))
            .on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.start_renaming(place.clone(), cx)
            }))
    }

    /// The plus at the end of an account's row, for a new calendar in it (`manage`): there when
    /// the pencil is, and always for a screen reader.
    fn new_calendar_button(
        &self,
        t: &Theme,
        i: usize,
        account: &Account,
        name: &str,
        shown: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let (id, hover) = (account.id.clone(), t.hover);
        div()
            .id(("calendar-account-new", i))
            .debug_selector(move || format!("calendar-account-new-{i}"))
            .role(gpui::Role::Button)
            .labelled_tip(t.dark, t!("calendar-new-calendar"), "")
            .aria_description(name.to_string())
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .h(dp(24.))
            .w(dp(if shown { 24. } else { 0. }))
            .rounded(dp(6.))
            .cursor_pointer()
            .own_press()
            .hover(move |s| s.bg(hover))
            .press(t)
            .child(icon("plus", 14., t.text2))
            .on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.open_new_calendar(Some(id.clone()), cx)
            }))
    }

    /// The account over its calendars: a click folds them away, their colours staying.
    fn calendar_account_row(
        &self,
        t: &Theme,
        account: &Account,
        listed: &[&Calendar],
        (i, moving): (usize, Option<usize>),
        cursor: &Option<SidebarRow>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        const SQUARES: usize = 4;
        let place = SidebarRow::CalendarAccount(account.id.clone());
        let logo = || names::service_logo(t, account.service, 16.);
        if let Some(field) = self.renaming_row(t, &place, logo(), cx) {
            return field.into_any_element();
        }
        let name = self.calendar.prefs.account_label(account);
        let open = !self.calendar.prefs.folded.contains(&account.id);
        // Which Space it is in, while every Space shows.
        let spaces = self.calendar_spaces();
        let space = (self.calendar_view_id() == ALL_SPACES)
            .then(|| spaces.get(&account.id))
            .flatten()
            .and_then(|id| self.settings.spaces.iter().find(|space| space.id == *id));
        let mut said = self.account_said(account);
        if let Some(space) = space {
            said = format!("{said}, {}", space.name);
        }
        let view = self.calendar_view_id();
        let squares: Vec<_> = listed
            .iter()
            .filter(|calendar| !open && self.calendar.prefs.shows(view, calendar))
            .take(SQUARES)
            .map(|calendar| {
                let tone = self.calendar_color(t, Some(calendar));
                div().size(dp(8.)).rounded(dp(2.5)).bg(tone)
            })
            .collect();
        let toggle = {
            let id = account.id.clone();
            move |this: &mut Self, cx: &mut Context<Self>| this.fold_calendar_account(&id, None, cx)
        };
        let button = div()
            .id(("calendar-account-name", i))
            .a11y_button(name.clone())
            .aria_description(said)
            .aria_expanded(open)
            .flex()
            .flex_1()
            .min_w(dp(0.))
            .h_full()
            .items_center()
            .gap(dp(10.))
            .pl(dp(10.))
            .child(logo())
            .child(
                div()
                    .min_w(dp(0.))
                    .truncate()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(name.clone()),
            )
            .on_click(cx.listener({
                let toggle = toggle.clone();
                move |this, _, _, cx| {
                    cx.stop_propagation();
                    toggle(this, cx)
                }
            }));
        let button = self.keyed_row(button, cursor, &place);
        let button = super::super::sidebar::fold_actions(button, open, cx, toggle.clone());
        let button = self.tells_calendar_menu(button, About::Account(account.id.clone()), cx);
        let pencil = ("calendar-account-rename", i);
        let lit = self.shows_buttons(&place, cursor);
        self.side_row(t, ("calendar-account", i), &place, cursor, cx)
            .cursor_pointer()
            .own_press()
            .press(t)
            // The whole address, which a long one or a name leaves out.
            .tooltip(tip(t.dark, account.email.clone(), ""))
            .on_click(cx.listener(move |this, _, _, cx| toggle(this, cx)))
            .child(button)
            .child(self.rename_button(t, pencil, &name, &place, cursor, cx))
            .child(self.new_calendar_button(t, i, account, &name, lit, cx))
            // The buttons take its place.
            .children(space.filter(|_| !lit).map(|space| {
                div()
                    .flex_none()
                    .pl(dp(4.))
                    .child(super::super::spaces::space_glyph(space, 12., t.text3))
            }))
            .when(!squares.is_empty() && !lit, |d| {
                d.child(
                    div()
                        .flex()
                        .flex_none()
                        .gap(dp(3.))
                        .pl(dp(6.))
                        .children(squares),
                )
            })
            .child(
                div()
                    .flex_none()
                    .pl(dp(4.))
                    .child(super::super::sidebar::fold_chevron(
                        icon("down", 14., t.text3),
                        open,
                        moving.map(|fold| ("calendar-arrow", fold)),
                    )),
            )
            .into_any_element()
    }

    fn calendar_row(
        &self,
        t: &Theme,
        calendar: &Calendar,
        i: usize,
        cursor: &Option<SidebarRow>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let on = self.calendar.prefs.shows(self.calendar_view_id(), calendar);
        let tone = self.calendar_color(t, Some(calendar));
        let place = row_of(calendar);
        let mark = || tick(t, tone, on).mx(dp(1.));
        if let Some(field) = self.renaming_row(t, &place, mark(), cx) {
            return field.into_any_element();
        }
        let name = self.calendar.prefs.calendar_name(calendar).to_string();
        let go = place.clone();
        let button = div()
            .id(("calendar-name", i))
            .role(gpui::Role::CheckBox)
            .aria_label(name.clone())
            .aria_toggled(if on {
                gpui::Toggled::True
            } else {
                gpui::Toggled::False
            })
            .flex()
            .flex_1()
            .min_w(dp(0.))
            .h_full()
            .items_center()
            .gap(dp(10.))
            .pl(dp(10.))
            .child(mark())
            .child(
                div()
                    .min_w(dp(0.))
                    .truncate()
                    .text_color(if on { t.text } else { t.text2 })
                    .child(name.clone()),
            )
            .on_click(cx.listener({
                let go = go.clone();
                move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.go_to_row(go.clone(), cx)
                }
            }));
        let button = self.keyed_row(button, cursor, &place);
        let about = About::Calendar(calendar.account.clone(), calendar.id.clone());
        let button = self.tells_calendar_menu(button, about, cx);
        let pencil = ("calendar-rename", i);
        self.side_row(t, ("calendar-row", i), &place, cursor, cx)
            .cursor_pointer()
            .own_press()
            .press(t)
            .on_click(cx.listener(move |this, _, _, cx| this.go_to_row(go.clone(), cx)))
            .child(button)
            .child(self.rename_button(t, pencil, &name, &place, cursor, cx))
            .into_any_element()
    }
}

/// An account's calendars among what folds in the sidebar (`Nimbra::move_fold`).
fn fold_key(account: &str) -> String {
    format!("calendars:{account}")
}

/// A calendar's row in the sidebar.
fn row_of(calendar: &Calendar) -> SidebarRow {
    SidebarRow::OneCalendar {
        account: calendar.account.clone(),
        id: calendar.id.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_small_month_is_always_six_weeks() {
        for month in 1..=12 {
            let first = NaiveDate::from_ymd_opt(2027, month, 1).unwrap();
            let days = layout::month(first, chrono::Weekday::Mon, Some(6));
            assert_eq!(days.len(), 42);
            assert!(days.contains(&first));
            assert_eq!(days[7], layout::days_away(days[0], 7));
        }
    }
}
