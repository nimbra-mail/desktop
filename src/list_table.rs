//! The list as a table (Settings › Appearance › Show as a table): each email on one line under
//! the titles of its columns. Who it is from and its subject are always there; the account,
//! the labels and the start of the email are chosen with a right-click on the titles, and
//! the columns take the width they are dragged to.
//!
//! The titles do not sort: the list holds the pages loaded so far, newest first, and
//! sorting those alone would pass for the whole mailbox.

use gpui::{
    Context, FontWeight, InteractiveElement as _, MouseButton, ParentElement as _, SharedString,
    Stateful, Styled as _, Window, div,
};

use super::list::{LIST_LEFT, LIST_RIGHT, ROW_PAD, RowText, sender_column};
use super::menus::Menu;
use super::{Nimbra, View};
use crate::theme::Theme;
use crate::ui::{dp, from_screen};

/// Between two columns, as between the parts of a row's line.
pub(super) const COLUMN_GAP: f32 = 8.;
/// The narrowest a column is dragged to.
const COLUMN_MIN: f32 = 90.;
/// The widest the sender's column is dragged to.
const SENDER_MAX: f32 = 420.;
/// The widest the labels' column is dragged to.
const LABELS_MAX: f32 = 360.;
/// The labels' column until it is dragged.
const LABELS_WIDTH: f32 = 150.;
/// The account's column.
const ACCOUNT_WIDTH: f32 = 120.;
/// What the subject keeps: a column with no room past it is left out.
const SUBJECT_LEAST: f32 = 200.;

/// The columns of one-line rows before the subject, which has the rest up to the time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Columns {
    /// Under titles, rather than rows of one line alone.
    pub(super) table: bool,
    pub(super) sender: f32,
    pub(super) account: Option<f32>,
    pub(super) labels: Option<f32>,
    /// The start of the email after its subject.
    pub(super) preview: bool,
}

impl Columns {
    /// Those `look` asks for in a list `width` wide; the account's only where the list is of
    /// several (`accounts`).
    pub(super) fn of(look: &crate::list_look::ListLook, width: f32, accounts: bool) -> Columns {
        let room = (width - 120.).max(0.);
        let sender = look.sender_width.map_or(sender_column(width), |wide| {
            wide.min(SENDER_MAX).min(room / 2.).max(COLUMN_MIN)
        });
        let mut left = room - sender - SUBJECT_LEAST;
        let mut column = |wanted: bool, least: f32, wide: f32| {
            (wanted && left >= least + COLUMN_GAP).then(|| {
                let wide = wide.min(left - COLUMN_GAP);
                left -= wide + COLUMN_GAP;
                wide
            })
        };
        let account = column(
            accounts && look.account_column,
            ACCOUNT_WIDTH,
            ACCOUNT_WIDTH,
        );
        let labels = column(
            look.labels_column,
            COLUMN_MIN,
            look.labels_width
                .map_or(LABELS_WIDTH, |wide| wide.clamp(COLUMN_MIN, LABELS_MAX)),
        );
        Columns {
            table: true,
            sender,
            account,
            labels,
            preview: !look.hide_preview,
        }
    }

    /// The columns between the sender's and the subject.
    pub(super) fn between(self) -> impl Iterator<Item = f32> {
        self.account.into_iter().chain(self.labels)
    }

    /// Where the subject starts, from where the sender does.
    pub(super) fn before_subject(self) -> f32 {
        self.sender + COLUMN_GAP + self.between().map(|wide| wide + COLUMN_GAP).sum::<f32>()
    }
}

/// A column with a width of its own to drag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Dragged {
    Sender,
    Labels,
}

/// A column's border held: which, where the press was, and how wide the column was then.
pub(super) type ColumnGrab = (Dragged, f32, f32);

/// What the titles' right-click menu does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ColumnChoice {
    Preview,
    Labels,
    Account,
    ResetWidths,
    NoTable,
}

