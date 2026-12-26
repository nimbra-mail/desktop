//! Set up a phone (⌘K, Settings › General › Backup): a window with a code the phone scans to
//! take the accounts and settings of this computer over the local network, once
//! (`nimbra_core::phone_setup`). Every account goes unless it is turned off under the code,
//! which stays the same; no password or sign-in ever goes.
//!
//! Whoever reads the code can take the settings, so it is only ever drawn (`crate::qr`):
//! never logged, copied, or told to a screen reader. Closing the window ends it.

use std::rc::Rc;

use gpui::{ElementId, Role, Task};
use nimbra_core::phone_setup::{Offer, OfferState};

use super::settings_keys::{FocusNext, FocusPrev, Keyed, Stops};
use super::settings_window::{slide_switch, switch_face};
use super::*;
use crate::qr::{self, Qr};

/// The window, in design points; its content starts below the traffic lights.
const WINDOW: (f32, f32) = (660., 520.);
const PAD_TOP: f32 = 52.;
const PAD: f32 = 24.;
/// The code's white square, and its corners.
const CODE: f32 = 178.;
const CODE_ROUND: f32 = 12.;

/// How often the offer is looked at: the window is drawn again only when what it says
/// changed, once a second for the time left.
const LOOK: Duration = Duration::from_millis(250);
/// How often a network is looked for while there is none.
const LOOK_FOR_NETWORK: Duration = Duration::from_secs(1);

/// What the window shows.
#[derive(Clone, Debug, PartialEq)]
enum Shown {
    /// The code, and the seconds it still works.
    Code {
        left: u64,
    },
    Expired,
    /// The settings went, but the phone never said it has them.
    Unconfirmed,
    /// The phone of this name has the settings.
    Sent {
        device: SharedString,
    },
    /// No code: this computer is on no network.
    NoNetwork,
}

/// The offer, and which choice of accounts it gives. Kept on the main thread, so a choice and
/// an export that comes back for an earlier one never cross.
#[derive(Default)]
struct Share {
    offer: Option<Offer>,
    /// The last choice made: an export made for an earlier one is dropped.
    round: u64,
    /// The accounts of each export the offer was given, by its number (`Offer::put`).
    given: Vec<(u64, Vec<String>)>,
}

impl Share {
    /// The choice changes: from now on no phone gets the export made for the one before. The
    /// round to make the new export in.
    fn choose(&mut self) -> u64 {
        if let Some(offer) = &self.offer {
            offer.withdraw();
        }
        self.round += 1;
        self.round
    }

    /// The export of the accounts `ids`, made in `round`. False, and dropped, when another
    /// choice was made since.
    fn ready(&mut self, round: u64, ids: Vec<String>, export: Vec<u8>) -> bool {
        let Some(offer) = self.offer.as_ref().filter(|_| round == self.round) else {
            return false;
        };
        let number = offer.put(export);
        self.given.push((number, ids));
        true
    }

    /// The accounts the phone has: not always the last choice, which may have come while it was
    /// already receiving the one before.
    fn sent(&self) -> &[String] {
        let taken = self.offer.as_ref().and_then(Offer::taken);
        let mut given = self.given.iter().rev();
        given
            .find(|(number, _)| taken.is_none_or(|taken| taken == *number))
            .map_or(&[], |(_, ids)| ids)
    }

    fn shown(&self) -> Shown {
        let Some(offer) = &self.offer else {
            return Shown::NoNetwork;
        };
        match offer.state() {
            OfferState::Waiting => Shown::Code {
                left: offer.time_left().as_millis().div_ceil(1000) as u64,
            },
            OfferState::Expired => Shown::Expired,
            OfferState::Unconfirmed { .. } => Shown::Unconfirmed,
            OfferState::Sent { device } => Shown::Sent {
                device: if device.is_empty() {
                    t!("phone-setup-phone")
                } else {
                    device.into()
                },
            },
        }
    }
}

