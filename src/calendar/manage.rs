//! Whole calendars, added to an account that is connected or deleted from it: the menu of
//! the sidebar's rows, the New calendar sheet, and the yes asked before one goes. Both wait
//! out the Undo delay as every change does (`changes`, `sync`). An account's own calendar,
//! and one shared by someone else, are never deleted from here (`Calendar::deletable`).

use std::cell::RefCell;

use nimbra_core::calendar::{self as core, Account, Draft};

use super::super::keyboard_menus::{Keyed, focus_ring, keyed_place, on_show_menu};
use super::super::labels::{SheetBack, SheetNext, SheetOn, SheetPrev};
use super::super::menus::account_pill;
use super::changes::{Change, NOT_YET};
use super::sync::Done;
use super::*;
use crate::input::{InputEvent, TextInput};

/// What a menu in the sidebar is about.
#[derive(Clone, Debug, PartialEq)]
pub enum About {
    Account(String),
    /// By its account, and its id there.
    Calendar(String, String),
}

impl About {
    /// What a row of the sidebar is about, when it has this menu.
    pub fn row(row: &SidebarRow) -> Option<About> {
        match row {
            SidebarRow::CalendarAccount(id) => Some(About::Account(id.clone())),
            SidebarRow::OneCalendar { account, id } => {
                Some(About::Calendar(account.clone(), id.clone()))
            }
            _ => None,
        }
    }

    fn account(&self) -> &str {
        match self {
            About::Account(account) | About::Calendar(account, _) => account,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CalendarAction {
    New,
    Delete,
}

#[derive(Default)]
pub struct Managing {
    /// What the menu open was opened on.
    menu: Option<About>,
    sheet: Option<Sheet>,
    stops: RefCell<HashMap<Stop, gpui::FocusHandle>>,
}

/// The New calendar sheet.
struct Sheet {
    name: Entity<TextInput>,
    /// The account it goes in.
    account: String,
    /// Opened with no account in mind: it is picked in the sheet.
    picks: bool,
    _typed: gpui::Subscription,
}

/// The places Tab goes to in the sheet, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Stop {
    Name,
    Accounts,
    Connect,
    Cancel,
    Create,
}

impl Nimbra {
    fn calendar_account(&self, id: &str) -> Option<&Account> {
        let accounts = &self.calendar.prefs.accounts;
        accounts.iter().find(|account| account.id == id)
    }

    fn calendar_at(&self, account: &str, id: &str) -> Option<&Calendar> {
        let mut calendars = self.calendar.book.calendars.iter();
        calendars.find(|calendar| calendar.account == account && calendar.id == id)
    }

    /// `row` of the sidebar with its menu, under the pointer. `keyed`: the keys are on it, and
    /// Shift+F10 opens the menu there.
    pub(super) fn with_calendar_menu(
        &self,
        row: Stateful<Div>,
        about: About,
        keyed: bool,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        row.when(keyed, |d| d.child(keyed_place(Keyed::Calendar)))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, event: &gpui::MouseDownEvent, window, cx| {
                    this.open_calendar_menu(about.clone(), event.position, window, cx)
                }),
            )
    }

    /// The same menu for a screen reader, on the row's `button`.
    pub(super) fn tells_calendar_menu(
        &self,
        button: Stateful<Div>,
        about: About,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        on_show_menu(button, cx, move |this, window, cx| {
            this.open_calendar_menu_by_keys(about.clone(), window, cx)
        })
    }

    pub(in crate::app) fn open_calendar_menu(
        &mut self,
        about: About,
        at: gpui::Point<gpui::Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.calendar.managing.menu = Some(about);
        self.menu_at = (from_screen(at.x), from_screen(at.y));
        // A second right-click opens it again, never just closes it.
        self.menu_dismissed = None;
        self.toggle_menu(Menu::Calendar, window, cx);
    }

