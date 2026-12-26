//! What the connected apps know about an email's sender (`integrations::About`): a band under
//! the header of their newest message, one line that opens on the rest. Nothing is drawn for
//! someone no app knows, nor while the apps are asked, so that no email moves for nothing.
//!
//! The apps are asked when a conversation is opened and stays open a moment (`SETTLES`), so
//! that going through the list asks nothing. Never about a mailing list, the person
//! themselves, or anything in Spam or Trash. The answers are only kept in memory.

use std::collections::{BTreeSet, HashMap};
use std::time::{Duration, Instant};

use gpui::Role;

use super::reader_keys::AsStop as _;
use super::send_to::{SentApp, logo};
use super::*;
use crate::integrations::{self, Every, Fact, Fault, Known, Makes, Money, State};

/// How long a conversation stays open before the apps are asked about its sender.
pub(super) const SETTLES: Duration = Duration::from_millis(400);
/// How long an answer is good for.
const KEPT: Duration = Duration::from_secs(10 * 60);
/// Narrower than this, the apps are one under the other.
const NARROW: f32 = 460.;

/// What the main window keeps of it.
#[derive(Default)]
pub(super) struct SenderFacts {
    /// Turned off in Settings › Integrations.
    pub(super) off: bool,
    /// Turned on or off since the app started.
    pub(super) chosen: bool,
    /// Whose conversation is open in the main window.
    open: Option<String>,
    /// What was asked, by address.
    asked: HashMap<String, Asked>,
    /// Whose band shows everything.
    whole: Option<String>,
    /// Over the sample data: the first one shows everything (screenshots).
    whole_on_start: bool,
    /// The apps that ask to sign in again.
    pub(super) signed_out: BTreeSet<String>,
}

struct Asked {
    at: Instant,
    /// By app: `None` until it answers.
    of: Vec<(SentApp, Option<Result<Known, Fault>>)>,
}

impl SenderFacts {
    pub(super) fn sample(screen: &str) -> Self {
        Self {
            whole_on_start: screen == "send-to-facts-all",
            ..Self::default()
        }
    }

    /// Forgets the answers: the apps are not the same, or have something new.
    pub(super) fn forget(&mut self) {
        self.asked.clear();
        self.open = None;
        self.signed_out.clear();
    }
}

impl Nimbra {
    /// The message of `mail` the band goes under, by its place (0 the latest, k + 1 is
    /// `earlier[k]`), and its sender's address: the newest that is not the person's own.
    fn sender_to_know(&self, mail: &Mail) -> Option<(usize, String)> {
        let knows = self.send_to.connected.iter().any(|app| app.about.is_some());
        if self.sender_facts.off
            || !knows
            || super::reading::in_bin(mail)
            || crate::eml_files::is_file_mail(mail)
        {
            return None;
        }
        let own = |address: &str| {
            self.shown_owns(address) || self.settings.accounts.iter().any(|a| a.owns(address))
        };
        let (at, header) = std::iter::once(&mail.header)
            .chain(mail.earlier.iter().map(|e| &e.header))
            .enumerate()
            .find(|(_, header)| {
                !header.draft
                    && !header.own_copy
                    && header.bin.is_none()
                    && !own(&header.from.address)
            })?;
        let address = header.from.address.trim().to_lowercase();
        // What Gmail sorts as mass mail, too: not all of it says how to unsubscribe.
        let mass = ["CATEGORY_PROMOTIONS", "CATEGORY_FORUMS", "CATEGORY_SOCIAL"];
        let listed = header.unsubscribe.is_some()
            || mail.labels.iter().any(|label| mass.contains(&&**label));
        (!address.is_empty() && !listed).then_some((at, address))
    }

