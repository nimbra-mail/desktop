//! Settings › Calendar: the accounts connected (`connect.rs`), one to connect at each
//! provider, the notification before each meeting, and with Spaces the one each account is in.

use gpui::Role;
use nimbra_core::calendar::{Account, Service};

use super::*;

/// Each provider's row: its search entry, and the control's id.
fn service_row(service: Service) -> &'static SettingMeta {
    match service {
        Service::Google => setting!(
            Calendar,
            "calendar-google",
            "settings-calendar-google",
            "settings-calendar-google-detail",
            keywords = ["gmail", "workspace", "connect", "sync", "events", "agenda"]
        ),
        Service::Microsoft => setting!(
            Calendar,
            "calendar-microsoft",
            "settings-calendar-microsoft",
            "settings-calendar-microsoft-detail",
            keywords = [
                "outlook", "office", "exchange", "connect", "sync", "events", "agenda"
            ]
        ),
        Service::Zoho => setting!(
            Calendar,
            "calendar-zoho",
            "settings-calendar-zoho",
            "settings-calendar-zoho-detail",
            keywords = ["connect", "sync", "events", "agenda"]
        ),
        Service::CalDav => setting!(
            Calendar,
            "calendar-caldav",
            "settings-calendar-caldav",
            "settings-calendar-caldav-detail",
            keywords = [
                "icloud",
                "apple",
                "fastmail",
                "nextcloud",
                "yahoo",
                "server",
                "connect",
                "sync",
                "events",
                "agenda"
            ]
        ),
    }
}

fn logo(t: &Theme, service: Service) -> AnyElement {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(dp(22.))
        .child(super::super::calendar::service_logo(t, service, 17.))
        .into_any_element()
}

/// A provider's logo before a row's words.
fn with_logo(t: &Theme, service: Service, words: impl IntoElement) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(dp(10.))
        .child(div().flex_none().child(logo(t, service)))
        // Long words wrap beside the control, not under it.
        .child(div().flex_1().min_w(dp(0.)).child(words))
        .into_any_element()
}

impl SettingsWindow {
    pub(super) fn calendar(&mut self, t: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let accounts = self.owner.read(cx).calendar_prefs().accounts.clone();
        let mut page = Vec::new();
        if !accounts.is_empty() {
            let rows = accounts
                .iter()
                .enumerate()
                .map(|(i, account)| self.calendar_account_row(t, i, account, cx))
                .collect();
            page.push(group(
                t,
                Some(
                    &setting!(
                        Calendar,
                        "calendar-accounts",
                        "settings-calendar-accounts",
                        keywords = ["disconnect", "remove", "sign out"],
                        target_id = |_| "calendar-google".into()
                    )
                    .label(),
                ),
                rows,
            ));
        }
        page.extend(self.calendar_list_group(t, cx));
        let rows = super::super::calendar::SERVICES
            .into_iter()
            .map(|service| self.calendar_service_row(t, service, cx))
            .collect();
        page.push(group(
            t,
            Some(
                &setting!(
                    Calendar,
                    "calendar-connect",
                    "settings-calendar-connect",
                    keywords = ["add", "account"],
                    target_id = |_| "calendar-google".into()
                )
                .label(),
            ),
            rows,
        ));
        if !accounts.is_empty() {
            let row = self.calendar_notify_row(t, cx);
            let zone = self.calendar_zone_row(t, cx);
            page.push(group(t, None, vec![row, zone]));
        }
        if self.owner.read(cx).settings.spaces_on() && !accounts.is_empty() {
            page.push(self.calendar_spaces_group(t, &accounts, cx));
        }
        page
    }