    /// What the menu open can do. Deleting is not offered where it cannot be done: Settings ›
    /// Calendar says why.
    fn calendar_actions(&self) -> Vec<CalendarAction> {
        let delete = match &self.calendar.managing.menu {
            Some(About::Calendar(account, id)) => self
                .calendar_at(account, id)
                .is_some_and(|calendar| calendar.deletable),
            Some(About::Account(_)) => false,
            None => return Vec::new(),
        };
        let delete = delete.then_some(CalendarAction::Delete);
        [CalendarAction::New].into_iter().chain(delete).collect()
    }

    pub(in crate::app) fn calendar_menu_items(
        &self,
        t: &Theme,
    ) -> Vec<(&'static str, SharedString, Hsla)> {
        let item = |action| match action {
            CalendarAction::New => ("plus", t!("calendar-new-calendar-menu"), t.text2),
            CalendarAction::Delete => ("trash", t!("calendar-delete-calendar-menu"), t.rose),
        };
        self.calendar_actions().into_iter().map(item).collect()
    }

    pub(in crate::app) fn run_calendar_menu(&mut self, index: usize, cx: &mut Context<Self>) {
        let action = self.calendar_actions().get(index).copied();
        match (action, self.calendar.managing.menu.take()) {
            (Some(CalendarAction::New), Some(about)) => {
                self.open_new_calendar(Some(about.account().to_string()), cx)
            }
            (Some(CalendarAction::Delete), Some(About::Calendar(account, id))) => {
                self.ask_delete_calendar(&account, &id, cx)
            }
            _ => {}
        }
    }

    /// The New calendar sheet, over the calendar's page: for `account`, or for one picked in
    /// it. With no account connected, the page offers to connect one.
    pub(in crate::app) fn open_new_calendar(
        &mut self,
        account: Option<String>,
        cx: &mut Context<Self>,
    ) {
        self.open_calendar(cx);
        let known = account.filter(|id| self.calendar_account(id).is_some());
        let picks = known.is_none();
        let Some(account) = known.or_else(|| self.first_account_in_view()) else {
            return;
        };
        let t = self.theme();
        let placeholder = t!("calendar-new-calendar-name");
        let name = cx.new(|cx| TextInput::new(cx, &placeholder, t.faint, t.violet));
        let typed = cx.subscribe(&name, |this, _, event: &InputEvent, cx| match event {
            InputEvent::Enter => this.create_typed_calendar(cx),
            InputEvent::Tab => this.step_calendar_sheet(Stop::Name, 1, cx),
            InputEvent::BackTab => this.step_calendar_sheet(Stop::Name, -1, cx),
            InputEvent::Changed => cx.notify(),
            _ => {}
        });
        self.pending_focus = Some(name.read(cx).focus_handle(cx));
        self.calendar.managing.sheet = Some(Sheet {
            name,
            account,
            picks,
            _typed: typed,
        });
        self.mail_views.hide();
        cx.notify();
    }

    fn first_account_in_view(&self) -> Option<String> {
        let spaces = self.calendar_spaces();
        let view = self.calendar_view_id();
        let accounts = &self.calendar.prefs.accounts;
        let in_view = |account: &&Account| spaces.get(&account.id).is_some_and(|id| id == view);
        let first = accounts.iter().find(in_view).or(accounts.first())?;
        Some(first.id.clone())
    }

    /// One of the calendar's own sheets is over it.
    pub(in crate::app) fn calendar_sheet_open(&self) -> bool {
        self.calendar.managing.sheet.is_some() || self.calendar.password.is_some()
    }

    /// Whether there was one to close.
    pub(in crate::app) fn close_calendar_sheet(&mut self, cx: &mut Context<Self>) -> bool {
        let password = self.calendar.password.take();
        if self.calendar.managing.sheet.take().is_none() && password.is_none() {
            return false;
        }
        self.pending_focus = Some(self.focus.clone());
        cx.notify();
        true
    }

    /// The name typed, and what is wrong with it for the account picked.
    fn typed_calendar(&self, sheet: &Sheet, cx: &App) -> (String, Option<SharedString>) {
        let name = sheet.name.read(cx).text().trim().to_string();
        let service = self.calendar_account(&sheet.account).map(|a| a.service);
        let too_long = service.filter(|s| name.chars().count() > s.longest_calendar_name());
        let wrong = too_long.map(|service| {
            t!(
                "calendar-name-too-long",
                service = service.name(),
                n = service.longest_calendar_name()
            )
        });
        (name, wrong)
    }