    /// Before the main window is drawn: asks about the sender of the conversation open in it,
    /// once it has been for a moment.
    pub(super) fn sender_follow(&mut self, cx: &mut Context<Self>) {
        // Without a split, the list shows and the lit row is not open.
        let open = (!self.aimless() && !self.list_fills() && self.picked.len() < 2)
            .then(|| self.mails.get(self.selected))
            .flatten()
            .and_then(|mail| self.sender_to_know(mail))
            .map(|(_, address)| address);
        if open == self.sender_facts.open {
            return;
        }
        self.sender_facts.open.clone_from(&open);
        let Some(address) = open else {
            return;
        };
        if self.is_demo() {
            return self.ask_about(&address, cx);
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SETTLES).await;
            this.update(cx, |this, cx| {
                if this.sender_facts.open.as_ref() == Some(&address) {
                    this.ask_about(&address, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// The same for a message window, once it has been open as long.
    pub(super) fn sender_follow_in_window(&mut self, mail: &Mail, cx: &mut Context<Self>) {
        if let Some((_, address)) = self.sender_to_know(mail) {
            self.ask_about(&address, cx);
        }
    }

    /// Asks the connected apps what they know about whoever is at `address`, unless they
    /// said a moment ago.
    fn ask_about(&mut self, address: &str, cx: &mut Context<Self>) {
        let asked = &mut self.sender_facts.asked;
        if asked.get(address).is_some_and(|a| a.at.elapsed() < KEPT) {
            return;
        }
        // The last answer stays until the next one.
        let mut before = asked.remove(address).map(|a| a.of).unwrap_or_default();
        asked.retain(|_, a| a.at.elapsed() < KEPT);
        let apps: Vec<SentApp> = self
            .send_to
            .connected
            .iter()
            .filter(|app| app.about.is_some() && !self.sender_facts.signed_out.contains(&app.id))
            .cloned()
            .collect();
        let demo = self.is_demo();
        let of = apps.iter().map(|app| {
            let last = before.iter_mut().find(|(a, _)| a.id == app.id);
            let known = if demo {
                Some(Ok(sample(&app.id)))
            } else {
                last.and_then(|(_, known)| known.take())
            };
            (app.clone(), known)
        });
        let of = of.collect();
        let at = Instant::now();
        let asked = Asked { at, of };
        self.sender_facts.asked.insert(address.to_string(), asked);
        if demo {
            if std::mem::take(&mut self.sender_facts.whole_on_start) {
                self.sender_facts.whole = Some(address.to_string());
            }
            return cx.notify();
        }
        for app in apps {
            let (address, asked) = (address.to_string(), app.clone());
            cx.spawn(async move |this, cx| {
                let of = address.clone();
                let known = cx
                    .background_executor()
                    .spawn(async move { asked.about(&of, &*integrations::vault()?) })
                    .await;
                this.update(cx, |this, cx| {
                    this.sender_answered(&address, at, app, known, cx)
                })
                .ok();
            })
            .detach();
        }
    }

    fn sender_answered(
        &mut self,
        address: &str,
        at: Instant,
        app: SentApp,
        known: Result<Known, Fault>,
        cx: &mut Context<Self>,
    ) {
        let facts = &mut self.sender_facts;
        // Asked before the apps changed: no longer of use.
        let Some(asked) = facts.asked.get_mut(address).filter(|a| a.at == at) else {
            return;
        };
        let signed_out = known == Err(Fault::SignedOut);
        if let Some((_, kept)) = asked.of.iter_mut().find(|(a, _)| a.id == app.id) {
            *kept = Some(known);
        }
        // Said once: an app that just stopped answering would look like it knows no one.
        if signed_out && facts.signed_out.insert(app.id.clone()) {
            self.tell(t!("send-to-sign-in-again", app = app.name.clone()));
            if let Some(settings) = self.settings_window {
                settings.update(cx, |_, _, cx| cx.notify()).ok();
            }
        }
        cx.notify();
    }

    /// The switch in Settings › Integrations.
    pub(super) fn show_sender_facts(&mut self, on: bool, cx: &mut Context<Self>) {
        self.sender_facts.off = !on;
        self.sender_facts.chosen = true;
        self.sender_facts.forget();
        cx.notify();
        if self.is_demo() {
            return;
        }
        cx.background_executor()
            .spawn(async move { integrations::vault()?.change(|habits| habits.no_senders = !on) })
            .detach();
    }

    /// The band under the header of the message at `index`, when it is the one it goes under
    /// and an app knows its sender. `room`: the key its width is kept by (`address_room`).
    pub(super) fn sender_band(
        &self,
        t: &Theme,
        mail: &Mail,
        index: usize,
        room: String,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let (at, address) = self.sender_to_know(mail)?;
        if at != index {
            return None;
        }
        let asked = self.sender_facts.asked.get(&address)?;
        let mut known: Vec<(&SentApp, &Known)> = asked
            .of
            .iter()
            .filter_map(|(app, known)| Some((app, known.as_ref()?.as_ref().ok()?)))
            .filter(|(_, known)| !known.facts.is_empty())
            .collect();
        if known.is_empty() {
            return None;
        }
        // Payments first: they are short, and leave their room to the titles.
        known.sort_by_key(|(_, known)| !known.facts[0].is_paid());
        let narrow = self
            .address_room
            .borrow()
            .get(&room)
            .is_some_and(|width| *width < NARROW);
        let whole = self.sender_facts.whole.as_ref() == Some(&address);
        let segments = known
            .iter()
            .enumerate()
            .map(|(nth, (app, known))| segment(t, app, &known.facts[0], (index, nth)));
        let words = if whole {
            t!("send-to-show-less")
        } else {
            t!("send-to-show-all")
        };
        let hover = t.selected;
        let fold = div()
            .id(("sender-fold", index))
            .reader_stop(self.key_stop(("sender-fold", index), cx), 7., t.violet)
            .role(Role::Button)
            .aria_label(words.clone())
            .aria_expanded(whole)
            .relative()
            .flex_none()
            .flex()
            .items_center()
            .gap(dp(4.))
            .px(dp(7.))
            .py(dp(4.))
            .rounded(dp(7.))
            .text_size(dp(12.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(t.text2)
            .cursor_pointer()
            .hover(move |s| s.bg(hover))
            .child(words)
            .child(icon(if whole { "up" } else { "down" }, 12., t.text2))
            .on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                let whole = &mut this.sender_facts.whole;
                *whole = if whole.as_ref() == Some(&address) {
                    None
                } else {
                    Some(address.clone())
                };
                cx.notify();
            }));
        let columns = whole.then(|| {
            let columns: Vec<Div> = known
                .iter()
                .enumerate()
                .map(|(nth, (app, known))| self.column(t, app, known, (index, nth), cx))
                .collect();
            div()
                .flex()
                .when(narrow, |d| d.flex_col())
                .gap(dp(14.))
                .mr(dp(6.))
                .py(dp(7.))
                .border_t_1()
                .border_color(t.border)
                .children(columns.into_iter().zip(&known).map(|(column, (_, known))| {
                    let share = if known.facts[0].is_paid() { 5. } else { 7. };
                    column.min_w(dp(0.)).when(!narrow, |d| {
                        d.flex_grow(share).flex_shrink(1.).flex_basis(dp(0.))
                    })
                }))
        });
        Some(
            div()
                .relative()
                .ml(dp(40.))
                .mt(dp(1.))
                .pl(dp(11.))
                .pr(dp(5.))
                .rounded(dp(9.))
                .bg(t.hover)
                .text_size(dp(13.))
                .line_height(dp(18.))
                .text_color(t.text3)
                .child(self.measure_room(room))
                .child(
                    div()
                        .flex()
                        .when(!narrow, |d| d.items_center())
                        .gap(dp(18.))
                        .min_h(dp(34.))
                        .when(narrow, |d| d.py(dp(4.)))
                        .child(
                            div()
                                .flex_1()
                                .min_w(dp(0.))
                                .flex()
                                .map(|d| {
                                    if narrow {
                                        d.flex_col().gap(dp(5.)).py(dp(4.))
                                    } else {
                                        d.items_center().gap(dp(18.))
                                    }
                                })
                                .children(segments),
                        )
                        .child(fold),
                )
                .children(columns),
        )
    }

    /// Everything an app has on the sender, and what can be done there.
    fn column(
        &self,
        t: &Theme,
        app: &SentApp,
        known: &Known,
        (index, nth): (usize, usize),
        cx: &mut Context<Self>,
    ) -> Div {
        // No two lines of the window's bands have the same.
        let id = |line: usize| index * 1000 + nth * 10 + line;
        let rows = known.facts.iter().enumerate().map(|(line, fact)| {
            if fact.is_paid() {
                terms(t, fact)
            } else {
                self.entry(t, app, fact, id(line), cx)
            }
        });
        let rows: Vec<AnyElement> = rows.collect();
        let page = known.page.clone().map(|page| {
            let words = t!("send-to-open-in", app = app.name.clone());
            self.does_there(t, "external", words, id(8), cx)
                .role(Role::Link)
                .on_click(move |_, _, cx| {
                    cx.stop_propagation();
                    cx.open_url(&page)
                })
        });
        let create = app.saves().then(|| {
            let words = match app.makes {
                Makes::Note => t!("send-to-note-from-email"),
                _ => t!("send-to-issue-from-email"),
            };
            let app = app.clone();
            self.does_there(t, "plus", words, id(9), cx)
                .role(Role::Button)
                .on_click(cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();
                    this.send_from_reader(app.clone(), index, window, cx)
                }))
        });
        div()
            .flex()
            .flex_col()
            .children(rows)
            .when(page.is_some() || create.is_some(), |d| {
                d.child(
                    div()
                        .mt(dp(3.))
                        .pt(dp(3.))
                        .border_t_1()
                        .border_color(t.border)
                        .children(page)
                        .children(create),
                )
            })
    }

    /// An issue or a deal.
    fn entry(
        &self,
        t: &Theme,
        app: &SentApp,
        fact: &Fact,
        id: usize,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let detail = detail(fact);
        let glyph = match fact.state {
            Some(State::Done) => Some("state-done"),
            Some(State::Dropped) => Some("state-dropped"),
            Some(State::Doing) => Some("state-doing"),
            Some(State::Todo | State::Late) => Some("state-todo"),
            None => None,
        };
        let line = div()
            .flex()
            .items_center()
            .gap(dp(9.))
            .min_h(dp(32.))
            .children(glyph.map(|glyph| match fact.state {
                Some(State::Doing) => {
                    let color = logo(app, 14., t.surface, t);
                    // The logo's own colour, on the sign.
                    color.path(SharedString::from(format!("icons/{glyph}.svg")))
                }
                _ => icon(glyph, 14., t.text3),
            }))
            .child(
                div()
                    .flex_1()
                    .min_w(dp(0.))
                    .truncate()
                    .text_color(t.text)
                    .child(fact.title.clone()),
            )
            .child(div().flex_none().text_size(dp(12.)).child(detail.clone()));
        let Some(link) = fact.link.clone() else {
            return line.pr(dp(4.)).into_any_element();
        };
        let hover = t.hover;
        line.id(("sender-fact", id))
            .reader_stop(self.key_stop(("sender-fact", id), cx), 7., t.violet)
            .role(Role::Link)
            .aria_label(SharedString::from(format!("{} {detail}", fact.title)))
            .relative()
            .mx(dp(-7.))
            .pl(dp(7.))
            .pr(dp(11.))
            .rounded(dp(7.))
            .cursor_pointer()
            .hover(move |s| s.bg(hover))
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                cx.open_url(&link)
            })
            .into_any_element()
    }

