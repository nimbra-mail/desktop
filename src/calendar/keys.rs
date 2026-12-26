//! The calendar's keys. Those that also work in the mail are in the shortcuts' table
//! (`shortcuts::TABLE`), where they can be changed; those here are on the page alone, or in
//! the form.

use gpui::{KeyBinding, actions};
use nimbra_core::calendar::{Answer, Times};

use super::super::keyboard_menus::ContextMenu;
use super::form::CONTEXT as FORM;
use super::*;

/// The page has the keys: not a field, the form, or the sidebar.
pub const PAGE: &str = "Calendar && !Sidebar && !TextInput && !CalendarForm";
/// The calendar has the window, the keys on its page or in the sidebar: where the mail's
/// shortcuts that work there too do (`shortcuts::ON_CALENDAR`).
pub const ANYWHERE: &str = "Calendar && !TextInput && !CalendarForm";
/// A button of the form has them, or a time offered beside it: a field moves on by itself.
const BUTTON: &str = "CalendarForm && !TextInput";
/// The sidebar has them, beside the page.
const SIDE: &str = "Calendar && Sidebar && !TextInput";
/// An email's invitation is answered with the keys of the card.
const MAIL: &str = "Mail && !Sidebar && !TextInput && !CalendarForm";
/// In the window's context while a request to move a meeting shows in the mail.
pub const ASKING: &str = "Mail Asking";
/// The times it offers have the keys then.
const TIMES: &str = "Asking && !TextInput && !CalendarForm";

actions!(
    calendar,
    [
        OpenCalendar,
        NewEvent,
        ToggleDayPanel,
        ShowMail,
        CalendarBefore,
        CalendarAfter,
        CalendarToday,
        CalendarDay,
        CalendarWeek,
        EventNext,
        EventPrev,
        EventYes,
        EventMaybe,
        EventNo,
        EventEdit,
        EventDelete,
        SolveClash,
        PickFirst,
        PickSecond,
        PickThird,
        SendAsk,
        EverySpace,
        ToTheSidebar,
        ToThePage,
        CalendarFold,
        CalendarUnfold,
        CalendarRename,
        SaveEvent,
        CloseForm,
        FormNext,
        FormPrev,
        ChoiceNext,
        ChoicePrev,
        ChoiceTake,
        DateBefore,
        DateAfter,
        EventColor,
        EventDuplicate,
        LeaveColors,
    ]
);

/// The keys of the page, the sidebar beside it, the form and the times of a request, bound
/// after the shortcuts' table: a shortcut that was given one of them for the mail leaves it to the calendar here,
/// which shows it in its hints.
pub fn page_bindings() -> Vec<KeyBinding> {
    let (page, side, form) = (Some(PAGE), Some(SIDE), Some(FORM));
    let colors = Some(super::colors::CONTEXT);
    let (times, which) = (Some(TIMES), Some(super::series::CONTEXT));
    vec![
        KeyBinding::new("1", PickFirst, times),
        KeyBinding::new("2", PickSecond, times),
        KeyBinding::new("3", PickThird, times),
        KeyBinding::new("1", PickFirst, which),
        KeyBinding::new("2", PickSecond, which),
        KeyBinding::new("3", PickThird, which),
        KeyBinding::new("1", ShowMail, page),
        KeyBinding::new("2", PickSecond, page),
        KeyBinding::new("3", PickThird, page),
        KeyBinding::new("left", CalendarBefore, page),
        KeyBinding::new("right", CalendarAfter, page),
        KeyBinding::new("t", CalendarToday, page),
        KeyBinding::new("d", CalendarDay, page),
        KeyBinding::new("w", CalendarWeek, page),
        KeyBinding::new("m", EventMaybe, page),
        KeyBinding::new("j", EventNext, page),
        KeyBinding::new("down", EventNext, page),
        KeyBinding::new("k", EventPrev, page),
        KeyBinding::new("up", EventPrev, page),
        KeyBinding::new("y", EventYes, page),
        KeyBinding::new("n", EventNo, page),
        KeyBinding::new("e", EventEdit, page),
        KeyBinding::new("enter", SolveClash, page),
        KeyBinding::new("backspace", EventDelete, page),
        KeyBinding::new("delete", EventDelete, page),
        KeyBinding::new("tab", ToTheSidebar, page),
        KeyBinding::new("tab", ToThePage, side),
        KeyBinding::new("right", CalendarUnfold, side),
        KeyBinding::new("left", CalendarFold, side),
        KeyBinding::new("e", CalendarRename, side),
        KeyBinding::new("f2", CalendarRename, side),
        KeyBinding::new("j", Next, side),
        KeyBinding::new("down", Next, side),
        KeyBinding::new("k", Prev, side),
        KeyBinding::new("up", Prev, side),
        KeyBinding::new("enter", Confirm, side),
        KeyBinding::new("escape", CloseForm, form),
        KeyBinding::new("tab", FormNext, Some(BUTTON)),
        KeyBinding::new("shift-tab", FormPrev, Some(BUTTON)),
        KeyBinding::new("up", ChoicePrev, form),
        KeyBinding::new("down", ChoiceNext, form),
        KeyBinding::new("enter", ChoiceTake, form),
        KeyBinding::new("left", DateBefore, form),
        KeyBinding::new("right", DateAfter, form),
        KeyBinding::new("shift-c", EventColor, page),
        KeyBinding::new("shift-d", EventDuplicate, page),
        KeyBinding::new("left", DateBefore, colors),
        KeyBinding::new("right", DateAfter, colors),
        KeyBinding::new("up", ChoicePrev, colors),
        KeyBinding::new("down", ChoiceNext, colors),
        KeyBinding::new("enter", ChoiceTake, colors),
        KeyBinding::new("space", ChoiceTake, colors),
        KeyBinding::new("escape", CloseForm, colors),
        KeyBinding::new("tab", LeaveColors, colors),
        KeyBinding::new("shift-tab", LeaveColors, colors),
    ]
}