    /// Every calendar of the accounts connected, to delete where it may be, and a new one.
    /// What is asked first is asked over the calendar, in the main window.
    fn calendar_list_group(&self, t: &Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        let calendars = self.owner.read(cx).calendars_to_manage();
        if self.owner.read(cx).calendar_prefs().accounts.is_empty() {
            return None;
        }
        let setting = setting!(
            Calendar,
            "calendar-new",
            "calendar-new-calendar",
            keywords = ["add", "create", "make", "calendars"],
            available = |n| !n.calendar_prefs().accounts.is_empty(),
        );
        let mut rows = Vec::new();
        for (i, (calendar, email, why)) in calendars.into_iter().enumerate() {
            let detail = match &why {
                Some(why) => format!("{email} · {why}"),
                None => email,
            };
            let id = ("calendar-delete", i);
            let (name, account) = (calendar.name.clone(), calendar.account.clone());
            let control = calendar.deletable.then(|| {
                let label = t!("calendar-delete-calendar-menu");
                button(t, ButtonKind::Ghost, &label, None)
                    .id(id)
                    .a11y_button(label)
                    .in_row(&name, &detail)
                    .stop(self.stops.get(id, cx), t)
                    .press_soft()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.owner.update(cx, |n, cx| {
                            n.ask_delete_calendar(&account, &calendar.id, cx)
                        });
                        super::super::diagnostics::show_main(cx);
                    }))
            });
            rows.push(row(t, &name, &detail, div().children(control)));
        }
        let label = t!("labels-create");
        let create = button(t, ButtonKind::Secondary, &label, None)
            .id(setting.id)
            .a11y_button(label)
            .in_row(&setting.label(), "")
            .stop(self.stops.get(setting.id, cx), t)
            .press_soft()
            .on_click(cx.listener(|this, _, _, cx| {
                this.owner.update(cx, |n, cx| n.open_new_calendar(None, cx));
                super::super::diagnostics::show_main(cx);
            }));
        rows.push(row(t, &setting.label(), "", create));
        let title = setting!(
            Calendar,
            "calendar-list",
            "settings-calendar-list",
            keywords = ["delete", "remove", "shared"],
            target_id = |_| "calendar-new".into(),
            available = |n| !n.calendar_prefs().accounts.is_empty(),
        );
        Some(group(t, Some(&title.label()), rows))
    }

    fn calendar_notify_row(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let setting = setting!(
            Calendar,
            "calendar-notify",
            "settings-calendar-notify",
            "settings-calendar-notify-detail",
            keywords = ["notifications", "reminder", "alerts", "meeting", "join"],
            available = |n| !n.calendar_prefs().accounts.is_empty(),
        );
        let on = self.owner.read(cx).calendar_prefs().notifies;
        // The system can block alerts even when this is on.
        let detail = if on && crate::notify::is_blocked() {
            t!("settings-notifications-blocked")
        } else {
            setting.detail()
        };
        row(
            t,
            &setting.label(),
            &detail,
            switch(t, setting.id, on)
                .described(detail.clone())
                .stop(self.stops.get(setting.id, cx).round(10.5), t)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.owner.update(cx, |n, cx| {
                        let on = n.calendar_prefs().notifies;
                        n.set_calendar_notifies(!on, cx)
                    });
                    crate::notify::refresh_settings();
                    cx.notify();
                })),
        )
    }

    fn calendar_zone_row(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let setting = setting!(
            Calendar,
            "calendar-second-zone",
            "settings-calendar-zone",
            "settings-calendar-zone-detail",
            keywords = ["timezone", "clock", "hours", "city", "gmt", "utc"],
            available = |n| !n.calendar_prefs().accounts.is_empty(),
        );
        let now = self.owner.read(cx).calendar_prefs().second_clock();
        let clocks = super::super::calendar::zone_choices(now);
        let selected = clocks.iter().position(|clock| *clock == now);
        let names = clocks
            .iter()
            .copied()
            .map(super::super::calendar::zone_name);
        let names: Vec<SharedString> = names.collect();
        let options: Vec<&str> = names.iter().map(|name| name.as_ref()).collect();
        let control = self.choice_list(
            t,
            setting.id,
            &options,
            selected.unwrap_or(0),
            cx,
            move |this, i, cx| {
                let clock = clocks[i];
                this.owner.update(cx, |n, cx| n.set_second_clock(clock, cx));
                cx.notify();
            },
        );
        row(t, &setting.label(), &setting.detail(), control)
    }

    fn calendar_account_row(
        &mut self,
        t: &Theme,
        i: usize,
        account: &Account,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let owner = self.owner.read(cx);
        let trouble = owner.calendar_trouble_of(&account.id);
        let count = owner.calendars_in(&account.id);
        let service = super::super::calendar::kept_at(account);
        let name = owner.calendar_prefs().account_name(account).to_string();
        // Its provider, and its address once it has another name.
        let of = if name == account.email {
            service.to_string()
        } else {
            format!("{service} · {}", account.email)
        };
        let asking = self.removing_calendar.as_deref() == Some(account.id.as_str());
        let detail = if asking {
            t!("settings-calendar-remove-detail", service = service).to_string()
        } else if let Some((words, _)) = &trouble {
            words.to_string()
        } else if count == 0 {
            of
        } else {
            format!("{of} · {}", t!("settings-calendar-count", n = count))
        };
        let signed_out = trouble.is_some_and(|(_, signed_out)| signed_out);
        let press =
            |id: (&'static str, usize), kind, label: SharedString, cx: &mut Context<Self>| {
                button(t, kind, &label, None)
                    .id(id)
                    .a11y_button(label)
                    .in_row(&name, &detail)
                    .stop(self.stops.get(id, cx), t)
                    .press_soft()
            };
        let id = account.id.clone();
        let buttons = div().flex().flex_none().gap(dp(8.));
        let buttons = if asking {
            buttons
                .child(
                    press(
                        ("calendar-keep", i),
                        ButtonKind::Secondary,
                        t!("calendar-cancel"),
                        cx,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.removing_calendar = None;
                        cx.notify();
                    })),
                )
                .child(
                    press(
                        ("calendar-remove-now", i),
                        ButtonKind::Secondary,
                        t!("settings-calendar-remove"),
                        cx,
                    )
                    .text_color(t.error)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.removing_calendar = None;
                        this.owner
                            .update(cx, |n, cx| n.disconnect_calendar(&id, cx));
                        cx.notify();
                    })),
                )
        } else {
            let (again, connecting) = (account.clone(), owner.connecting_calendar().is_some());
            buttons
                .when(signed_out && !connecting, |d| {
                    d.child(
                        press(
                            ("calendar-again", i),
                            ButtonKind::Secondary,
                            t!("settings-account-sign-in-again"),
                            cx,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.owner
                                .update(cx, |n, cx| n.connect_calendar_again(&again, cx));
                            if again.service == Service::CalDav {
                                super::super::diagnostics::show_main(cx);
                            }
                            cx.notify();
                        })),
                    )
                })
                .child(
                    press(
                        ("calendar-remove", i),
                        ButtonKind::Ghost,
                        t!("settings-calendar-remove"),
                        cx,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.removing_calendar = Some(id.clone());
                        cx.notify();
                    })),
                )
        };
        let words = div()
            .flex()
            .flex_col()
            .min_w(dp(0.))
            .gap(dp(2.))
            .child(
                div()
                    .truncate()
                    .font_weight(FontWeight::MEDIUM)
                    .child(name.clone()),
            )
            .child(meta(detail.clone(), t.text3));
        row_with(t, with_logo(t, account.service, words), "", buttons)
    }

    fn calendar_service_row(
        &mut self,
        t: &Theme,
        service: Service,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let setting = service_row(service);
        let owner = self.owner.read(cx);
        let connecting = owner.connecting_calendar();
        let here = connecting == Some(service);
        let failed = owner
            .calendar_connect_failed()
            .filter(|(failed, _)| *failed == service)
            .map(|(_, words)| words);
        let detail = if here {
            t!("calendar-connecting", service = service.name())
        } else {
            failed.clone().unwrap_or_else(|| setting.detail())
        };
        let label = if here {
            t!("calendar-cancel")
        } else {
            t!("settings-calendar-connect-button")
        };
        let control = button(t, ButtonKind::Secondary, &label, None)
            .id(setting.id)
            .debug_selector(move || format!("{}-button", setting.id))
            .a11y_button(label)
            .in_row(&setting.label(), &detail)
            .stop(self.stops.get(setting.id, cx), t)
            .press_soft()
            // One sign-in at a time.
            .when(connecting.is_some() && !here, |d| d.opacity(0.5))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.owner
                    .update(cx, |n, cx| match n.connecting_calendar() {
                        Some(now) if now == service => n.cancel_connecting_calendar(cx),
                        Some(_) => {}
                        None => n.connect_calendar(service, None, cx),
                    });
                // Its sheet is over the calendar, in the main window.
                if service == Service::CalDav {
                    super::super::diagnostics::show_main(cx);
                }
                cx.notify();
            }));
        let words = div()
            .flex()
            .flex_col()
            .gap(dp(2.))
            .child(
                div()
                    .font_weight(FontWeight::MEDIUM)
                    .debug_selector(|| setting.id.into())
                    .child(setting.label()),
            )
            .child(
                meta(
                    detail.clone(),
                    if failed.is_some() { t.error } else { t.text3 },
                )
                .id(("calendar-service-detail", service as usize))
                .debug_selector(move || format!("{}-detail", setting.id))
                // What came of the sign-in, said as it changes.
                .role(Role::Status)
                .aria_live(gpui::Live::Polite)
                .aria_label(detail),
            );
        row_with(t, with_logo(t, service, words), "", control)
    }

    /// The Space each account's calendars show whole in.
    fn calendar_spaces_group(
        &mut self,
        t: &Theme,
        accounts: &[Account],
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut rows = vec![row_with(
            t,
            div()
                .font_weight(FontWeight::MEDIUM)
                .child(
                    setting!(
                        Calendar,
                        "calendar-space",
                        "settings-calendar-space",
                        "settings-calendar-space-detail",
                        keywords = ["move", "assign", "personal", "work", "busy"],
                        target_id = |_| "calendar-space/0".into(),
                        available = |n| {
                            n.settings.spaces_on() && !n.calendar_prefs().accounts.is_empty()
                        }
                    )
                    .label(),
                )
                .into_any_element(),
            &t!("settings-calendar-space-detail"),
            div(),
        )];
        for (i, account) in accounts.iter().enumerate() {
            let owner = self.owner.read(cx);
            let now = owner.calendar_space_of(&account.id);
            let name = owner.calendar_prefs().account_label(account);
            let id = account.id.clone();
            let field = self.space_field(
                t,
                format!("calendar-space/{i}").into(),
                (t!("settings-calendar-space"), name.clone().into()),
                &now,
                std::rc::Rc::new(move |n, space, cx| n.set_calendar_space(&id, space, cx)),
                cx,
            );
            let name = div().min_w(dp(0.)).truncate().child(name);
            rows.extend(
                field.map(|field| row_with(t, with_logo(t, account.service, name), "", field)),
            );
        }
        group(t, None, rows)
    }
}