    fn does_there(
        &self,
        t: &Theme,
        glyph: &str,
        words: SharedString,
        id: usize,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let hover = t.hover;
        div()
            .id(("sender-does", id))
            .reader_stop(self.key_stop(("sender-does", id), cx), 7., t.violet)
            .aria_label(words.clone())
            .relative()
            .flex()
            .items_center()
            .gap(dp(9.))
            .min_h(dp(32.))
            .mx(dp(-7.))
            .px(dp(7.))
            .rounded(dp(7.))
            .text_color(t.text2)
            .cursor_pointer()
            .hover(move |s| s.bg(hover))
            .child(icon(glyph, 14., t.text2))
            .child(div().min_w(dp(0.)).truncate().child(words))
    }
}

/// An app's line in the band: its logo, what matters most, and how it stands.
fn segment(t: &Theme, app: &SentApp, fact: &Fact, id: (usize, usize)) -> impl IntoElement + use<> {
    let late = fact.is_paid() && fact.state == Some(State::Late);
    let paid_on = |fact: &Fact| fact.last.map(|on| t!("send-to-on-date", date = day(on)));
    let (title, more): (SharedString, SharedString) = if late {
        let on = paid_on(fact).unwrap_or_default();
        (t!("send-to-payment-failed"), on)
    } else if fact.title.is_empty() {
        let on = paid_on(fact).unwrap_or_default();
        (fact.amount.as_ref().map(sum).unwrap_or_default(), on)
    } else if fact.is_paid() {
        (fact.title.clone().into(), price(fact).unwrap_or_default())
    } else {
        (fact.title.clone().into(), detail(fact))
    };
    div()
        .id(SharedString::from(format!("sender-app-{}-{}", id.0, id.1)))
        .role(Role::Label)
        .aria_label(SharedString::from(format!("{} {title} {more}", app.name)))
        .flex()
        .items_center()
        .gap(dp(8.))
        .min_w(dp(0.))
        // A price is short and stays whole; titles share what is left.
        .map(|d| match fact.is_paid() {
            true => d.flex_none().max_w_full(),
            false => d.flex_1(),
        })
        .child(logo(app, 14., t.surface, t))
        .child(
            div()
                .min_w(dp(0.))
                .truncate()
                .font_weight(FontWeight::MEDIUM)
                .text_color(if late { t.error } else { t.text })
                .child(title),
        )
        .when(!more.is_empty(), |d| {
            d.child(div().flex_none().ml(dp(-3.)).child(more))
        })
}