/// An offer with nothing to give yet: its code shows at once, and a phone quicker than the
/// first export waits for it. `None` without a network.
fn open_offer() -> Option<Offer> {
    let offer = Offer::open(Vec::new()).ok()?;
    offer.withdraw();
    Some(offer)
}

/// An account under the code, as it was when the code was made.
struct Row {
    id: String,
    /// Its own name, or its address when it has none.
    name: SharedString,
    /// Under the name: empty when that is the address already.
    address: SharedString,
    email: String,
    initials: String,
    photo: Option<Arc<gpui::Image>>,
    /// Whether it goes to the phone.
    on: bool,
}

pub(super) struct PhoneSetup {
    owner: gpui::WeakEntity<Nimbra>,
    rows: Vec<Row>,
    share: Share,
    code: Option<Rc<Qr>>,
    shown: Shown,
    focus: gpui::FocusHandle,
    stops: Stops,
    /// Looks at the offer until it is spent.
    looking: Task<()>,
}

impl PhoneSetup {
    fn new(
        owner: gpui::WeakEntity<Nimbra>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> PhoneSetup {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let mut this = PhoneSetup {
            owner,
            rows: Vec::new(),
            share: Share::default(),
            code: None,
            shown: Shown::NoNetwork,
            focus,
            stops: Stops::new(),
            looking: Task::ready(()),
        };
        this.new_code(window, cx);
        if let Some(shown) = pretended(&std::env::var("NIMBRA_SCREEN").unwrap_or_default()) {
            this.pretend(shown);
        }
        this
    }

    /// A code for the accounts as they are now, those turned off staying so.
    fn new_code(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.read_accounts(cx);
        self.offered(open_offer(), cx);
        // What had the keyboard may be gone (New code itself).
        window.focus(&self.focus, cx);
        self.looking = cx.spawn_in(window, async move |this, cx| {
            loop {
                let Ok(offline) = this.read_with(cx, |this, _| this.shown == Shown::NoNetwork)
                else {
                    return;
                };
                let every = if offline { LOOK_FOR_NETWORK } else { LOOK };
                cx.background_executor().timer(every).await;
                let found = match offline {
                    true => cx.background_spawn(async { open_offer() }).await,
                    false => None,
                };
                let goes_on = this.update_in(cx, |this, window, cx| {
                    if found.is_some() {
                        this.offered(found, cx);
                    }
                    this.look(window, cx)
                });
                if !goes_on.unwrap_or(false) {
                    return;
                }
            }
        });
    }

    fn read_accounts(&mut self, cx: &mut Context<Self>) {
        let Some(owner) = self.owner.upgrade() else {
            return;
        };
        let n = owner.read(cx);
        let off = |id: &str| self.rows.iter().any(|row| row.id == id && !row.on);
        let rows = n.settings.accounts.iter().map(|account| {
            let name = account.shown_name().to_string();
            Row {
                id: account.id.clone(),
                address: if name == account.email {
                    SharedString::default()
                } else {
                    account.email.clone().into()
                },
                name: name.into(),
                email: account.email.clone(),
                initials: crate::data::account_initials(account),
                photo: n.photos.get(&account.id).cloned(),
                on: !off(&account.id),
            }
        });
        self.rows = rows.collect();
    }

    /// Takes a new offer, or none, in place of the last.
    fn offered(&mut self, offer: Option<Offer>, cx: &mut Context<Self>) {
        self.code = offer
            .as_ref()
            .and_then(|offer| Qr::of(offer.code()))
            .map(Rc::new);
        self.share.offer = offer;
        self.share.given.clear();
        self.shown = self.share.shown();
        self.export(cx);
        cx.notify();
    }

    /// The accounts that go, by id.
    fn chosen(&self) -> Vec<String> {
        let on = self.rows.iter().filter(|row| row.on);
        on.map(|row| row.id.clone()).collect()
    }

    /// Makes the export for the accounts chosen, off the main thread, and gives it to the
    /// offer unless the choice changed meanwhile.
    fn export(&mut self, cx: &mut Context<Self>) {
        // First of all: a phone scanning right now must not get the choice before.
        let round = self.share.choose();
        let ids = self.chosen();
        let Some(owner) = self.owner.upgrade() else {
            return;
        };
        let export = owner.read(cx).phone_export(&ids);
        cx.spawn(async move |this, cx| {
            let made = cx.background_spawn(async move { export.bytes() }).await;
            this.update(cx, |this, _| match made {
                Ok(bytes) => drop(this.share.ready(round, ids, bytes)),
                // It says why, never what was in it. The phone is left without an answer.
                Err(error) => eprintln!("nimbra: the settings for a phone: {error:#}"),
            })
            .ok();
        })
        .detach();
    }

    /// The account at `at` goes, or no longer does. Once a phone has the settings there is
    /// nothing left to choose.
    fn flip(&mut self, at: usize, cx: &mut Context<Self>) {
        if matches!(self.shown, Shown::Sent { .. }) {
            return;
        }
        let Some(row) = self.rows.get_mut(at) else {
            return;
        };
        slide_switch(&switch_id(at), row.on);
        row.on = !row.on;
        self.export(cx);
        cx.notify();
    }

    /// What the offer says now, drawn again only when it changed. Whether to look again.
    fn look(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let shown = self.share.shown();
        if shown != self.shown {
            if matches!(shown, Shown::Sent { .. }) {
                // The switches are gone: the keyboard goes back to the window.
                window.focus(&self.focus, cx);
            }
            self.shown = shown;
            cx.notify();
        }
        matches!(self.shown, Shown::Code { .. } | Shown::NoNetwork)
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Now, not once the window is let go of.
        self.share.offer = None;
        window.remove_window();
        self.owner.update(cx, |n, _| n.phone_window = None).ok();
    }

    fn tab_on(&mut self, back: bool, window: &mut Window, cx: &mut Context<Self>) {
        crate::ui::set_keyboard_focus(true);
        self.stops.reveal();
        if back {
            window.focus_prev(cx);
        } else {
            window.focus_next(cx);
        }
        cx.notify();
    }

    /// A screenshot's state, with nothing offered behind it.
    fn pretend(&mut self, shown: Shown) {
        self.looking = Task::ready(());
        self.share.given = vec![(1, self.chosen())];
        self.share.offer = None;
        self.shown = shown;
    }

    /// The code beside what to do with it, or what became of it.
    fn top(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let quiet = |id: &'static str, words: SharedString| {
            spoken(id, words, t.text3)
                .text_size(dp(12.))
                .line_height(dp(17.))
        };
        let sent = matches!(self.shown, Shown::Sent { .. });
        let square = match &self.shown {
            Shown::Sent { .. } => None,
            Shown::NoNetwork => Some(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(dp(CODE))
                    .rounded(dp(CODE_ROUND))
                    .bg(t.hover)
                    .child(icon("wifi-off", 28., t.text3))
                    .into_any_element(),
            ),
            shown => {
                let faded = matches!(shown, Shown::Expired | Shown::Unconfirmed);
                Some(
                    qr::view(self.code.clone(), CODE, faded)
                        .rounded(dp(CODE_ROUND))
                        .id("phone-setup-code")
                        .when(!faded, |d| {
                            d.role(Role::Image).aria_label(t!("phone-setup-code-a11y"))
                        })
                        .into_any_element(),
                )
            }
        };
        let words = match &self.shown {
            Shown::Code { left } => div()
                .child(heading(t!("phone-setup-scan"), t))
                .child(spoken(
                    "phone-setup-choose",
                    t!("phone-setup-choose"),
                    t.text2,
                ))
                .child(quiet("phone-setup-wifi", t!("phone-setup-wifi")).mt(dp(12.)))
                .child(quiet(
                    "phone-setup-expires",
                    t!("phone-setup-expires", time = clock(*left)),
                )),
            Shown::Expired => div()
                .child(heading(t!("phone-setup-expired"), t))
                .child(self.another(t, cx)),
            Shown::Unconfirmed => div()
                .child(heading(t!("phone-setup-unconfirmed"), t))
                .child(spoken(
                    "phone-setup-unconfirmed",
                    t!("phone-setup-unconfirmed-detail"),
                    t.text2,
                ))
                .child(self.another(t, cx).pt(dp(12.))),
            Shown::Sent { device } => div().child(heading(t!("phone-setup-sent-title"), t)).child(
                spoken("phone-setup-continue", self.sent_words(device), t.text2).max_w(dp(275.)),
            ),
            Shown::NoNetwork => div().child(heading(t!("phone-setup-no-network"), t)),
        };
        div()
            .flex()
            .flex_none()
            .gap(dp(20.))
            .px(dp(PAD))
            .children(square.map(|square| {
                div()
                    .relative()
                    .flex_none()
                    .child(square)
                    // Outside it: in light, white on white.
                    .child(
                        div()
                            .absolute()
                            .inset(dp(-1.))
                            .rounded(dp(CODE_ROUND + 1.))
                            .border_1()
                            .border_color(t.border),
                    )
            }))
            .child(
                words
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .when(!sent, |d| d.pt(dp(4.))),
            )
    }