/// Those keys, as `shortcuts::key_of` writes them.
pub fn page_keys() -> Vec<String> {
    page_bindings()
        .iter()
        .map(crate::shortcuts::key_of)
        .collect()
}

/// The keys that a shortcut may take from the calendar, bound before the table: an
/// invitation's answers in the mail, and those with ⌘ or ⌃.
pub fn bindings() -> Vec<KeyBinding> {
    let (page, form, mail) = (Some(PAGE), Some(FORM), Some(MAIL));
    let mut keys = vec![
        KeyBinding::new("y", EventYes, mail),
        KeyBinding::new("m", EventMaybe, mail),
        KeyBinding::new("n", EventNo, mail),
    ];
    for enter in ["cmd-enter", "ctrl-enter"] {
        keys.push(KeyBinding::new(enter, SaveEvent, form));
        keys.push(KeyBinding::new(enter, SendAsk, page));
        keys.push(KeyBinding::new(enter, SendAsk, mail));
    }
    keys.push(KeyBinding::new(ALL_SPACES, EverySpace, Some("Calendar")));
    // The menu of a calendar's row (`manage`).
    for key in ["shift-f10", "menu"] {
        keys.push(KeyBinding::new(key, ContextMenu, Some(SIDE)));
    }
    keys
}

/// The key of every Space at once.
const ALL_SPACES: &str = if cfg!(target_os = "macos") {
    "ctrl-0"
} else {
    "alt-0"
};

/// The hint of that key: nothing once a shortcut has it.
pub fn all_spaces_hint() -> &'static str {
    if crate::shortcuts::in_table(ALL_SPACES) {
        ""
    } else {
        ALL_SPACES_KEY
    }
}

/// How it is shown.
pub const ALL_SPACES_KEY: &str = if cfg!(target_os = "macos") {
    "⌃0"
} else {
    "⌥0"
};

impl Nimbra {
    fn is_solving_on_page(&self) -> bool {
        self.calendar.open && self.calendar.solving.is_some()
    }

    /// The open card asks before it deletes its event.
    fn is_asking_to_delete(&self) -> bool {
        self.calendar.deleting && self.open_event().is_some()
    }

    fn answer_key(&mut self, answer: Answer, cx: &mut Context<Self>) -> bool {
        if (self.is_plan_on_screen() && self.calendar.card.is_none()) || self.window_covered() {
            return false;
        }
        self.answer_open_event(answer, cx)
            || (self.reads_mail() && self.answer_mail_invitation(answer, cx))
    }

    /// Esc: what is open over the calendar, then the day panel's, then the page itself.
    /// Whether there was something to close.
    pub(in crate::app) fn dismiss_calendar(&mut self, cx: &mut Context<Self>) -> bool {
        if self.stop_renaming(false, cx) || self.stop_picking_zone(cx) {
            return true;
        }
        let calendar = &mut self.calendar;
        if calendar.drag.take().is_some_and(|drag| drag.is_moving()) {
            cx.notify();
            return true;
        }
        if calendar.form.is_some() {
            self.close_form(cx);
            return true;
        }
        if calendar.coloring.is_some() {
            self.stop_coloring(cx);
            return true;
        }
        if calendar.deleting {
            calendar.deleting = false;
            cx.notify();
            return true;
        }
        if self.stop_editing_ask(cx) {
            return true;
        }
        if self.leave_found_event(cx) {
            return true;
        }
        let calendar = &mut self.calendar;
        if calendar.card.is_some() {
            calendar.close_over();
            cx.notify();
            return true;
        }
        // Beside the mail: back to the hours, then nothing moves.
        if !calendar.open && self.is_plan_on_screen() {
            if self.is_ask_on_screen() {
                self.pick_beside_mail(cx);
            } else {
                self.drop_plan(cx);
            }
            return true;
        }
        if self.calendar.open {
            self.close_calendar(cx);
            return true;
        }
        false
    }

