//! Connecting a calendar over CalDAV: the sheet that asks for an address, a password and, when
//! the address does not say it, the server. The other providers have their own page in the
//! browser (`connect.rs`).

use nimbra_core::calendar::caldav::{self, SignInAsked, SignInRefused};
use nimbra_core::calendar::{Account, Provider, Service};

use super::super::keyboard_menus::focus_ring;
use super::super::labels::{SheetNext, SheetPrev};
use super::sync::Trouble;
use super::*;
use crate::input::{InputEvent, TextInput};

pub struct PasswordSheet {
    user: Entity<TextInput>,
    password: Entity<TextInput>,
    server: Entity<TextInput>,
    /// The server written there by Nimbra, for the address it was found for: the user agrees
    /// to it by connecting again, for that address and no other.
    suggested: Option<String>,
    /// What is said is that the calendars are there, and it stays until they agreed to it.
    asks_to_agree: bool,
    cancel: gpui::FocusHandle,
    connect: gpui::FocusHandle,
    /// The server is being asked.
    busy: bool,
    error: Option<SharedString>,
    _typed: Vec<gpui::Subscription>,
}

impl PasswordSheet {
    /// The places Tab goes to, in order.
    fn order(&self, cx: &App) -> [gpui::FocusHandle; 5] {
        [
            self.user.read(cx).focus_handle(cx),
            self.password.read(cx).focus_handle(cx),
            self.server.read(cx).focus_handle(cx),
            self.cancel.clone(),
            self.connect.clone(),
        ]
    }

    fn asked(&self, cx: &App) -> SignInAsked {
        let text = |input: &Entity<TextInput>| input.read(cx).text().trim().to_string();
        SignInAsked {
            user: text(&self.user),
            password: text(&self.password),
            server: text(&self.server),
        }
    }

    fn is_ready(&self, cx: &App) -> bool {
        let asked = self.asked(cx);
        !self.busy && !asked.user.is_empty() && !asked.password.is_empty()
    }
}

/// What the user can do about a sign-in that was refused.
fn refused(refused: &SignInRefused, user: &str) -> SharedString {
    let domain = user.rsplit_once('@').map(|(_, domain)| domain);
    let domain = domain.unwrap_or_default().to_ascii_lowercase();
    match refused {
        SignInRefused::NoAddress => t!("calendar-password-no-address"),
        SignInRefused::NoServer => t!("calendar-password-no-server"),
        SignInRefused::NotFound => t!("calendar-password-not-found"),
        SignInRefused::Elsewhere(server) => {
            t!("calendar-password-elsewhere", server = server.as_str())
        }
        SignInRefused::Password => match domain.as_str() {
            "icloud.com" | "me.com" | "mac.com" => t!("accounts-use-app-password-apple"),
            "yahoo.com" | "ymail.com" | "rocketmail.com" => t!("accounts-use-app-password-yahoo"),
            _ => t!("calendar-password-refused"),
        },
    }
}

impl Nimbra {
    /// The sheet, over the calendar's page: empty, or for `again`, an account to sign in to
    /// once more.
    pub(in crate::app) fn open_calendar_password(
        &mut self,
        again: Option<&Account>,
        cx: &mut Context<Self>,
    ) {
        self.open_calendar(cx);
        self.calendar.connect_failed = None;
        let t = self.theme();
        let field = |hint: fn() -> SharedString, text: &str, cx: &mut Context<Self>| {
            cx.new(|cx| {
                let mut input = TextInput::translated(cx, hint, t.faint, t.violet);
                input.set(text.to_string(), usize::MAX, cx);
                input
            })
        };
        let known = again.map_or("", |account| account.email.as_str());
        let server = again.and_then(|account| account.server.as_deref());
        let user = field(|| "ana@example.com".into(), known, cx);
        let password = field(SharedString::default, "", cx);
        password.update(cx, |input, _| input.set_secret(true));
        let server = field(
            || t!("calendar-password-server-hint"),
            server.unwrap_or_default(),
            cx,
        );
        let typed = [&user, &password, &server].map(|input| {
            cx.subscribe(input, |this, input, event: &InputEvent, cx| {
                let focus = input.read(cx).focus_handle(cx);
                match event {
                    InputEvent::Enter => this.sign_in_with_password(cx),
                    InputEvent::Tab => this.step_calendar_password(&focus, 1, cx),
                    InputEvent::BackTab => this.step_calendar_password(&focus, -1, cx),
                    InputEvent::Changed => this.calendar_password_typed(&input, cx),
                    _ => {}
                }
            })
        });
        let first = if again.is_some() { &password } else { &user };
        self.pending_focus = Some(first.read(cx).focus_handle(cx));
        self.calendar.password = Some(PasswordSheet {
            user,
            password,
            server,
            suggested: None,
            asks_to_agree: false,
            cancel: cx.focus_handle(),
            connect: cx.focus_handle(),
            busy: false,
            error: None,
            _typed: typed.into(),
        });
        self.mail_views.hide();
        cx.notify();
    }