    /// The button for a new code, once this one no longer works.
    fn another(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        div().flex().pt(dp(4.)).child(
            button(t, ButtonKind::Secondary, &t!("phone-setup-new-code"), None)
                .id("phone-setup-new")
                .a11y_button(t!("phone-setup-new-code"))
                .stop(self.stops.get("phone-setup-new", cx), t)
                .press_soft()
                .on_click(cx.listener(|this, _, window, cx| this.new_code(window, cx))),
        )
    }

    /// "Continue on “iPhone”. Sign in to each account there."
    fn sent_words(&self, device: &SharedString) -> SharedString {
        t!(
            "phone-setup-sent-detail",
            device = device.as_ref(),
            n = self.share.sent().len()
        )
    }

    /// The accounts, each a switch while there is something to choose, or those sent.
    fn list(&self, t: &Theme, cx: &mut Context<Self>) -> Stateful<Div> {
        let sent = matches!(self.shown, Shown::Sent { .. });
        let shown = self
            .rows
            .iter()
            .enumerate()
            .filter(|(_, row)| !sent || self.share.sent().contains(&row.id));
        let rows: Vec<AnyElement> = shown
            .map(|(at, row)| self.row(at, row, sent, t, cx))
            .collect();
        div()
            .id("phone-setup-accounts")
            .role(if sent { Role::List } else { Role::Group })
            .aria_label(t!("settings-tab-accounts"))
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .mt(dp(if sent { 18. } else { 20. }))
            .mx(dp(14.))
            .pt(dp(8.))
            .pb(dp(8.))
            .border_t_1()
            .border_color(t.border)
            .overflow_y_scroll()
            .track_scroll(&self.stops.scroll)
            .children(rows)
    }