    /// The page's keys, on the window's root.
    pub(in crate::app) fn on_calendar_keys<E: InteractiveElement>(
        root: E,
        cx: &mut Context<Self>,
    ) -> E {
        root.on_action(cx.listener(|this, _: &OpenCalendar, _, cx| {
            if !this.window_covered() {
                this.open_calendar(cx)
            }
        }))
        .on_action(cx.listener(|this, _: &NewEvent, _, cx| {
            if !this.window_covered() {
                this.new_event(cx)
            }
        }))
        .on_action(cx.listener(|this, _: &ToggleDayPanel, _, cx| {
            if !this.window_covered() {
                this.toggle_day_panel(cx)
            }
        }))
        .on_action(cx.listener(|this, _: &ShowMail, _, cx| {
            if this.is_choosing_times() {
                this.take_times_at(0, cx)
            } else if this.is_solving_on_page() {
                this.pick_time(0, cx)
            } else {
                this.close_calendar(cx)
            }
        }))
        .on_action(cx.listener(|this, _: &PickFirst, _, cx| this.pick_time(0, cx)))
        .on_action(cx.listener(|this, _: &PickSecond, _, cx| {
            if this.is_choosing_times() {
                this.take_times_at(1, cx)
            } else {
                this.pick_time(1, cx)
            }
        }))
        .on_action(cx.listener(|this, _: &PickThird, _, cx| {
            if this.is_choosing_times() {
                this.take_times_at(2, cx)
            } else {
                this.pick_time(2, cx)
            }
        }))
        .on_action(cx.listener(|this, _: &CalendarBefore, _, cx| this.step_calendar(-1, cx)))
        .on_action(cx.listener(|this, _: &CalendarAfter, _, cx| this.step_calendar(1, cx)))
        .on_action(cx.listener(|this, _: &CalendarToday, _, cx| this.go_today(cx)))
        .on_action(cx.listener(|this, _: &CalendarDay, _, cx| {
            this.calendar.turn_page(cx);
            this.set_calendar_span(Span::Day, cx)
        }))
        .on_action(cx.listener(|this, _: &CalendarWeek, _, cx| {
            this.calendar.turn_page(cx);
            this.set_calendar_span(Span::Week, cx)
        }))
        .on_action(cx.listener(|this, _: &EventNext, _, cx| this.step_event(1, cx)))
        .on_action(cx.listener(|this, _: &EventPrev, _, cx| this.step_event(-1, cx)))
        .on_action(cx.listener(|this, _: &EventYes, _, cx| {
            if !this.answer_key(Answer::Yes, cx) {
                cx.propagate()
            }
        }))
        .on_action(cx.listener(|this, _: &EventNo, _, cx| {
            if !this.answer_key(Answer::No, cx) {
                cx.propagate()
            }
        }))
        // M answers Maybe on the open card, and shows the month otherwise.
        .on_action(cx.listener(|this, _: &EventMaybe, _, cx| {
            if this.answer_key(Answer::Maybe, cx) {
                return;
            }
            if this.calendar.open && this.calendar.card.is_none() && !this.is_solving_on_page() {
                this.set_calendar_span(Span::Month, cx)
            } else {
                cx.propagate()
            }
        }))
        .on_action(cx.listener(|this, _: &EventEdit, _, cx| this.edit_open_event(cx)))
        .on_action(cx.listener(|this, _: &EventDuplicate, _, cx| this.duplicate_open_event(cx)))
        .on_action(cx.listener(|this, _: &EventColor, _, cx| this.color_open_card(cx)))
        .on_action(cx.listener(|this, _: &EventDelete, _, cx| this.delete_open_event(None, cx)))
        .on_action(cx.listener(|this, _: &SolveClash, _, cx| {
            if this.is_choosing_times() {
                return;
            }
            if this.is_asking_to_delete() {
                this.delete_open_event(Some(Times::This), cx)
            } else {
                this.solve_open_event(cx)
            }
        }))
        .on_action(cx.listener(|this, _: &SendAsk, _, cx| {
            if this.is_ask_on_screen() && !this.window_covered() {
                this.send_ask(cx)
            } else {
                cx.propagate()
            }
        }))
        .on_action(cx.listener(|this, _: &EverySpace, _, cx| this.filter_calendar(None, cx)))
        .on_action(cx.listener(|this, _: &ToTheSidebar, window, cx| {
            if this.enter_card_links(window, cx) {
                cx.notify();
            } else {
                this.focus_sidebar(cx)
            }
        }))
        .on_action(cx.listener(|this, _: &ToThePage, _, cx| this.leave_sidebar(cx)))
        .on_action(cx.listener(|this, _: &CalendarFold, _, cx| this.fold_at_cursor(cx)))
        .on_action(cx.listener(|this, _: &CalendarUnfold, _, cx| this.unfold_at_cursor(cx)))
        .on_action(cx.listener(|this, _: &CalendarRename, _, cx| this.rename_at_cursor(cx)))
    }
}