impl ColumnChoice {
    pub(super) fn label(self) -> SharedString {
        match self {
            ColumnChoice::Preview => t!("settings-column-preview"),
            ColumnChoice::Labels => t!("settings-column-labels"),
            ColumnChoice::Account => t!("settings-column-account"),
            ColumnChoice::ResetWidths => t!("list-columns-reset"),
            ColumnChoice::NoTable => t!("list-columns-off"),
        }
    }
}

impl Nimbra {
    /// The columns of the list's rows, `text` being how they are written.
    pub(super) fn columns(&self, text: &RowText) -> Columns {
        let width = self.list_w();
        if !self.look.column_titles || !text.one_line {
            return Columns {
                table: false,
                sender: sender_column(width),
                account: None,
                labels: None,
                preview: true,
            };
        }
        Columns::of(&self.look, width, self.mailbox.is_every())
    }

    /// Over rows of one line, what each column is, in line with them. Right-click chooses
    /// the columns; the line after one drags its width.
    pub(super) fn column_titles(
        &self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<gpui::Div>> {
        let text = self.row_text();
        let columns = self.columns(&text);
        if !columns.table {
            return None;
        }
        let who = match self.mailbox.base() {
            View::Sent | View::Drafts | View::Scheduled => t!("compose-to"),
            _ => t!("smart-field-from"),
        };
        let title = |words: SharedString, wide: f32| {
            div()
                .relative()
                .flex()
                .flex_none()
                .items_center()
                .h_full()
                .w(dp(wide))
                .child(div().min_w(dp(0.)).truncate().child(words))
        };
        Some(
            div()
                .id("column-titles")
                .debug_selector(|| "column-titles".into())
                .flex()
                .flex_none()
                .items_center()
                .gap(dp(COLUMN_GAP))
                .h(dp(28.))
                .pl(dp(LIST_LEFT + 2. * ROW_PAD + text.avatar))
                .pr(dp(LIST_RIGHT + ROW_PAD))
                .border_b_1()
                .border_color(t.border)
                .text_size(dp(12.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(t.text3)
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(|this, event: &gpui::MouseDownEvent, window, cx| {
                        this.open_columns_menu(event.position, window, cx)
                    }),
                )
                .child(title(who, columns.sender).child(self.column_edge(
                    t,
                    Dragged::Sender,
                    columns.sender,
                    cx,
                )))
                .children(
                    columns
                        .account
                        .map(|wide| title(t!("settings-column-account"), wide)),
                )
                .children(columns.labels.map(|wide| {
                    title(t!("settings-column-labels"), wide).child(self.column_edge(
                        t,
                        Dragged::Labels,
                        wide,
                        cx,
                    ))
                }))
                .child(
                    div()
                        .flex_1()
                        .min_w(dp(0.))
                        .truncate()
                        .child(t!("smart-field-subject")),
                )
                .child(div().flex_none().child(t!("list-column-received"))),
        )
    }

    /// The line after a column's title, in the gap before the next: drag it to size the
    /// column, double-click it for its first width.
    fn column_edge(
        &self,
        t: &Theme,
        column: Dragged,
        wide: f32,
        cx: &mut Context<Self>,
    ) -> Stateful<gpui::Div> {
        let held = self.column_grab.is_some_and(|(held, ..)| held == column);
        let (line, lit) = (t.border_strong, t.text3);
        let id = match column {
            Dragged::Sender => "column-edge-from",
            Dragged::Labels => "column-edge-labels",
        };
        div()
            .id(id)
            .debug_selector(move || id.into())
            .group("column-edge")
            .absolute()
            .top_0()
            .bottom_0()
            .right(dp(-COLUMN_GAP))
            .w(dp(COLUMN_GAP))
            .flex()
            .items_center()
            .justify_center()
            .cursor(gpui::CursorStyle::ResizeLeftRight)
            .child(
                div()
                    .w(dp(1.))
                    .h(dp(12.))
                    .bg(if held { lit } else { line })
                    .group_hover("column-edge", move |s| s.bg(lit)),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    if event.click_count == 2 {
                        this.column_grab = None;
                        this.size_column(column, None);
                        this.set_look(this.look, cx);
                    } else {
                        this.column_grab = Some((column, from_screen(event.position.x), wide));
                    }
                }),
            )
    }