    fn row(
        &self,
        at: usize,
        row: &Row,
        sent: bool,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let on = sent || row.on;
        let hover = t.hover;
        let face = div()
            .flex_none()
            .when(!on, |d| d.opacity(0.5))
            .child(account_face(
                &row.initials,
                &row.email,
                row.photo.as_ref(),
                28.,
            ));
        let words = div()
            .flex_1()
            .min_w_0()
            .child(
                div()
                    .truncate()
                    .font_weight(FontWeight::MEDIUM)
                    // Off, it steps back, still at a contrast that can be read.
                    .text_color(if on { t.text } else { t.text3 })
                    .child(row.name.clone()),
            )
            .when(!row.address.is_empty(), |d| {
                d.child(
                    div()
                        .truncate()
                        .text_size(dp(11.5))
                        .line_height(dp(16.))
                        .text_color(t.text3)
                        .child(row.address.clone()),
                )
            });
        let line = div()
            .id(("phone-setup-account", at))
            .aria_label(row.name.clone())
            .when(!row.address.is_empty(), |d| {
                d.aria_description(row.address.clone())
            })
            .flex()
            .flex_none()
            .items_center()
            .gap(dp(11.))
            .min_h(dp(46.))
            .px(dp(10.))
            .py(dp(8.))
            .rounded(dp(9.))
            .child(face)
            .child(words);
        if sent {
            let said = [row.address.clone(), t!("phone-setup-sent")];
            return line
                .role(Role::ListItem)
                .aria_description(crate::a11y::spoken_join(said))
                .child(
                    div()
                        .flex_none()
                        .text_size(dp(12.))
                        .text_color(t.text3)
                        .child(t!("phone-setup-sent")),
                )
                .into_any_element();
        }
        line.role(Role::Switch)
            .aria_toggled(row.on.into())
            .cursor_pointer()
            .hover(move |s| s.bg(hover))
            .stop(self.stops.get(("phone-setup-account", at), cx).round(9.), t)
            .child(switch_face(t, &switch_id(at), row.on))
            .on_click(cx.listener(move |this, _, _, cx| this.flip(at, cx)))
            .into_any_element()
    }