    fn create_typed_calendar(&mut self, cx: &mut Context<Self>) {
        let Some(sheet) = &self.calendar.managing.sheet else {
            return;
        };
        let (name, wrong) = self.typed_calendar(sheet, cx);
        if name.is_empty() || wrong.is_some() {
            return;
        }
        let account = sheet.account.clone();
        self.close_calendar_sheet(cx);
        self.add_calendar(account, name, cx);
    }

    pub(super) fn add_calendar(&mut self, account: String, name: String, cx: &mut Context<Self>) {
        // Nothing goes in it before its provider has it.
        let calendar = Calendar {
            id: format!("{NOT_YET}{}", Draft::new_key()),
            account,
            name: name.clone(),
            color: None,
            writable: false,
            primary: false,
            shown: true,
            video: false,
            own: false,
            answers: false,
            deletable: false,
            keeps_private: false,
            keeps_free: false,
            invites: false,
            reminds: Default::default(),
            own_reminders: false,
        };
        let is_listed = self.in_calendar_view(|_, view| view.lists(&calendar));
        self.change_calendar(
            Done {
                label: t!("calendar-list-added", name = name),
                changes: vec![Change::NewCalendar {
                    calendar: Box::new(calendar),
                }],
                ..Done::default()
            },
            cx,
        );
        // In an account of another Space, it is seen with every Space at once.
        if !is_listed {
            self.filter_calendar(None, cx);
        }
    }

    /// Asks before a calendar goes with all that is in it.
    pub(in crate::app) fn ask_delete_calendar(
        &mut self,
        account: &str,
        id: &str,
        cx: &mut Context<Self>,
    ) {
        self.open_calendar(cx);
        let calendar = self.calendar_at(account, id).filter(|c| c.deletable);
        if let Some(calendar) = calendar.cloned() {
            self.confirm = Some(Ask::DeleteCalendar(Box::new(calendar)));
        }
        cx.notify();
    }

    /// The question, what it does, and its yes.
    pub(in crate::app) fn delete_calendar_words(
        &self,
        calendar: &Calendar,
    ) -> (SharedString, SharedString, SharedString) {
        let account = self.calendar_account(&calendar.account);
        (
            t!(
                "calendar-delete-calendar-title",
                name = short(self.calendar.prefs.calendar_name(calendar), 40)
            ),
            t!(
                "calendar-delete-calendar-body",
                account = account.map_or("", |account| account.email.as_str()),
                service = account.map_or("", names::kept_at)
            ),
            t!("calendar-delete-calendar"),
        )
    }

    pub(in crate::app) fn delete_whole_calendar(
        &mut self,
        calendar: Calendar,
        cx: &mut Context<Self>,
    ) {
        // It may have gone, or been taken back by its owner, while the question was open.
        let name = self.calendar.prefs.calendar_name(&calendar).to_string();
        let now = self.calendar_at(&calendar.account, &calendar.id);
        if !now.is_some_and(|now| now.deletable) {
            self.tell_failure(t!("calendar-not-deleted", name = name));
            return;
        }
        self.change_calendar(
            Done {
                label: t!("calendar-list-deleted", name = name),
                changes: vec![Change::DeleteCalendar {
                    calendar: Box::new(calendar),
                }],
                ..Done::default()
            },
            cx,
        );
        self.put_away_form_out_of_view(cx);
    }