    /// `column` as wide as `wide`, no further than it shows, so dragging back moves it at
    /// once; None for its first width.
    fn size_column(&mut self, column: Dragged, wide: Option<f32>) {
        match column {
            Dragged::Sender => self.look.sender_width = wide,
            Dragged::Labels => self.look.labels_width = wide,
        }
        if wide.is_some() {
            let shown = self.columns(&self.row_text());
            match column {
                Dragged::Sender => self.look.sender_width = Some(shown.sender),
                Dragged::Labels => self.look.labels_width = shown.labels,
            }
        }
    }

    /// The pointer moved with a column's border held. False when none is.
    pub(super) fn drag_column(
        &mut self,
        event: &gpui::MouseMoveEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some((column, start, wide)) = self.column_grab else {
            return false;
        };
        if event.pressed_button == Some(MouseButton::Left) {
            self.size_column(column, Some(wide + from_screen(event.position.x) - start));
            cx.notify();
        } else {
            self.drop_column(cx);
        }
        true
    }

    /// The border is let go: the width is kept for the next launch.
    pub(super) fn drop_column(&mut self, cx: &mut Context<Self>) {
        if self.column_grab.take().is_some() {
            self.set_look(self.look, cx);
        }
    }

    fn open_columns_menu(
        &mut self,
        at: gpui::Point<gpui::Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.menu_at = (from_screen(at.x), from_screen(at.y));
        self.menu_dismissed = None;
        self.toggle_menu(Menu::Columns, window, cx);
    }

    /// The titles' menu: each column to show or not, then what undoes the rest.
    pub(super) fn column_choices(&self) -> Vec<ColumnChoice> {
        let mut choices = vec![ColumnChoice::Preview, ColumnChoice::Labels];
        if self.mailbox.is_every() {
            choices.push(ColumnChoice::Account);
        }
        if self.look.sender_width.is_some() || self.look.labels_width.is_some() {
            choices.push(ColumnChoice::ResetWidths);
        }
        choices.push(ColumnChoice::NoTable);
        choices
    }

    /// Whether `choice` is a column shown now; None when it is no column.
    pub(super) fn column_shown(&self, choice: ColumnChoice) -> Option<bool> {
        match choice {
            ColumnChoice::Preview => Some(!self.look.hide_preview),
            ColumnChoice::Labels => Some(self.look.labels_column),
            ColumnChoice::Account => Some(self.look.account_column),
            ColumnChoice::ResetWidths | ColumnChoice::NoTable => None,
        }
    }

    pub(super) fn choose_column(&mut self, choice: ColumnChoice, cx: &mut Context<Self>) {
        let mut look = self.look;
        match choice {
            ColumnChoice::Preview => look.hide_preview = !look.hide_preview,
            ColumnChoice::Labels => look.labels_column = !look.labels_column,
            ColumnChoice::Account => look.account_column = !look.account_column,
            ColumnChoice::ResetWidths => (look.sender_width, look.labels_width) = (None, None),
            ColumnChoice::NoTable => look.set_table(false),
        }
        self.set_look(look, cx);
    }

    /// A row's account in its column: its name, by its colour where accounts have theirs.
    pub(super) fn account_cell(&self, t: &Theme, mail: &crate::data::Mail, wide: f32) -> gpui::Div {
        let name = self
            .account_ref(self.account_of(mail))
            .map(|account| SharedString::from(account.shown_name().to_string()))
            .unwrap_or_default();
        div()
            .debug_selector(|| "row-account".into())
            .flex_none()
            .w(dp(wide))
            .truncate()
            .text_color(t.text2)
            .child(name)
    }
}