    /// What goes, and Close. Once it is sent, Close alone.
    fn foot(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let sent = matches!(self.shown, Shown::Sent { .. });
        let going = (!sent).then(|| {
            let words = t!("phone-setup-going", n = self.chosen().len());
            spoken("phone-setup-going", words, t.text3).text_size(dp(12.))
        });
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(dp(10.))
            .px(dp(18.))
            .pt(dp(12.))
            .pb(dp(18.))
            .child(div().flex_1().min_w_0().children(going))
            .child(
                button(t, ButtonKind::Secondary, &t!("accounts-close"), None)
                    .id("phone-setup-close")
                    .a11y_button(t!("accounts-close"))
                    .stop(self.stops.get("phone-setup-close", cx), t)
                    .press_soft()
                    .on_click(cx.listener(|this, _, window, cx| this.close(window, cx))),
            )
    }

    /// What a screen reader is told as it happens: that the settings arrived, that the code
    /// no longer works, or that there is no network. The time left is there to be read, not
    /// said each second.
    fn news(&self) -> Option<String> {
        match &self.shown {
            Shown::Code { .. } => None,
            Shown::Expired => Some(t!("phone-setup-expired").to_string()),
            Shown::Unconfirmed => Some(crate::a11y::spoken_sentences([
                t!("phone-setup-unconfirmed"),
                t!("phone-setup-unconfirmed-detail"),
            ])),
            Shown::NoNetwork => Some(t!("phone-setup-no-network").to_string()),
            Shown::Sent { device } => Some(crate::a11y::spoken_sentences([
                t!("phone-setup-sent-title"),
                self.sent_words(device),
            ])),
        }
    }
}

/// The state a screenshot asks for (`NIMBRA_SCREEN`); none for the real thing.
fn pretended(screen: &str) -> Option<Shown> {
    match screen {
        "phone-setup-expired" => Some(Shown::Expired),
        "phone-setup-unconfirmed" => Some(Shown::Unconfirmed),
        "phone-setup-sent" => Some(Shown::Sent {
            device: "iPhone".into(),
        }),
        "phone-setup-offline" => Some(Shown::NoNetwork),
        _ => None,
    }
}

/// Seconds as minutes and seconds: "1:52".
fn clock(seconds: u64) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

fn switch_id(at: usize) -> ElementId {
    ("phone-setup-switch", at).into()
}