/// A subscription or a payment, a line for each thing there is to know.
fn terms(t: &Theme, fact: &Fact) -> AnyElement {
    let late = fact.state == Some(State::Late);
    let line = |name: SharedString, value: SharedString, late: bool| {
        div()
            .flex()
            .justify_between()
            .gap(dp(12.))
            .py(dp(4.))
            .pr(dp(4.))
            .child(div().flex_none().child(name))
            .child(
                div()
                    .min_w(dp(0.))
                    .truncate()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(if late { t.error } else { t.text })
                    .child(value),
            )
    };
    let plan = (!fact.title.is_empty())
        .then(|| line(t!("send-to-plan"), fact.title.clone().into(), false));
    let price = price(fact).map(|price| line(t!("send-to-price"), price, false));
    let paid = match (late, fact.next, fact.last) {
        (true, _, Some(on)) => {
            let words = t!("send-to-failed-on", date = day(on));
            Some(line(t!("send-to-last-payment"), words, true))
        }
        (true, _, None) => Some(line(
            t!("send-to-last-payment"),
            t!("send-to-payment-failed"),
            true,
        )),
        (_, Some(on), _) => Some(line(t!("send-to-next-payment"), day(on).into(), false)),
        (_, None, Some(on)) => Some(line(t!("send-to-last-payment"), day(on).into(), false)),
        _ => None,
    };
    div()
        .pt(dp(4.))
        .pb(dp(2.))
        .children(plan)
        .children(price)
        .children(paid)
        .into_any_element()
}

