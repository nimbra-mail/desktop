//! Connecting an account's calendars: its provider's own page in the browser, then back. One
//! that asks for a password has a sheet of its own (`password.rs`).

use std::sync::atomic::{AtomicBool, Ordering};

use nimbra_core::calendar::{self as core, Account, Config, Service, SignIn};

use super::sync::Trouble;
use super::*;

/// The providers there are, in the order they are offered.
pub const SERVICES: [Service; 4] = [
    Service::Google,
    Service::Microsoft,
    Service::Zoho,
    Service::CalDav,
];

/// A sign-in under way in the browser. Dropped, it is given up.
pub struct Connecting {
    pub service: Service,
    cancelled: Arc<AtomicBool>,
}

impl Drop for Connecting {
    fn drop(&mut self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }
}

impl Nimbra {
    /// Opens `service`'s sign-in in the browser, for `hint`'s address when it is known. Its
    /// calendars show as soon as it is over.
    pub(in crate::app) fn connect_calendar(
        &mut self,
        service: Service,
        hint: Option<String>,
        cx: &mut Context<Self>,
    ) {
        // What the last one said is over.
        let said = self.calendar.connect_failed.take().map(|(_, words)| words);
        if said.is_some() && self.notice == said {
            self.notice = None;
        }
        cx.notify();
        if service == Service::CalDav {
            self.open_calendar_password(None, cx);
            return;
        }
        if self.is_demo() {
            self.calendar.connect_failed = Some((service, t!("calendar-connect-sample")));
            return;
        }
        let cancelled = Arc::new(AtomicBool::new(false));
        self.calendar.connecting = Some(Connecting {
            service,
            cancelled: cancelled.clone(),
        });
        cx.spawn(async move |this, cx| {
            let started = cx
                .background_spawn(async move {
                    let config = Config::load(service).ok_or(sync::NoClient)?;
                    SignIn::start(config, hint.as_deref())
                })
                .await;
            let signed_in = match started {
                Ok((signing_in, page)) => {
                    let stop = cancelled.clone();
                    cx.update(|cx| cx.open_url(&page));
                    cx.background_spawn(async move {
                        signing_in.finish(&|| stop.load(Ordering::Relaxed))
                    })
                    .await
                }
                Err(error) => Err(error),
            };
            let known = this.update(cx, |this, cx| {
                // Given up, or begun again since: nothing is kept of it, and it says nothing.
                if cancelled.load(Ordering::Relaxed) {
                    return None;
                }
                this.calendar.connecting = None;
                cx.notify();
                Some(this.calendar.prefs.accounts.clone())
            });
            let Ok(Some(known)) = known else {
                return;
            };
            let connected = match signed_in {
                Ok(signed_in) => {
                    cx.background_spawn(async move { signed_in.save(&known) })
                        .await
                }
                Err(error) => Err(error),
            };
            this.update(cx, |this, cx| {
                match connected {
                    Ok((account, tokens)) => {
                        let provider = core::provider(&account, tokens).into();
                        this.calendar_connected(account, provider, cx);
                        cx.activate(true);
                    }
                    Err(error) => this.calendar_not_connected(service, &error),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Says why a sign-in did not work, where it was begun: in the settings, on the page that
    /// offers to connect a first one, and over the main window when it has neither.
    pub(super) fn calendar_not_connected(&mut self, service: Service, error: &anyhow::Error) {
        let words = match Trouble::of(error) {
            _ if error.is::<core::Unticked>() => {
                t!("calendar-connect-unticked", service = service.name())
            }
            Trouble::Other => {
                eprintln!("nimbra: calendar sign-in: {error:#}");
                t!("calendar-connect-failed", service = service.name())
            }
            trouble => trouble.words(),
        };
        self.say_not_connected(service, words.clone());
        if !self.calendar.open || self.calendar.is_connected() {
            self.tell_failure(words);
        }
    }

    /// What Settings › Calendar says under `service`.
    pub(in crate::app) fn say_not_connected(&mut self, service: Service, words: SharedString) {
        self.calendar.connect_failed = Some((service, words));
    }

    /// Signs in to an account that is connected already.
    pub(in crate::app) fn connect_calendar_again(
        &mut self,
        account: &Account,
        cx: &mut Context<Self>,
    ) {
        match account.service {
            Service::CalDav => self.open_calendar_password(Some(account), cx),
            service => self.connect_calendar(service, Some(account.email.clone()), cx),
        }
    }

    pub(in crate::app) fn cancel_connecting_calendar(&mut self, cx: &mut Context<Self>) {
        self.calendar.connecting = None;
        cx.notify();
    }

    pub(in crate::app) fn connecting_calendar(&self) -> Option<Service> {
        self.calendar.connecting.as_ref().map(|c| c.service)
    }

    /// The provider whose sign-in did not work last, and why.
    pub(in crate::app) fn calendar_connect_failed(&self) -> Option<(Service, SharedString)> {
        self.calendar.connect_failed.clone()
    }

    /// The page before any account is connected.
    pub(super) fn connect_first(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let connecting = self.connecting_calendar();
        let choices = SERVICES.into_iter().enumerate().map(|(i, service)| {
            let label = match service {
                Service::CalDav => t!("settings-calendar-caldav"),
                service => t!("calendar-connect-service", service = service.name()),
            };
            button(t, ButtonKind::Secondary, &label, None)
                .id(("calendar-connect", i))
                .a11y_button(label)
                .press_soft()
                .on_click(
                    cx.listener(move |this, _, _, cx| this.connect_calendar(service, None, cx)),
                )
        });
        div()
            .flex()
            .flex_col()
            .flex_1()
            .items_center()
            .justify_center()
            .gap(dp(10.))
            .p(dp(24.))
            .child(icon("calendar", 28., t.text3))
            .child(
                div()
                    .id("calendar-connect-title")
                    .role(gpui::Role::Heading)
                    .aria_label(t!("calendar-connect-title"))
                    .mt(dp(6.))
                    .text_size(dp(17.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(t!("calendar-connect-title")),
            )
            .child(
                div()
                    .max_w(dp(440.))
                    .text_center()
                    .text_color(t.text2)
                    .child(t!("calendar-connect-detail")),
            )
            .child(match connecting {
                None => div()
                    .flex()
                    .flex_wrap()
                    .justify_center()
                    .gap(dp(8.))
                    .mt(dp(10.))
                    .children(choices),
                Some(service) => div()
                    .flex()
                    .items_center()
                    .gap(dp(12.))
                    .mt(dp(10.))
                    .child(
                        div()
                            .id("calendar-connecting")
                            .role(gpui::Role::Status)
                            .aria_label(t!("calendar-connecting", service = service.name()))
                            .text_color(t.text2)
                            .child(t!("calendar-connecting", service = service.name())),
                    )
                    .child(
                        button(t, ButtonKind::Secondary, &t!("calendar-cancel"), None)
                            .id("calendar-connect-cancel")
                            .a11y_button(t!("calendar-cancel"))
                            .press_soft()
                            .on_click(
                                cx.listener(|this, _, _, cx| this.cancel_connecting_calendar(cx)),
                            ),
                    ),
            })
            .children(self.calendar_connect_failed().map(|(_, words)| {
                div()
                    .id("calendar-connect-failed")
                    .role(gpui::Role::Alert)
                    .aria_label(words.clone())
                    .max_w(dp(440.))
                    .text_center()
                    .text_color(t.error)
                    .child(words)
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::on_the_calendar;
    use super::*;

    #[test]
    fn a_box_left_unticked_is_said_in_the_main_window_until_the_next_try() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = on_the_calendar(&mut app);
        nimbra.update(cx, |n, _| {
            n.calendar_not_connected(Service::Google, &core::Unticked.into())
        });
        cx.run_until_parked();
        let words = t!("calendar-connect-unticked", service = "Google");
        assert!(words.contains("tick every box"), "{words}");
        nimbra.update(cx, |n, cx| {
            assert_eq!(n.notice.as_ref(), Some(&words));
            assert!(n.is_failure(&words), "kept until it is put away");
            let said = n.calendar_connect_failed();
            assert_eq!(said, Some((Service::Google, words.clone())));
            n.connect_calendar(Service::Google, None, cx);
            assert_ne!(n.notice.as_ref(), Some(&words));
        });
    }

    #[test]
    fn the_page_that_connects_a_first_calendar_says_it_alone() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = on_the_calendar(&mut app);
        nimbra.update(cx, |n, _| {
            n.calendar.prefs.accounts.clear();
            n.calendar_not_connected(Service::Zoho, &anyhow::anyhow!("no"));
            let words = t!("calendar-connect-failed", service = "Zoho");
            assert_eq!(n.notice, None);
            assert_eq!(n.calendar_connect_failed(), Some((Service::Zoho, words)));
        });
    }
}