    fn calendar_password_typed(&mut self, input: &Entity<TextInput>, cx: &mut Context<Self>) {
        let Some(sheet) = &mut self.calendar.password else {
            return;
        };
        cx.notify();
        let written = sheet.server.read(cx).text().to_string();
        if sheet
            .suggested
            .as_ref()
            .is_some_and(|suggested| *suggested == written)
        {
            if *input == sheet.user {
                // Found for another address: the new one's password has no place there.
                sheet
                    .server
                    .update(cx, |input, cx| input.set(String::new(), 0, cx));
            } else if sheet.asks_to_agree {
                return;
            }
        }
        if *input != sheet.password {
            sheet.suggested = None;
            sheet.asks_to_agree = false;
        }
        sheet.error = None;
    }

    fn step_calendar_password(
        &mut self,
        from: &gpui::FocusHandle,
        by: isize,
        cx: &mut Context<Self>,
    ) {
        let Some(sheet) = &self.calendar.password else {
            return;
        };
        let order = sheet.order(cx);
        let at = order.iter().position(|stop| stop == from).unwrap_or(0) as isize;
        crate::ui::set_keyboard_focus(true);
        let to = (at + by).rem_euclid(order.len() as isize) as usize;
        self.pending_focus = Some(order[to].clone());
        cx.notify();
    }