/// How an issue or a deal stands, in Nimbra's words where it knows the app's, and its amount.
fn detail(fact: &Fact) -> SharedString {
    let state = match fact.state {
        Some(State::Todo) => t!("send-to-state-todo"),
        Some(State::Doing) => t!("send-to-state-doing"),
        Some(State::Done) => t!("send-to-state-done"),
        Some(State::Dropped) => t!("send-to-state-dropped"),
        Some(State::Late) | None => fact.detail.clone().into(),
    };
    let amount = fact.amount.as_ref().map(sum).unwrap_or_default();
    match (state.is_empty(), amount.is_empty()) {
        (false, false) => format!("{amount} · {state}").into(),
        (true, _) => amount,
        _ => state,
    }
}

fn sum(money: &Money) -> SharedString {
    let digits = if integrations::has_cents(&money.currency) {
        2
    } else {
        0
    };
    crate::i18n::money(money.value, &money.currency, digits).into()
}

/// "29,00 € per month".
fn price(fact: &Fact) -> Option<SharedString> {
    let amount = sum(fact.amount.as_ref()?).to_string();
    Some(match fact.every {
        None => amount.into(),
        Some(Every::Day) => t!("send-to-per-day", amount = amount),
        Some(Every::Week) => t!("send-to-per-week", amount = amount),
        Some(Every::Month) => t!("send-to-per-month", amount = amount),
        Some(Every::Year) => t!("send-to-per-year", amount = amount),
    })
}

/// "Jan 1", with its year when it is another one.
fn day(at: i64) -> String {
    use chrono::{Datelike as _, TimeZone as _};
    let year = chrono::Local.timestamp_millis_opt(at).single();
    let pattern = if year.map(|when| when.year()) == Some(chrono::Local::now().year()) {
        crate::when::DAY_MONTH
    } else {
        crate::when::DAY_MONTH_YEAR
    };
    crate::when::millis(at, pattern)
}

/// What an app knows about anyone in the sample data.
fn sample(app: &str) -> Known {
    let link = Some("https://nimbra.me".to_string());
    if app == "stripe" {
        let in_a_week = chrono::Local::now().timestamp_millis() + 7 * 24 * 3600 * 1000;
        return Known {
            facts: vec![Fact {
                title: "Team".into(),
                amount: Some(Money {
                    value: 29.,
                    currency: "EUR".into(),
                }),
                every: Some(Every::Month),
                state: Some(State::Doing),
                next: Some(in_a_week),
                ..Fact::default()
            }],
            page: link,
        };
    }
    let issue = |title: &str, state| Fact {
        title: title.into(),
        state: Some(state),
        link: link.clone(),
        ..Fact::default()
    };
    Known {
        facts: vec![
            issue("Export stops at 1,000 rows", State::Doing),
            issue("Dark mode for shared links", State::Todo),
            issue("Sign in with a work account", State::Done),
        ],
        page: None,
    }
}