    /// Calendars their provider has made, each after how it showed until then, or `deleted`:
    /// what is ticked follows.
    pub(super) fn calendars_managed(
        &mut self,
        deleted: &[Change],
        made: Vec<(Calendar, Calendar)>,
    ) {
        if deleted.is_empty() && made.is_empty() {
            return;
        }
        for (until, made) in made {
            let home = self.calendar_space_of(&made.account);
            let prefs = &mut self.calendar.prefs;
            for view in [ALL_SPACES, home.as_str()] {
                if !view.is_empty() {
                    let on = prefs.shows(view, &until);
                    prefs.show(view, &made, on);
                }
            }
            if let Some(name) = prefs.names.get(&prefs::key_of(&until.account, &until.id)) {
                let key = prefs::key_of(&made.account, &made.id);
                prefs.names.insert(key, name.clone());
            }
            if let Some(color) = prefs.colors.get(&prefs::key_of(&until.account, &until.id)) {
                let key = prefs::key_of(&made.account, &made.id);
                prefs.colors.insert(key, *color);
            }
            prefs.forget_calendar(&until);
            if let Some(agenda) = self.calendar.agendas.get_mut(&made.account) {
                // Just made, it is known to be empty.
                let months: Vec<Month> = agenda.months.keys().copied().collect();
                let read = months.into_iter().map(|month| (month, made.id.clone()));
                agenda.read.extend(read);
                agenda.calendars.push(made);
            }
        }
        for change in deleted {
            if let Change::DeleteCalendar { calendar } = change {
                self.calendar.prefs.forget_calendar(calendar);
                let gone = prefs::key_of(&calendar.account, &calendar.id);
                crate::mcp::access::forget_calendars(move |key| key == gone);
            }
        }
        self.save_calendar_prefs();
    }

    /// Says that a whole calendar was not made or deleted. False for any other change.
    pub(super) fn say_calendar_failed(
        &mut self,
        change: &Change,
        error: &anyhow::Error,
        cx: &mut Context<Self>,
    ) -> bool {
        let name = |calendar| self.calendar.prefs.calendar_name(calendar).to_string();
        let (calendar, what) = match change {
            Change::NewCalendar { calendar } => {
                (calendar, t!("calendar-not-added", name = name(calendar)))
            }
            Change::DeleteCalendar { calendar } => {
                (calendar, t!("calendar-not-deleted", name = name(calendar)))
            }
            _ => return false,
        };
        let account = self.calendar_account(&calendar.account);
        let service = account.map_or("", names::kept_at);
        let is_new = matches!(change, Change::NewCalendar { .. });
        let why = if error.is::<core::SignInAgain>() {
            t!("calendar-allow-again", service = service)
        } else if error.is::<core::NotAllowed>() {
            t!("calendar-not-allowed", service = service)
        } else if error.is::<core::Changed>() && is_new {
            t!("calendar-name-taken")
        } else {
            sync::change_failed(error)
        };
        // Made or deleted all the same, maybe: not said to have failed.
        let words: SharedString = if error.is::<core::Unsure>() {
            why
        } else {
            format!("{what} {why}").into()
        };
        if error.is::<core::SignInAgain>() {
            let action = NoticeAction::AllowCalendars(calendar.account.clone());
            self.notice_action = Some((words.clone(), action));
        }
        self.tell_failure(words);
        cx.notify();
        true
    }

    /// The button of that notice: signs in again, asking for what the sign-in lacks.
    pub(in crate::app) fn allow_calendars(&mut self, account: &str, cx: &mut Context<Self>) {
        if let Some(account) = self.calendar_account(account).cloned() {
            self.connect_calendar_again(&account, cx);
        }
    }

    /// Settings › Calendar: every calendar as it is called, where it is, and why it cannot be
    /// deleted where it cannot.
    pub(in crate::app) fn calendars_to_manage(
        &self,
    ) -> Vec<(Calendar, String, Option<SharedString>)> {
        let calendars = self.calendar.book.calendars.iter();
        calendars
            .map(|calendar| {
                let account = self.calendar_account(&calendar.account);
                let why = if calendar.deletable || calendar.id.starts_with(NOT_YET) {
                    None
                } else if calendar.primary {
                    Some(t!("settings-calendar-main"))
                } else {
                    Some(t!("settings-calendar-not-yours"))
                };
                let place = account.map_or(String::new(), |account| {
                    format!("{} · {}", names::kept_at(account), account.email)
                });
                let called = Calendar {
                    name: self.calendar.prefs.calendar_name(calendar).to_string(),
                    ..calendar.clone()
                };
                (called, place, why)
            })
            .collect()
    }

    fn calendar_sheet_stop(&self, stop: Stop, cx: &App) -> gpui::FocusHandle {
        let mut stops = self.calendar.managing.stops.borrow_mut();
        stops
            .entry(stop)
            .or_insert_with(|| cx.focus_handle())
            .clone()
    }