    fn sign_in_with_password(&mut self, cx: &mut Context<Self>) {
        let is_demo = self.is_demo();
        let Some(sheet) = &mut self.calendar.password else {
            return;
        };
        if !sheet.is_ready(cx) {
            return;
        }
        cx.notify();
        if is_demo {
            sheet.error = Some(t!("calendar-connect-sample"));
            return;
        }
        let asked = sheet.asked(cx);
        sheet.busy = true;
        sheet.error = None;
        sheet.asks_to_agree = false;
        // Closed, or opened again, nothing is kept of this sign-in.
        let sheet = sheet.user.entity_id();
        let is_wanted = move |this: &Self| {
            let now = this.calendar.password.as_ref();
            now.is_some_and(|now| now.user.entity_id() == sheet)
        };
        cx.spawn(async move |this, cx| {
            let user = asked.user.clone();
            let mut signed_in = cx
                .background_spawn(async move { caldav::connect(&asked) })
                .await;
            if let Ok(connected) = signed_in {
                let known = this.read_with(cx, |this, _| {
                    is_wanted(this).then(|| this.calendar.prefs.accounts.clone())
                });
                let Ok(Some(known)) = known else {
                    return;
                };
                let saved = cx.background_spawn(async move { connected.save(&known) });
                match saved.await {
                    Ok(saved) => {
                        let is_taken = this.update(cx, |this, cx| {
                            let is_wanted = is_wanted(this);
                            if is_wanted {
                                this.close_calendar_sheet(cx);
                                let provider: Arc<dyn Provider> = saved.open().into();
                                this.calendar_connected(saved.account.clone(), provider, cx);
                            }
                            is_wanted
                        });
                        // Closed while it was saved: the keychain is as it was before.
                        if !is_taken.unwrap_or(false) {
                            let undone = cx.background_spawn(async move { saved.undo() });
                            if let Err(error) = undone.await {
                                eprintln!("nimbra: calendar sign-in: {error:#}");
                            }
                        }
                        return;
                    }
                    Err(error) => signed_in = Err(error),
                }
            }
            let Err(error) = signed_in else {
                return;
            };
            this.update(cx, |this, cx| {
                if is_wanted(this) {
                    this.calendar_password_failed(&error, &user, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn calendar_password_failed(
        &mut self,
        error: &anyhow::Error,
        user: &str,
        cx: &mut Context<Self>,
    ) {
        let Some(sheet) = &mut self.calendar.password else {
            return;
        };
        sheet.busy = false;
        // Said of an address that is not there anymore, it would be taken for the new one's.
        if sheet.asked(cx).user != user {
            return cx.notify();
        }
        let why = error.downcast_ref::<SignInRefused>();
        // Written for them, to be read and agreed to: nothing was sent there.
        if let Some(SignInRefused::Elsewhere(server)) = why {
            let server = server.clone();
            sheet.suggested = Some(server.clone());
            sheet.asks_to_agree = true;
            sheet
                .server
                .update(cx, |input, cx| input.set(server, usize::MAX, cx));
        }
        let at = match why {
            Some(SignInRefused::NoAddress) => &sheet.user,
            Some(SignInRefused::Password) => &sheet.password,
            _ => &sheet.server,
        };
        let focus = at.read(cx).focus_handle(cx);
        sheet.error = Some(match (why, Trouble::of(error)) {
            (Some(why), _) => refused(why, user),
            (None, Trouble::Other) => {
                eprintln!("nimbra: calendar sign-in: {error:#}");
                t!("calendar-connect-failed", service = Service::CalDav.name())
            }
            (None, Trouble::Offline) => t!("calendar-password-offline"),
            (None, trouble) => trouble.words(),
        });
        self.pending_focus = Some(focus);
        cx.notify();
    }

    /// `el` as one of the sheet's places, with Tab.
    fn at_password_stop(
        &self,
        el: Stateful<Div>,
        focus: &gpui::FocusHandle,
        t: &Theme,
        cx: &Context<Self>,
    ) -> AnyElement {
        let (next, before) = (focus.clone(), focus.clone());
        el.track_focus(focus)
            .key_context("LabelSheetStop")
            .child(focus_ring(focus.clone(), 10., t.focus))
            .on_action(cx.listener(move |this, _: &SheetNext, _, cx| {
                this.step_calendar_password(&next, 1, cx)
            }))
            .on_action(cx.listener(move |this, _: &SheetPrev, _, cx| {
                this.step_calendar_password(&before, -1, cx)
            }))
            .into_any_element()
    }

    pub(in crate::app) fn calendar_password_view(
        &self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement> {
        let sheet = self.calendar.password.as_ref()?;
        let ready = sheet.is_ready(cx);
        let title = t!("calendar-password-title");
        let field = |label: SharedString, input: &Entity<TextInput>, cx: &mut Context<Self>| {
            input.update(cx, |input, _| input.set_label(label.clone()));
            div()
                .flex()
                .flex_col()
                .gap(dp(6.))
                .child(meta(label, t.text3))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .h(dp(40.))
                        .px(dp(12.))
                        .rounded(dp(10.))
                        .bg(t.hover)
                        .border_1()
                        .border_color(t.border)
                        .text_size(dp(14.))
                        .child(div().w_full().child(input.clone())),
                )
        };
        let fields = [
            field(t!("calendar-password-user"), &sheet.user, cx),
            field(t!("accounts-password"), &sheet.password, cx),
            field(t!("calendar-password-server"), &sheet.server, cx),
        ];
        let cancel = button(t, ButtonKind::Ghost, &t!("calendar-cancel"), None)
            .id("calendar-password-cancel")
            .a11y_button(t!("calendar-cancel"))
            .press_soft()
            .on_click(cx.listener(|this, _, _, cx| {
                this.close_calendar_sheet(cx);
            }));
        let label = match sheet.busy {
            true => t!("calendar-password-connecting"),
            false => t!("settings-calendar-connect-button"),
        };
        let connect = button(t, ButtonKind::Primary, &label, None)
            .id("calendar-password-connect")
            .a11y_button(label)
            .press_soft()
            .when(!ready, |d| d.opacity(0.5).aria_disabled(true))
            .on_click(cx.listener(|this, _, _, cx| this.sign_in_with_password(cx)));
        Some(
            div()
                .id("calendar-password-scrim")
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .bg(t.scrim)
                .occlude()
                .child(
                    div()
                        .id("calendar-password")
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
                        .children(fields)
                        .child(match sheet.error.clone() {
                            Some(words) => meta(words.clone(), t.error)
                                .id("calendar-password-said")
                                .role(gpui::Role::Alert)
                                .aria_label(words),
                            None => {
                                let words = t!("accounts-kept-password");
                                meta(words.clone(), t.text3)
                                    .id("calendar-password-said")
                                    .role(gpui::Role::Status)
                                    .aria_label(words)
                            }
                        })
                        .child(crate::ui::dialog_buttons(
                            None,
                            [
                                self.at_password_stop(cancel, &sheet.cancel, t, cx),
                                self.at_password_stop(connect, &sheet.connect, t, cx),
                            ],
                        )),
                ),
        )
    }
}

/// What the sheet has, for the tests.
#[cfg(test)]
impl PasswordSheet {
    pub fn said(&self, cx: &App) -> (String, String, Option<SharedString>) {
        let asked = self.asked(cx);
        (asked.user, asked.server, self.error.clone())
    }
}