#[cfg(test)]
mod tests {
    use super::super::app_tests::{inbox, open_the_top, signed_in};
    use super::*;
    use crate::integrations::tests::{Fake, vault};

    fn with_app(test: impl FnOnce(&Entity<Nimbra>, &mut gpui::VisualTestContext, &Fake)) {
        let server = Fake::start();
        let vault = Arc::new(vault());
        let key = crate::ai::providers::Key::new("access-0");
        vault.keep_token("chained", &server.base, key).unwrap();
        integrations::TEST_VAULT.set(Some(vault));
        let mut gpui = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut gpui, inbox());
        nimbra.update(cx, |n, _| {
            n.send_to.connected.push(Arc::new(server.chained()));
        });
        open_the_top(cx);
        test(&nimbra, cx, &server);
        integrations::TEST_VAULT.set(None);
    }

    fn band(n: &Nimbra, cx: &mut Context<Nimbra>) -> bool {
        let mail = n.mails[n.selected].clone();
        let t = Theme::of(n.dark);
        n.sender_band(&t, &mail, 0, "test".into(), cx).is_some()
    }

    fn settle(cx: &mut gpui::VisualTestContext) {
        cx.run_until_parked();
        cx.executor().advance_clock(SETTLES);
        cx.run_until_parked();
    }

    #[test]
    fn the_apps_are_asked_once_a_conversation_stays_open() {
        with_app(|nimbra, cx, server| {
            let asked = || server.state.lock().unwrap().asked.len();
            assert_eq!(asked(), 0);
            assert!(!nimbra.update(cx, |n, cx| band(n, cx)));
            settle(cx);
            let once = asked();
            assert!(once > 0);
            assert!(nimbra.update(cx, |n, cx| band(n, cx)));
            // Known by now, however often it is drawn.
            nimbra.update(cx, |_, cx| cx.notify());
            settle(cx);
            assert_eq!(asked(), once);
        })
    }

    #[test]
    fn a_row_only_lit_in_the_list_asks_nothing() {
        with_app(|nimbra, cx, server| {
            nimbra.update(cx, |n, cx| {
                n.look.no_split = true;
                n.list_open = true;
                n.list_cursor = true;
                assert!(n.list_fills() && !n.aimless());
                n.sender_facts.forget();
                n.sender_follow(cx);
            });
            settle(cx);
            assert!(server.state.lock().unwrap().asked.is_empty());
        })
    }

    #[test]
    fn what_was_just_turned_off_stays_off_whatever_was_being_read() {
        with_app(|nimbra, cx, _| {
            nimbra.update(cx, |n, cx| {
                n.load_send_to(cx);
                n.show_sender_facts(false, cx);
            });
            settle(cx);
            assert!(nimbra.read_with(cx, |n, _| n.sender_facts.off));
        })
    }

    #[test]
    fn nothing_is_asked_when_off_nor_about_oneself_a_list_or_spam() {
        with_app(|nimbra, cx, server| {
            nimbra.update(cx, |n, cx| {
                let mail = n.mails[0].clone();
                let sender = Some((0, "t1@example.com".to_string()));
                assert_eq!(n.sender_to_know(&mail), sender);
                let mut list = mail.clone();
                list.header.unsubscribe = Some("<https://x.test>".into());
                assert_eq!(n.sender_to_know(&list), None);
                let mut spam = mail.clone();
                spam.labels.push("SPAM".into());
                assert_eq!(n.sender_to_know(&spam), None);
                let mut own = mail.clone();
                own.header.from.address = n.account.to_string();
                own.earlier.clear();
                assert_eq!(n.sender_to_know(&own), None);
                n.show_sender_facts(false, cx);
                assert_eq!(n.sender_to_know(&mail), None);
            });
            settle(cx);
            assert!(server.state.lock().unwrap().asked.is_empty());
            assert!(integrations::vault().unwrap().habits().no_senders);
        })
    }
}