    fn step_calendar_sheet(&mut self, from: Stop, by: isize, cx: &mut Context<Self>) {
        let Some(sheet) = &self.calendar.managing.sheet else {
            return;
        };
        let mut order = vec![Stop::Name];
        if sheet.picks {
            order.extend([Stop::Accounts, Stop::Connect]);
        }
        order.extend([Stop::Cancel, Stop::Create]);
        let at = order.iter().position(|stop| *stop == from).unwrap_or(0) as isize;
        let to = order[(at + by).rem_euclid(order.len() as isize) as usize];
        crate::ui::set_keyboard_focus(true);
        self.pending_focus = Some(match to {
            Stop::Name => sheet.name.read(cx).focus_handle(cx),
            stop => self.calendar_sheet_stop(stop, cx),
        });
        cx.notify();
    }

    /// ← → on the row of accounts.
    fn step_calendar_account(&mut self, by: isize, cx: &mut Context<Self>) {
        let Some(sheet) = &mut self.calendar.managing.sheet else {
            return;
        };
        let accounts = &self.calendar.prefs.accounts;
        let at = accounts.iter().position(|a| a.id == sheet.account);
        let to = at.and_then(|at| at.checked_add_signed(by));
        if let Some(account) = to.and_then(|to| accounts.get(to)) {
            sheet.account = account.id.clone();
            cx.notify();
        }
    }

    /// `el` as the sheet's place `stop`, with the keys the label sheet's places have.
    fn at_calendar_stop(
        &self,
        el: Stateful<Div>,
        stop: Stop,
        t: &Theme,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let focus = self.calendar_sheet_stop(stop, cx);
        let radius = if stop == Stop::Accounts { 13. } else { 10. };
        let el =
            el.track_focus(&focus)
                .key_context("LabelSheetStop")
                .child(focus_ring(focus.clone(), radius, t.focus))
                .on_action(cx.listener(move |this, _: &SheetNext, _, cx| {
                    this.step_calendar_sheet(stop, 1, cx)
                }))
                .on_action(cx.listener(move |this, _: &SheetPrev, _, cx| {
                    this.step_calendar_sheet(stop, -1, cx)
                }));
        if stop != Stop::Accounts {
            return el;
        }
        el.on_action(cx.listener(|this, _: &SheetBack, _, cx| this.step_calendar_account(-1, cx)))
            .on_action(cx.listener(|this, _: &SheetOn, _, cx| this.step_calendar_account(1, cx)))
    }