/// The window's title, or what became of the code.
fn heading(words: SharedString, t: &Theme) -> Stateful<Div> {
    title_text(&words, 21., t.text)
        .id("phone-setup-heading")
        .role(Role::Heading)
        .aria_level(1)
        .aria_label(words)
        .mb(dp(8.))
}

/// A line of text a screen reader reads too.
fn spoken(id: &'static str, words: SharedString, color: Hsla) -> Stateful<Div> {
    div()
        .id(id)
        .role(Role::Label)
        .aria_label(words.clone())
        .text_color(color)
        .child(words)
}

impl Render for PhoneSetup {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::ui::apply_zoom(window);
        let dark = self.owner.upgrade().is_none_or(|n| n.read(cx).dark);
        let t = Theme::of(dark);
        let root = div()
            .id("phone-setup")
            .role(Role::Dialog)
            .aria_label(t!("phone-setup-title"))
            .children(crate::ui::backdrop(t.surface))
            .child(crate::ui::clicks_end_keyboard_focus())
            .key_context("PhoneSetup")
            .track_focus(&self.focus)
            .on_action(
                cx.listener(|this, _: &FocusNext, window, cx| this.tab_on(false, window, cx)),
            )
            .on_action(cx.listener(|this, _: &FocusPrev, window, cx| this.tab_on(true, window, cx)))
            .on_action(cx.listener(|this, _: &Dismiss, window, cx| this.close(window, cx)))
            .on_action(cx.listener(|this, _: &HideWindow, window, cx| this.close(window, cx)))
            .size_full()
            .flex()
            .flex_col()
            .pt(dp(PAD_TOP))
            .bg(t.surface)
            .font_family(crate::theme::SANS)
            .text_size(dp(13.))
            .line_height(dp(18.))
            .text_color(t.text)
            .child(self.top(&t, cx))
            .child(self.list(&t, cx))
            .child(self.foot(&t, cx))
            .when_some(self.news(), |d, news| {
                d.child(
                    div()
                        .id("phone-setup-news")
                        .role(Role::Status)
                        .aria_live(gpui::Live::Polite)
                        .aria_label(news)
                        .absolute()
                        .size_0(),
                )
            })
            .children(crate::csd::frame(window, &t, true, |window, cx| {
                window.dispatch_action(Box::new(HideWindow), cx)
            }));
        crate::csd::window(window, &t, root)
    }
}

impl Nimbra {
    /// Set up a phone, from the command palette and Settings: the window with the code. Open
    /// already, it comes forward, with a new code when the last one is spent.
    pub(super) fn open_phone_setup(&mut self, cx: &mut Context<Self>) {
        let owner = cx.weak_entity();
        let open = self.phone_window;
        // Once this update is over, as Settings opens: the window reads the app.
        cx.defer(move |cx| {
            let forward = open.is_some_and(|handle| {
                handle
                    .update(cx, |phone, window, cx| {
                        if matches!(
                            phone.shown,
                            Shown::Expired | Shown::Unconfirmed | Shown::Sent { .. }
                        ) {
                            phone.new_code(window, cx);
                        }
                        window.activate_window()
                    })
                    .is_ok()
            });
            if forward {
                return;
            }
            let (display_id, bounds) =
                crate::popup::over_main_window(crate::ui::window_size(WINDOW, cx), cx);
            let me = owner.clone();
            let opened = cx.open_window_sync(
                gpui::WindowOptions {
                    is_resizable: false,
                    ..crate::ui::app_window(
                        t!("phone-setup-title"),
                        gpui::WindowBounds::Windowed(bounds),
                        display_id,
                        16.,
                    )
                },
                |window, cx| cx.new(|cx| PhoneSetup::new(owner, window, cx)),
            );
            me.update(cx, |n, _| n.phone_window = opened.ok()).ok();
        });
    }
}

#[cfg(test)]
#[path = "phone_setup_tests.rs"]
mod tests;