    pub(in crate::app) fn calendar_sheet_view(
        &self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement> {
        let sheet = self.calendar.managing.sheet.as_ref()?;
        let (name, wrong) = self.typed_calendar(sheet, cx);
        let ready = !name.is_empty() && wrong.is_none();
        let title = t!("calendar-new-calendar");
        let connect = sheet.picks.then(|| {
            let label = t!("calendar-connect-another");
            let el = button(t, ButtonKind::Ghost, &label, None)
                .id("calendar-sheet-connect")
                .a11y_button(label)
                .press_soft()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.close_calendar_sheet(cx);
                    this.open_settings_on(Some(settings_window::Tab::Calendar), None, cx);
                }));
            self.at_calendar_stop(el, Stop::Connect, t, cx)
                .into_any_element()
        });
        let cancel = button(t, ButtonKind::Ghost, &t!("calendar-cancel"), None)
            .id("calendar-sheet-cancel")
            .a11y_button(t!("calendar-cancel"))
            .press_soft()
            .on_click(cx.listener(|this, _, _, cx| {
                this.close_calendar_sheet(cx);
            }));
        let create = button(t, ButtonKind::Primary, &t!("labels-create"), None)
            .id("calendar-sheet-create")
            .a11y_button(t!("labels-create"))
            .press_soft()
            .when(!ready, |d| d.opacity(0.5))
            .on_click(cx.listener(|this, _, _, cx| this.create_typed_calendar(cx)));
        let place = match self.calendar_account(&sheet.account) {
            Some(account) if !sheet.picks => Some(meta(
                t!(
                    "calendar-new-calendar-in",
                    account = account.email.clone(),
                    service = names::kept_at(account)
                ),
                t.text3,
            )),
            _ => None,
        };
        Some(
            div()
                .id("calendar-sheet-scrim")
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .bg(t.scrim)
                .occlude()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        this.close_calendar_sheet(cx);
                    }),
                )
                .child(
                    div()
                        .id("calendar-sheet")
                        .role(gpui::Role::Dialog)
                        .aria_label(title.clone())
                        .w(dp(440.))
                        .max_w(gpui::relative(0.9))
                        .flex()
                        .flex_col()
                        .gap(dp(14.))
                        .p(dp(22.))
                        .rounded(dp(18.))
                        .bg(t.raised)
                        .border_1()
                        .border_color(t.border_strong)
                        .shadow(vec![shadow(
                            c(0x000000, if t.dark { 0.6 } else { 0.2 }),
                            30.,
                            80.,
                            -10.,
                        )])
                        .own_press()
                        .child(title_text(&title, 20., t.text))
                        .children(place)
                        .child(
                            div()
                                .px(dp(12.))
                                .py(dp(8.))
                                .rounded(dp(10.))
                                .bg(t.hover)
                                .border_1()
                                .border_color(t.border)
                                .text_size(dp(14.))
                                .child(sheet.name.clone()),
                        )
                        .children(wrong.map(|words| {
                            meta(words.clone(), t.error)
                                .id("calendar-sheet-wrong")
                                .role(gpui::Role::Alert)
                                .aria_label(words)
                        }))
                        .when(sheet.picks, |d| {
                            d.child(self.calendar_account_choice(t, &sheet.account, cx))
                        })
                        .child(crate::ui::dialog_buttons(
                            connect,
                            [
                                self.at_calendar_stop(cancel, Stop::Cancel, t, cx)
                                    .into_any_element(),
                                self.at_calendar_stop(create, Stop::Create, t, cx)
                                    .into_any_element(),
                            ],
                        )),
                ),
        )
    }

    /// The account the new calendar goes in, as the label sheet has its own.
    fn calendar_account_choice(
        &self,
        t: &Theme,
        chosen: &str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let accounts = &self.calendar.prefs.accounts;
        let pills = accounts
            .iter()
            .enumerate()
            .map(|(n, account)| {
                let on = account.id == chosen;
                let name = short(&self.calendar.prefs.account_label(account), 40);
                let said = self.calendar.prefs.account_name(account);
                let said = format!("{said}, {}", self.account_said(account));
                let logo = names::service_logo(t, account.service, 14.).mx(dp(2.));
                let id = account.id.clone();
                account_pill(
                    t,
                    ("calendar-sheet-account", n),
                    on,
                    logo.into_any_element(),
                    name,
                )
                .role(gpui::Role::RadioButton)
                .aria_label(said)
                .aria_selected(on)
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(sheet) = &mut this.calendar.managing.sheet {
                        sheet.account = id.clone();
                    }
                    cx.notify();
                }))
            })
            .collect::<Vec<_>>();
        let stop = div()
            .id("calendar-sheet-accounts")
            .relative()
            .flex()
            .flex_wrap()
            .gap(dp(6.))
            .role(gpui::Role::RadioGroup)
            .aria_label(t!("labels-account"));
        div()
            .flex()
            .flex_col()
            .gap(dp(6.))
            .child(meta(t!("labels-account"), t.text3))
            .child(
                self.at_calendar_stop(stop, Stop::Accounts, t, cx)
                    .children(pills),
            )
    }
}

/// What is said of the calendars in `left` that were to be deleted after a change that failed.
pub(super) fn undeleted(prefs: &CalendarPrefs, left: &[Change]) -> Vec<SharedString> {
    let not_deleted = |change: &Change| match change {
        Change::DeleteCalendar { calendar } => {
            let name = prefs.calendar_name(calendar).to_string();
            Some(t!("calendar-not-deleted", name = name))
        }
        _ => None,
    };
    left.iter().filter_map(not_deleted).collect()
}
