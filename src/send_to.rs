//! Send to an app: the open conversation's latest email as a task, an issue or a page in
//! another app (`integrations`). One small panel under the reader's ⋯, a window of its own as
//! the Snooze menu is, whose content changes at each step: the apps, the wait for the
//! browser the first time, then the email as it will be sent. The app last used has a button
//! in the reader's toolbar, straight to that last step.

use std::collections::BTreeMap;

use super::*;
use crate::ai::model::Cancel;
use crate::input::{InputEvent, TextInput};
use crate::integrations::{self, Choice, Connect, Email, Fault, Makes, Pick, Saved, Vault};
use crate::popup::close_on_outside_click;
use gpui::Role;

pub(super) type SentApp = Arc<integrations::App>;

const WIDTH: f32 = 304.;
const ROW: f32 = 34.;
const LINE: f32 = 11.;
/// The card's padding and border, top and bottom together.
const CHROME: f32 = 2. * 6. + 2.;
/// The most rows shown at once; more scroll.
const ROWS: usize = 9;
const HEAD: f32 = 38.;
const FIELD: f32 = 36.;
const TEXT: f32 = 112.;
const SEE: f32 = 32.;
const FOOT: f32 = 48.;
const FAULT: f32 = 40.;
/// The choices' own line, where there are several.
const CHOICES: f32 = 36.;
/// What to paste and where it is made, and the link there.
const PASTE: f32 = 84.;
/// The tallest step: the email, with what went wrong.
const TALLEST: f32 = CHROME + HEAD + FIELD + TEXT + SEE + 3. + CHOICES + FAULT + FOOT;
/// The most of an email's text put in the panel: an app's link takes no more.
const TEXT_MOST: usize = 8_000;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Page {
    Apps,
    /// The browser is asking to connect the app.
    Waiting,
    Form,
    /// The entries of the app's choice at this place (its teams, its projects).
    Picks(usize),
    /// The address of an app that is not listed.
    Other,
    /// The token the app gives, or its webhook's address.
    Paste,
}

/// How an app is connected.
enum How {
    /// In the browser.
    SignIn,
    /// It is whatever is at this address.
    Address(String),
    /// With what the person pasted for it.
    Pasted(String),
}

/// What a new `makes` is called: its verb, its title and what is said once done.
fn words(makes: Makes, app: &str) -> (SharedString, SharedString, SharedString) {
    let app = app.to_string();
    match makes {
        Makes::Issue => (
            t!("send-to-create-issue"),
            t!("send-to-new-issue", app = app.clone()),
            t!("send-to-issue-created", app = app),
        ),
        Makes::Task => (
            t!("send-to-create-task"),
            t!("send-to-new-task", app = app.clone()),
            t!("send-to-task-created", app = app),
        ),
        Makes::Page => (
            t!("send-to-create-page"),
            t!("send-to-new-page", app = app.clone()),
            t!("send-to-page-created", app = app),
        ),
        Makes::Message => (
            t!("send-to-send"),
            t!("send-to-new-message", app = app.clone()),
            t!("send-to-sent", app = app),
        ),
        // One that only knows about senders is sent nothing.
        Makes::Note | Makes::About => (
            t!("send-to-create-note"),
            t!("send-to-new-note", app = app.clone()),
            t!("send-to-note-added", app = app),
        ),
    }
}

pub(super) fn makes_word(makes: Makes) -> SharedString {
    match makes {
        Makes::Issue => t!("send-to-issue"),
        Makes::Task => t!("send-to-task"),
        Makes::Page => t!("send-to-page"),
        Makes::Message => t!("send-to-message"),
        Makes::Note => t!("send-to-note"),
        Makes::About => t!("send-to-about"),
    }
}

/// What an app does with an email, for its line in Settings.
pub(super) fn does(makes: Makes) -> SharedString {
    match makes {
        Makes::Issue => t!("send-to-does-issue"),
        Makes::Task => t!("send-to-does-task"),
        Makes::Page => t!("send-to-does-page"),
        Makes::Message => t!("send-to-does-message"),
        Makes::Note => t!("send-to-does-note"),
        Makes::About => t!("send-to-does-about"),
    }
}

/// Why it did not work, and what to do about it.
fn fault_words(fault: &Fault, app: &str) -> SharedString {
    let app = app.to_string();
    match fault {
        Fault::BadAddress => t!("send-to-bad-address"),
        Fault::Unreachable => t!("send-to-unreachable", app = app),
        Fault::TimedOut => t!("send-to-timed-out", app = app),
        Fault::SignedOut | Fault::Cancelled => t!("send-to-signed-out", app = app),
        Fault::NeedsToken => t!("send-to-needs-token", app = app),
        Fault::NoTool => t!("send-to-no-tool", app = app),
        Fault::Refused(why) if !why.is_empty() => {
            t!("send-to-refused", app = app, why = why.clone())
        }
        Fault::Refused(_) | Fault::BadAnswer => t!("send-to-bad-answer", app = app),
        Fault::NotKept => t!("send-to-not-kept"),
        Fault::BadToken => t!("send-to-bad-token", app = app),
        Fault::NotAllowed => t!("send-to-not-allowed"),
    }
}

/// An app's logo in its colour, moved just enough to show on `behind`.
pub(super) fn logo(app: &integrations::App, size: f32, behind: gpui::Hsla, t: &Theme) -> gpui::Svg {
    let color = app
        .color
        .as_deref()
        .and_then(crate::theme::hex_color)
        .map_or(t.text, |c| crate::theme::readable_on(c, behind, t.dark));
    icon(&app.icon(), size, color)
}

/// The email's own words: not the history quoted under them.
fn email_text(blocks: &[crate::rich::Block]) -> String {
    let mut text = String::new();
    for block in blocks.iter().filter(|b| b.quote == 0) {
        let words = block.text.trim();
        if words.is_empty() {
            continue;
        }
        if !text.is_empty() {
            text.push_str("\n\n");
        }
        text.push_str(words);
    }
    if text.chars().count() > TEXT_MOST {
        text = text.chars().take(TEXT_MOST).collect();
        text.push('…');
    }
    text
}

pub(super) struct SendToMenu {
    owner: gpui::WeakEntity<Nimbra>,
    pub(in crate::app) page: Page,
    /// The apps, and which can be sent an email now. Empty until they are read.
    apps: Vec<(SentApp, bool)>,
    app: Option<SentApp>,
    email: Email,
    title: gpui::Entity<TextInput>,
    text: gpui::Entity<TextInput>,
    address: gpui::Entity<TextInput>,
    pasted: gpui::Entity<TextInput>,
    /// The entries of the app's choices, in their order, and the ids picked.
    picks: Vec<Vec<Pick>>,
    picked: BTreeMap<String, String>,
    /// The choices are being asked for, or the email is on its way.
    loading: bool,
    sending: bool,
    pub(in crate::app) fault: Option<SharedString>,
    /// The row lit in a list.
    sel: usize,
    /// Stops the wait for the browser.
    cancel: Cancel,
    /// Counts the steps, so an answer to one left behind changes nothing.
    step: u64,
    /// Counts the times the choices are asked for: only the last answer is shown.
    asked: u64,
    vault: Option<Arc<Vault>>,
    /// Over the sample data: nothing is read, asked or sent.
    sample: bool,
    /// Opened from Settings, with no email: only to connect an app.
    only_connects: bool,
    scroll: gpui::ScrollHandle,
    text_scroll: gpui::ScrollHandle,
    dark: bool,
    focus: gpui::FocusHandle,
    /// The buttons: a choice, or Back and Cancel; then the one that goes on.
    stops: [gpui::FocusHandle; 2],
    /// The app's choices, in their order.
    chips: [gpui::FocusHandle; integrations::MOST_CHOICES],
    /// The page where what to paste is made.
    page_stop: gpui::FocusHandle,
    was_active: bool,
    opened: std::time::Instant,
    _subscriptions: Vec<gpui::Subscription>,
}

impl Drop for SendToMenu {
    fn drop(&mut self) {
        self.cancel.cancel();
    }
}

impl SendToMenu {
    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.cancel.cancel();
        window.remove_window();
        self.owner
            .update(cx, |owner, _| owner.send_to.window = None)
            .ok();
    }

    /// A click elsewhere or another app in front. Not while the browser asks, which is
    /// another app, nor while the email is on its way.
    fn dismiss(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let asking = self.page == Page::Waiting && self.fault.is_none();
        if !asking && !self.sending {
            self.close(window, cx)
        }
    }

    fn height(&self) -> f32 {
        let fault = if self.fault.is_some() { FAULT } else { 0. };
        CHROME
            + match self.page {
                Page::Apps => ROW * (self.apps.len().clamp(1, ROWS) + 1) as f32 + LINE + fault,
                Page::Waiting => HEAD + 44. + FOOT,
                Page::Form => {
                    let see = if self.email.link.is_empty() { 0. } else { SEE };
                    let choices = if self.choices().len() > 1 {
                        CHOICES
                    } else {
                        0.
                    };
                    HEAD + FIELD + 1. + TEXT + see + 2. + choices + FOOT + fault
                }
                Page::Picks(at) => {
                    let rows = self.picks.get(at).map_or(1, Vec::len).clamp(1, ROWS);
                    HEAD + ROW * rows as f32
                }
                Page::Other => HEAD + FIELD + 2. + 52. + FOOT + fault,
                Page::Paste => HEAD + FIELD + 2. + PASTE + FOOT + fault,
            }
    }

    pub(in crate::app) fn show(&mut self, page: Page, window: &mut Window, cx: &mut Context<Self>) {
        self.page = page;
        self.step += 1;
        self.sel = match page {
            Page::Picks(at) => self.picked_at(at),
            _ => 0,
        };
        let focus = match page {
            Page::Form => self.stops[1].clone(),
            Page::Waiting => self.stops[0].clone(),
            Page::Other => self.address.read(cx).focus_handle(cx),
            Page::Paste => self.pasted.read(cx).focus_handle(cx),
            _ => self.focus.clone(),
        };
        window.focus(&focus, cx);
        cx.notify();
    }

    fn fail(&mut self, fault: &Fault, cx: &mut Context<Self>) {
        let name = self.app.as_ref().map(|a| a.name.clone());
        self.fault = Some(fault_words(fault, name.as_deref().unwrap_or_default()));
        cx.notify();
    }

    /// The entry picked in the choice at `at`, or the first.
    fn picked_at(&self, at: usize) -> usize {
        let choice = self.app.as_ref().and_then(|app| app.save.choices.get(at));
        choice
            .and_then(|choice| self.picked.get(&choice.id))
            .and_then(|value| self.picks.get(at)?.iter().position(|p| p.value == *value))
            .unwrap_or(0)
    }

    /// The places of the choices the person makes: not one with a single entry, unless it is
    /// all there is to say where the email goes, nor the sender's own page.
    fn choices(&self) -> Vec<usize> {
        let Some(app) = &self.app else {
            return Vec::new();
        };
        let known: Vec<usize> = (0..self.picks.len())
            .filter(|at| !self.picks[*at].is_empty())
            .filter(|at| app.save.choices.get(*at).is_some_and(|c| !c.sender))
            .collect();
        let several: Vec<usize> = known
            .iter()
            .copied()
            .filter(|at| self.picks[*at].len() > 1)
            .collect();
        if several.is_empty() {
            known.last().copied().into_iter().collect()
        } else {
            several
        }
    }

    pub(in crate::app) fn choose(
        &mut self,
        app: SentApp,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let ready = self
            .apps
            .iter()
            .any(|(known, ready)| *ready && known.id == app.id);
        self.app = Some(app);
        self.fault = None;
        // A token pasted for one app never goes to another.
        self.pasted.update(cx, |i, cx| i.set(String::new(), 0, cx));
        if ready {
            self.write(window, cx)
        } else {
            self.sign_in(window, cx)
        }
    }

    /// The app chosen is connected in the browser, or with what it has the person paste.
    fn sign_in(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.app.as_ref().is_some_and(|app| app.page().is_some()) {
            self.loading = false;
            self.show(Page::Paste, window, cx)
        } else {
            self.connect(How::SignIn, window, cx)
        }
    }

    /// Connects an app, then goes on to the email.
    fn connect(&mut self, how: How, window: &mut Window, cx: &mut Context<Self>) {
        let Some(vault) = self.vault.clone() else {
            return self.fail(&Fault::NotKept, cx);
        };
        self.cancel = Cancel::new();
        self.fault = None;
        let from = self.page;
        if matches!(how, How::SignIn) {
            self.show(Page::Waiting, window, cx);
        } else {
            self.loading = true;
            self.step += 1;
            cx.notify();
        }
        let (step, cancel, app) = (self.step, self.cancel.clone(), self.app.clone());
        let (open, opens) = futures::channel::oneshot::channel::<String>();
        cx.spawn_in(window, async move |this, cx| {
            if let Ok(url) = opens.await {
                this.update_in(cx, |this, window, cx| {
                    if this.step == step {
                        this.loading = false;
                        this.page = Page::Waiting;
                        window.focus(&this.stops[0].clone(), cx);
                        cx.open_url(&url);
                        cx.notify();
                    }
                })
                .ok();
            }
        })
        .detach();
        cx.spawn_in(window, async move |this, cx| {
            let done = cx
                .background_executor()
                .spawn(async move {
                    let browse = move |url| {
                        open.send(url).ok();
                    };
                    let app = match (how, app) {
                        (How::Address(address), _) => {
                            integrations::add(&address, &vault, &cancel, browse)?
                        }
                        (How::SignIn, Some(app)) => {
                            integrations::connect(&app, &vault, &cancel, browse)?;
                            app
                        }
                        (How::Pasted(pasted), Some(app)) => {
                            integrations::connect_with(&app, &pasted, &vault)?;
                            app
                        }
                        (_, None) => return Err(Fault::Cancelled),
                    };
                    Ok((app, vault.habits()))
                })
                .await;
            this.update_in(cx, |this, window, cx| {
                if this.step != step {
                    return;
                }
                this.loading = false;
                // Back from the browser: Nimbra in front again, on the email.
                if this.page == Page::Waiting {
                    cx.activate(true);
                    window.activate_window();
                    close_on_outside_click(window, cx, MENU_MARGIN, Self::dismiss);
                }
                match done {
                    Ok((app, habits)) => {
                        this.pasted.update(cx, |i, cx| i.set(String::new(), 0, cx));
                        this.owner
                            .update(cx, |owner, cx| owner.load_send_to(cx))
                            .ok();
                        this.picked = habits.picked.get(&app.id).cloned().unwrap_or_default();
                        this.apps.retain(|(known, _)| known.id != app.id);
                        this.apps.push((app.clone(), true));
                        this.apps.sort_by_key(|(app, _)| app.name.to_lowercase());
                        this.app = Some(app);
                        this.write(window, cx)
                    }
                    Err(fault) => {
                        // From an app's card in Settings, it is said where it was asked.
                        let back =
                            if matches!(from, Page::Other | Page::Paste) || this.only_connects {
                                from
                            } else {
                                Page::Apps
                            };
                        this.show(back, window, cx);
                        this.fail(&fault, cx)
                    }
                }
            })
            .ok();
        })
        .detach();
    }

    /// Cuts the text to what the app takes, where the person sees it.
    fn fit(&mut self, cx: &mut Context<Self>) {
        let most = self.app.as_ref().and_then(|app| app.save.most);
        let mut text = self.text.read(cx).text().to_string();
        if most.is_some_and(|most| text.chars().count() > most) {
            integrations::cut(&mut text, most.unwrap_or_default());
            self.text.update(cx, |i, cx| i.set(text, usize::MAX, cx));
        }
    }

    /// The email as it will be sent, and what the app gives to pick from.
    fn write(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.only_connects || self.app.as_ref().is_some_and(|app| !app.saves()) {
            return self.close(window, cx);
        }
        self.show(Page::Form, window, cx);
        self.fit(cx);
        self.picks.clear();
        if self.sample {
            let choices = self.app.as_ref().map(|app| app.save.choices.iter());
            self.picks = choices.into_iter().flatten().map(sample_picks).collect();
            return;
        }
        self.ask(0, window, cx)
    }

    /// Asks the app for the entries of its choices from the one at `from` on, each with what
    /// is picked in those before it: a project's kinds of issues depend on the project.
    fn ask(&mut self, from: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.picks.truncate(from);
        self.asked += 1;
        let more = |app: &SentApp| app.save.choices.len() > from;
        let Some(app) = self.app.clone().filter(more) else {
            self.loading = false;
            return;
        };
        let Some(vault) = self.vault.clone() else {
            return;
        };
        self.loading = true;
        self.fault = None;
        let (count, asked) = (self.asked, app.clone());
        let (email, mut picked) = (self.email.clone(), self.picked.clone());
        cx.spawn_in(window, async move |this, cx| {
            let found = cx
                .background_executor()
                .spawn(async move {
                    let mut found = Vec::new();
                    for choice in &asked.save.choices[from..] {
                        let picks = asked.picks(choice, &email, &picked, &vault)?;
                        // The one picked last time while it is still there, else the first.
                        let kept = picked.remove(&choice.id);
                        let pick = picks
                            .iter()
                            .find(|pick| Some(&pick.value) == kept.as_ref())
                            .or(picks.first());
                        if let Some(pick) = pick {
                            picked.insert(choice.id.clone(), pick.value.clone());
                        }
                        // The ones after it may need it.
                        let stuck = choice.needed && picks.is_empty();
                        found.push(picks);
                        if stuck {
                            break;
                        }
                    }
                    Ok::<_, Fault>((found, picked))
                })
                .await;
            this.update_in(cx, |this, window, cx| {
                if this.asked != count {
                    return;
                }
                this.loading = false;
                match found {
                    Ok((found, picked)) => {
                        this.picked = picked;
                        this.picks.extend(found);
                        let none = app.save.choices.iter().zip(&this.picks);
                        let none = none.into_iter().find(|(c, p)| c.needed && p.is_empty());
                        this.fault = none.map(|(choice, _)| {
                            let app = app.name.clone();
                            if choice.sender {
                                t!("send-to-no-contact", app = app)
                            } else {
                                t!("send-to-nothing-there", app = app)
                            }
                        });
                        cx.notify();
                    }
                    // Taken back in the app since: it has to be connected again.
                    Err(Fault::SignedOut) => {
                        this.signed_out(&app);
                        this.sign_in(window, cx)
                    }
                    Err(fault) => this.fail(&fault, cx),
                }
            })
            .ok();
        })
        .detach();
    }

    fn signed_out(&mut self, app: &SentApp) {
        for (known, ready) in &mut self.apps {
            *ready = *ready && known.id != app.id;
        }
    }

    /// Whether everything the app needs is there.
    fn can_send(&self, cx: &App) -> bool {
        let Some(app) = &self.app else {
            return false;
        };
        !self.loading
            && !self.sending
            && !self.title.read(cx).text().trim().is_empty()
            && app
                .save
                .choices
                .iter()
                .enumerate()
                // One the app gave for this email, not one kept from another.
                .all(|(at, c)| {
                    let given = |id: &String| {
                        let picks = self.picks.get(at);
                        picks.is_some_and(|picks| picks.iter().any(|pick| pick.value == *id))
                    };
                    !c.needed || self.sample || self.picked.get(&c.id).is_some_and(given)
                })
    }

    pub(in crate::app) fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.page != Page::Form || !self.can_send(cx) {
            return;
        }
        if let Some(app) = self.app.clone().filter(|_| self.sample) {
            self.owner
                .update(cx, |owner, cx| {
                    owner.sent_to(app, Saved::There(None), cx);
                })
                .ok();
            return self.close(window, cx);
        }
        let (Some(app), Some(vault)) = (self.app.clone(), self.vault.clone()) else {
            return;
        };
        self.sending = true;
        self.fault = None;
        self.title.update(cx, |i, cx| i.set_disabled(true, cx));
        self.text.update(cx, |i, cx| i.set_disabled(true, cx));
        cx.notify();
        let email = Email {
            title: self.title.read(cx).text().trim().to_string(),
            text: self.text.read(cx).text().trim().to_string(),
            ..self.email.clone()
        };
        let (picked, sent) = (self.picked.clone(), app.clone());
        // The sender is another one next time.
        let mut kept = picked.clone();
        for choice in app.save.choices.iter().filter(|choice| choice.sender) {
            kept.remove(&choice.id);
        }
        cx.spawn_in(window, async move |this, cx| {
            let saved = cx
                .background_executor()
                .spawn(async move {
                    let saved = sent.save(&email, &picked, &vault)?;
                    // It is sent whatever happens to this: only the button is not there.
                    let _ = vault.change(|habits| {
                        habits.last = Some(sent.id.clone());
                        habits.picked.insert(sent.id.clone(), kept);
                    });
                    Ok::<_, Fault>(saved)
                })
                .await;
            this.update_in(cx, |this, window, cx| {
                this.sending = false;
                this.title.update(cx, |i, cx| i.set_disabled(false, cx));
                this.text.update(cx, |i, cx| i.set_disabled(false, cx));
                match saved {
                    Ok(saved) => {
                        this.owner
                            .update(cx, |owner, cx| owner.sent_to(app, saved, cx))
                            .ok();
                        this.close(window, cx)
                    }
                    Err(fault) => {
                        if fault == Fault::SignedOut {
                            this.signed_out(&app);
                        }
                        this.fail(&fault, cx)
                    }
                }
            })
            .ok();
        })
        .detach();
    }

    fn rows(&self) -> usize {
        match self.page {
            // One more: another app.
            Page::Apps => self.apps.len() + 1,
            Page::Picks(at) => self.picks.get(at).map_or(0, Vec::len),
            _ => 0,
        }
    }

    fn activate(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        match self.page {
            Page::Apps => match self.apps.get(index) {
                Some((app, _)) => self.choose(app.clone(), window, cx),
                None => {
                    self.fault = None;
                    self.app = None;
                    self.show(Page::Other, window, cx)
                }
            },
            Page::Picks(at) => {
                let choice = self.app.as_ref().and_then(|app| app.save.choices.get(at));
                let pick = self.picks.get(at).and_then(|picks| picks.get(index));
                let mut changed = false;
                if let (Some(choice), Some(pick)) = (choice, pick) {
                    let old = self.picked.insert(choice.id.clone(), pick.value.clone());
                    changed = old.as_ref() != Some(&pick.value);
                }
                self.show(Page::Form, window, cx);
                if changed && !self.sample {
                    self.ask(at + 1, window, cx)
                }
            }
            _ => {}
        }
    }

    fn add(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let address = self.address.read(cx).text().trim().to_string();
        if !address.is_empty() && !self.loading {
            self.connect(How::Address(address), window, cx)
        }
    }

    fn paste(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let pasted = self.pasted.read(cx).text().trim().to_string();
        if !pasted.is_empty() && !self.loading {
            self.connect(How::Pasted(pasted), window, cx)
        }
    }

    /// Opens the page of the app where what to paste is made.
    fn open_page(&mut self, cx: &mut Context<Self>) {
        if let Some(page) = self.app.as_ref().and_then(|app| app.page()) {
            cx.open_url(page)
        }
    }

    /// One step back; from the first, the panel closes.
    fn back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.page {
            _ if self.sending => {}
            // The choices after it may still be on their way.
            Page::Picks(_) => self.show(Page::Form, window, cx),
            Page::Other | Page::Paste if !self.only_connects => {
                self.cancel.cancel();
                self.fault = None;
                self.loading = false;
                self.show(Page::Apps, window, cx)
            }
            _ => self.close(window, cx),
        }
    }

    fn key(&mut self, event: &gpui::KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let k = &event.keystroke;
        let rows = self.rows();
        match k.key.as_str() {
            "escape" => self.back(window, cx),
            "enter" if k.modifiers.secondary(cx) => self.send(window, cx),
            "enter" | "space" if self.stops[0].is_focused(window) => self.first_stop(window, cx),
            "enter" | "space" if self.stops[1].is_focused(window) => self.last_stop(window, cx),
            "enter" | "space" if self.page_stop.is_focused(window) => self.open_page(cx),
            "enter" | "space" if self.chip_focused(window).is_some() => {
                if let Some(at) = self.chip_focused(window) {
                    self.show(Page::Picks(at), window, cx)
                }
            }
            "down" | "tab" if rows > 0 && !k.modifiers.shift => {
                self.sel = (self.sel + 1) % rows;
                self.lit(cx)
            }
            "up" | "tab" if rows > 0 => {
                self.sel = (self.sel + rows - 1) % rows;
                self.lit(cx)
            }
            "enter" | "space" if rows > 0 => self.activate(self.sel, window, cx),
            "tab" if k.modifiers.shift => window.focus_prev(cx),
            "tab" => window.focus_next(cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    fn chip_focused(&self, window: &Window) -> Option<usize> {
        self.chips.iter().position(|chip| chip.is_focused(window))
    }

    fn lit(&mut self, cx: &mut Context<Self>) {
        crate::ui::set_keyboard_focus(true);
        self.scroll.scroll_to_item(self.sel);
        cx.notify();
    }

    /// The button on the left: Back or Cancel.
    fn first_stop(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.page {
            Page::Form => {}
            _ => self.back(window, cx),
        }
    }

    fn last_stop(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.page {
            Page::Form => self.send(window, cx),
            Page::Other => self.add(window, cx),
            Page::Paste => self.paste(window, cx),
            _ => {}
        }
    }

    fn row(&self, index: usize, t: &Theme, cx: &mut Context<Self>) -> Stateful<Div> {
        let lit = self.sel == index;
        div()
            .id(("send-to-row", index))
            .role(Role::MenuItem)
            .aria_position_in_set(index + 1)
            .aria_size_of_set(self.rows())
            .when(lit, |d| d.aria_active_descendant_of(&self.focus))
            .flex()
            .flex_none()
            .items_center()
            .gap(dp(11.))
            .h(dp(ROW))
            .px(dp(10.))
            .rounded(dp(8.))
            .cursor_pointer()
            .when(lit, |d| d.bg(t.hover))
            .when(lit && crate::ui::keyboard_focus(), |d| {
                d.relative().child(crate::ui::focus_edge(t, 8.))
            })
            .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                if *hovered && (crate::ui::set_keyboard_focus(false) || this.sel != index) {
                    this.sel = index;
                    cx.notify();
                }
            }))
            .on_click(cx.listener(move |this, _, window, cx| this.activate(index, window, cx)))
    }

    fn list(&self, rows: Vec<Stateful<Div>>) -> Stateful<Div> {
        div()
            .id("send-to-rows")
            .flex()
            .flex_col()
            .flex_none()
            .max_h(dp(ROW * ROWS as f32))
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .children(rows)
    }

    fn head(&self, title: SharedString, t: &Theme) -> Div {
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(dp(9.))
            .h(dp(HEAD))
            .px(dp(10.))
            .font_weight(FontWeight::SEMIBOLD)
            .children(self.app.as_ref().map(|app| logo(app, 16., t.raised, t)))
            .child(div().min_w(dp(0.)).truncate().child(title))
    }

    fn fault_line(&self, t: &Theme) -> Option<Stateful<Div>> {
        let fault = self.fault.clone()?;
        Some(
            div()
                .id("send-to-fault")
                .role(Role::Alert)
                .aria_label(fault.clone())
                .flex()
                .flex_none()
                .items_center()
                .h(dp(FAULT))
                .px(dp(10.))
                .child(meta(fault, t.error).line_clamp(2)),
        )
    }

    /// The first button (`stops[0]`) or the one that goes on (`stops[1]`).
    fn button(
        &self,
        stop: usize,
        kind: ButtonKind,
        label: SharedString,
        t: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let shown = self.stops[stop].is_focused(window) && crate::ui::keyboard_focus();
        button(t, kind, &label, None)
            .id(("send-to-button", stop))
            .a11y_button(label)
            .track_focus(&self.stops[stop])
            .relative()
            .when(shown, |d| d.child(crate::ui::focus_edge(t, 9.)))
            .on_click(cx.listener(move |this, _, window, cx| {
                if stop == 0 {
                    this.first_stop(window, cx)
                } else {
                    this.last_stop(window, cx)
                }
            }))
    }

    fn foot(&self) -> Div {
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_between()
            .gap(dp(10.))
            .h(dp(FOOT))
            .px(dp(10.))
    }

    fn field_box(&self, t: &Theme) -> Div {
        div()
            .flex()
            .flex_col()
            .flex_none()
            .mx(dp(10.))
            .rounded(dp(9.))
            .border_1()
            .border_color(t.border_strong)
            .bg(t.surface)
    }

    fn apps_page(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let mut rows: Vec<_> = self
            .apps
            .iter()
            .enumerate()
            .map(|(index, (app, _))| {
                self.row(index, t, cx)
                    .aria_label(SharedString::from(app.name.clone()))
                    .aria_description(makes_word(app.makes))
                    .child(logo(app, 16., t.raised, t))
                    .child(
                        div()
                            .flex_1()
                            .min_w(dp(0.))
                            .truncate()
                            .child(app.name.clone()),
                    )
                    .child(meta(makes_word(app.makes), t.text3))
            })
            .collect();
        if rows.is_empty() {
            rows.push(div().id("send-to-reading").h(dp(ROW)));
        }
        let other = self.apps.len();
        div()
            .child(self.list(rows))
            .child(
                div()
                    .h(dp(LINE))
                    .flex()
                    .items_center()
                    .child(div().h(dp(1.)).w_full().bg(t.border)),
            )
            .child(
                self.row(other, t, cx)
                    .aria_label(t!("send-to-other"))
                    .child(icon("plus", 16., t.text2))
                    .child(div().flex_1().child(t!("send-to-other"))),
            )
            .children(self.fault_line(t))
    }

    fn waiting_page(&self, t: &Theme, window: &Window, cx: &mut Context<Self>) -> Div {
        let name = self.app.as_ref().map(|a| a.name.clone());
        let title = match name {
            Some(app) => t!("send-to-connect", app = app),
            None => t!("send-to-other"),
        };
        let (says, color) = match &self.fault {
            Some(fault) => (fault.clone(), t.error),
            None => (t!("send-to-allow"), t.text2),
        };
        div()
            .child(self.head(title, t))
            .child(
                div()
                    .id("send-to-allow")
                    .role(Role::Status)
                    .aria_label(says.clone())
                    .aria_live(gpui::Live::Polite)
                    .h(dp(44.))
                    .px(dp(10.))
                    .text_color(color)
                    .line_clamp(2)
                    .child(says),
            )
            .child(self.foot().child(self.button(
                0,
                ButtonKind::Secondary,
                t!("send-to-cancel"),
                t,
                window,
                cx,
            )))
    }

    fn form_page(&self, t: &Theme, window: &Window, cx: &mut Context<Self>) -> Div {
        let Some(app) = &self.app else {
            return div();
        };
        let (create, title, _) = words(app.makes, &app.name);
        let choices = self.choices();
        let mut chips: Vec<_> = choices
            .iter()
            .map(|at| self.choice(*at, t, window, cx).into_any_element())
            .collect();
        // One is beside the button; more have a line of their own.
        let (line, beside) = if chips.len() > 1 {
            (Some(chips), None)
        } else {
            (None, chips.pop())
        };
        let beside = match beside {
            Some(chip) => chip,
            None if self.loading => {
                meta(t!("send-to-loading", app = app.name.clone()), t.text3).into_any_element()
            }
            None => div().into_any_element(),
        };
        let ready = self.can_send(cx);
        let create = if self.sending {
            t!("send-to-sending")
        } else {
            create
        };
        div()
            .child(self.head(title, t))
            .child(
                self.field_box(t)
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .h(dp(FIELD))
                            .px(dp(11.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(div().flex_1().min_w(dp(0.)).child(self.title.clone())),
                    )
                    .child(div().flex_none().h(dp(1.)).bg(t.border))
                    .child(
                        div()
                            .id("send-to-text")
                            .flex_none()
                            .h(dp(TEXT))
                            .overflow_y_scroll()
                            .track_scroll(&self.text_scroll)
                            .px(dp(11.))
                            .py(dp(8.))
                            .text_color(t.text2)
                            .child(self.text.clone()),
                    )
                    .when(!self.email.link.is_empty(), |d| {
                        d.child(
                            div()
                                .id("send-to-see")
                                .role(Role::Label)
                                .aria_label(t!("send-to-see"))
                                .flex()
                                .flex_none()
                                .items_center()
                                .gap(dp(7.))
                                .h(dp(SEE))
                                .px(dp(11.))
                                .text_color(t.accent_text)
                                .child(icon("link", 13., t.accent_text))
                                .child(t!("send-to-see")),
                        )
                    }),
            )
            .children(line.map(|chips| {
                div()
                    .flex()
                    .flex_none()
                    .items_end()
                    .gap(dp(14.))
                    .h(dp(CHOICES))
                    .px(dp(10.))
                    .children(chips)
            }))
            .children(self.fault_line(t))
            .child(
                self.foot().child(beside).child(
                    self.button(1, ButtonKind::Primary, create, t, window, cx)
                        .when(!ready, |d| d.opacity(0.5).aria_disabled(true)),
                ),
            )
    }

    /// What is picked in the choice at `at`, to change it.
    fn choice(
        &self,
        at: usize,
        t: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let pick = self.picks.get(at).and_then(|p| p.get(self.picked_at(at)));
        let name = SharedString::from(pick.map(|p| p.name.clone()).unwrap_or_default());
        let hover = t.hover;
        let ringed = self.chips[at].is_focused(window) && crate::ui::keyboard_focus();
        div()
            .id(("send-to-choice", at))
            .role(Role::ComboBox)
            .aria_label(name.clone())
            .aria_expanded(false)
            .track_focus(&self.chips[at])
            .relative()
            .when(ringed, |d| d.child(crate::ui::focus_edge(t, 8.)))
            .flex()
            .items_center()
            .gap(dp(6.))
            .min_w(dp(0.))
            .h(dp(30.))
            .px(dp(8.))
            .ml(dp(-8.))
            .rounded(dp(8.))
            .cursor_pointer()
            .hover(move |s| s.bg(hover))
            .child(div().min_w(dp(0.)).truncate().child(name))
            .child(icon("down", 13., t.text2))
            .on_click(
                cx.listener(move |this, _, window, cx| this.show(Page::Picks(at), window, cx)),
            )
    }

    fn picks_page(&self, at: usize, t: &Theme, cx: &mut Context<Self>) -> Div {
        let chosen = self.picked_at(at);
        let rows = self.picks.get(at).into_iter().flatten().enumerate();
        let rows = rows
            .map(|(index, pick)| {
                self.row(index, t, cx)
                    .role(Role::MenuItemRadio)
                    .aria_label(SharedString::from(pick.name.clone()))
                    .aria_toggled((index == chosen).into())
                    .child(
                        div()
                            .flex_1()
                            .min_w(dp(0.))
                            .truncate()
                            .child(pick.name.clone()),
                    )
                    .when(index == chosen, |d| d.child(icon("check", 14., t.violet)))
            })
            .collect();
        div()
            .child(self.head(t!("send-to-where"), t))
            .child(self.list(rows))
    }

    fn other_page(&self, t: &Theme, window: &Window, cx: &mut Context<Self>) -> Div {
        let ready = !self.loading && !self.address.read(cx).text().trim().is_empty();
        let add = if self.loading {
            t!("send-to-adding")
        } else {
            t!("send-to-add")
        };
        div()
            .child(self.head(t!("send-to-other"), t))
            .child(
                self.field_box(t).child(
                    div()
                        .flex()
                        .items_center()
                        .h(dp(FIELD))
                        .px(dp(11.))
                        .child(div().flex_1().min_w(dp(0.)).child(self.address.clone())),
                ),
            )
            .child(
                div()
                    .h(dp(52.))
                    .px(dp(10.))
                    .pt(dp(8.))
                    .child(meta(t!("send-to-other-hint"), t.text2).line_clamp(2)),
            )
            .children(self.fault_line(t))
            .child(
                self.foot()
                    .child(self.button(0, ButtonKind::Secondary, t!("send-to-back"), t, window, cx))
                    .child(
                        self.button(1, ButtonKind::Primary, add, t, window, cx)
                            .when(!ready, |d| d.opacity(0.5).aria_disabled(true)),
                    ),
            )
    }

    /// The token or the address the app gives, and the link to where it does.
    fn paste_page(&self, t: &Theme, window: &Window, cx: &mut Context<Self>) -> Div {
        let Some(app) = &self.app else {
            return div();
        };
        let name = app.name.clone();
        let ready = !self.loading && !self.pasted.read(cx).text().trim().is_empty();
        let connect = if self.loading {
            t!("send-to-loading", app = name.clone())
        } else {
            t!("send-to-connect-button")
        };
        let mut says = match &app.connect {
            Connect::Hook(_) => t!("send-to-paste-hook", app = name.clone()),
            _ => t!("send-to-paste-token", app = name.clone()),
        }
        .to_string();
        if let Some(needs) = app.needs() {
            says = format!("{says} {}", t!("send-to-paste-needs", needs = needs));
        }
        let opens = t!("send-to-open-app", app = name.clone());
        let ringed = self.page_stop.is_focused(window) && crate::ui::keyboard_focus();
        div()
            .child(self.head(t!("send-to-connect", app = name), t))
            .child(
                self.field_box(t).child(
                    div()
                        .flex()
                        .items_center()
                        .h(dp(FIELD))
                        .px(dp(11.))
                        .child(div().flex_1().min_w(dp(0.)).child(self.pasted.clone())),
                ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .items_start()
                    .gap(dp(4.))
                    .h(dp(PASTE))
                    .px(dp(10.))
                    .pt(dp(8.))
                    .child(meta(says, t.text2).line_clamp(3))
                    .child(
                        div()
                            .id("send-to-page")
                            .role(Role::Link)
                            .aria_label(opens.clone())
                            .track_focus(&self.page_stop)
                            .relative()
                            .when(ringed, |d| d.child(crate::ui::focus_edge(t, 6.)))
                            .flex()
                            .items_center()
                            .gap(dp(5.))
                            .rounded(dp(6.))
                            .cursor_pointer()
                            .text_color(t.accent_text)
                            .child(opens)
                            .child(icon("external", 12., t.accent_text))
                            .on_click(cx.listener(|this, _, _, cx| this.open_page(cx))),
                    ),
            )
            .children(self.fault_line(t))
            .child(
                self.foot()
                    .child(self.button(0, ButtonKind::Secondary, t!("send-to-back"), t, window, cx))
                    .child(
                        self.button(1, ButtonKind::Primary, connect, t, window, cx)
                            .when(!ready, |d| d.opacity(0.5).aria_disabled(true)),
                    ),
            )
    }
}

/// What the choices offer over the sample data.
fn sample_picks(choice: &Choice) -> Vec<Pick> {
    let names: &[&str] = match choice.id.as_str() {
        "site" | "workspace" => &["Nimbra"],
        "type" => &["Task", "Bug"],
        _ => &["Product", "Support", "Web"],
    };
    let pick = |name: &&str| Pick {
        value: name.to_string(),
        name: name.to_string(),
    };
    names.iter().map(pick).collect()
}

impl Render for SendToMenu {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::ui::apply_zoom(window);
        // The window is as tall as the step it shows.
        let size = gpui::size(
            to_screen(WIDTH + 2. * MENU_MARGIN),
            to_screen(self.height() + 2. * MENU_MARGIN),
        );
        if window.bounds().size != size {
            window.resize(size);
        }
        let t = Theme::of(self.dark);
        let list = matches!(self.page, Page::Apps | Page::Picks(_));
        let body = match self.page {
            Page::Apps => self.apps_page(&t, cx),
            Page::Waiting => self.waiting_page(&t, window, cx),
            Page::Form => self.form_page(&t, window, cx),
            Page::Picks(at) => self.picks_page(at, &t, cx),
            Page::Other => self.other_page(&t, window, cx),
            Page::Paste => self.paste_page(&t, window, cx),
        };
        div()
            .id("send-to")
            .role(if list { Role::Menu } else { Role::Dialog })
            .aria_label(t!("send-to-title"))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                this.key(event, window, cx)
            }))
            .size_full()
            .p(dp(MENU_MARGIN))
            .font_family(crate::theme::SANS)
            .text_size(dp(13.))
            .line_height(dp(18.))
            .text_color(t.text)
            .child(
                div()
                    .size_full()
                    .p(dp(6.))
                    .rounded(dp(12.))
                    .bg(t.raised)
                    .border_1()
                    .border_color(t.border_strong)
                    .shadow(popup_shadows(&t))
                    .child(body.flex().flex_col()),
            )
    }
}

/// What the main window keeps of it.
#[derive(Default)]
pub(super) struct SendTo {
    pub(super) window: Option<gpui::WindowHandle<SendToMenu>>,
    /// The app last used, with a button in the reader's toolbar.
    pub(super) last: Option<SentApp>,
    /// The apps signed in to, for Settings › Integrations to sign out of.
    pub(super) connected: Vec<SentApp>,
}

impl SendTo {
    /// Over the sample data: what is connected on the screens that show it (screenshots).
    pub(super) fn sample(screen: &str) -> Self {
        let ids: &[&str] = match screen {
            "settings-integrations" => &["linear"],
            "send-to-facts" | "send-to-facts-all" => &["linear", "stripe"],
            _ => &[],
        };
        let connected = |app: &SentApp| ids.contains(&app.id.as_str());
        Self {
            connected: integrations::apps().into_iter().filter(connected).collect(),
            ..Self::default()
        }
    }
}

impl Nimbra {
    /// Whether the open conversation can be sent to an app: one, read, not a draft.
    pub(super) fn can_send_to(&self) -> bool {
        self.picked.len() < 2
            && self.mailbox.base() != View::Drafts
            && !self.in_scheduled()
            && self
                .mails
                .get(self.selected)
                .is_some_and(|m| m.loaded || self.is_demo())
    }

    /// Reads which apps are connected and which was last used.
    pub(super) fn load_send_to(&mut self, cx: &mut Context<Self>) {
        if self.is_demo() {
            return;
        }
        cx.spawn(async move |this, cx| {
            let read = cx
                .background_executor()
                .spawn(async { integrations::vault_if_used().map(|vault| read_apps(&vault)) })
                .await;
            this.update(cx, |this, cx| {
                if let Some((last, connected, no_senders)) = read {
                    // What was just chosen in Settings is newer than what was read.
                    if !this.sender_facts.chosen {
                        this.sender_facts.off = no_senders;
                    }
                    this.sender_facts.forget();
                    this.send_to.last = last;
                    this.send_to.connected = connected;
                    if let Some(settings) = this.settings_window {
                        settings.update(cx, |_, _, cx| cx.notify()).ok();
                    }
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// Opens the panel under the ⋯ of the window it was asked from: on the apps, or straight
    /// on the email for `app`.
    pub(super) fn open_send_to(
        &mut self,
        app: Option<SentApp>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_send_to_from(app, 0, window, cx)
    }

    /// The same from the reader, on the message at `at` (0 the latest, k + 1 is
    /// `earlier[k]`). In a message window, for its conversation, made the open one first
    /// (`MessageWindow::on_thread`), once this click is over.
    pub(super) fn send_from_reader(
        &mut self,
        app: SentApp,
        at: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(host) = window.root::<MessageWindow>().flatten() else {
            return self.open_send_to_from(Some(app), at, window, cx);
        };
        let here = window.window_handle();
        cx.defer(move |cx| {
            here.update(cx, |_, window, cx| {
                host.update(cx, |host, cx| {
                    host.on_thread(window, cx, |n, window, cx| {
                        n.open_send_to_from(Some(app), at, window, cx)
                    })
                })
            })
            .ok();
        });
    }

    fn open_send_to_from(
        &mut self,
        app: Option<SentApp>,
        at: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(open) = self.send_to.window.take() {
            remove_popup(open, cx);
            return;
        }
        if !self.can_send_to() {
            return;
        }
        let Some(mail) = self.mails.get(self.selected) else {
            return;
        };
        let earlier = at.checked_sub(1).and_then(|k| mail.earlier.get(k));
        let (header, blocks) = match earlier {
            Some(earlier) => (&earlier.header, &earlier.blocks[..]),
            None => (&mail.header, self.latest_blocks(mail)),
        };
        let email = Email {
            title: mail.subject.trim().to_string(),
            text: email_text(blocks),
            // The sample mail has no Message-ID: the panel shows as it is over real mail.
            link: if self.is_demo() {
                "nimbra://message/sample".into()
            } else {
                nimbra_core::links::message_link(&header.message_id).unwrap_or_default()
            },
            link_words: t!("send-to-see").to_string(),
            from_name: header.from.name.clone(),
            from: header.from.address.clone(),
        };
        let viewport = window.viewport_size();
        let anchor = self
            .menu_anchors
            .borrow()
            .get(&(window.window_handle().window_id(), Menu::More))
            .copied();
        let (right, top) = match anchor {
            Some((_, bottom, right)) => (right, bottom + 4.),
            None => (from_screen(viewport.width) - 16., crate::ui::top_bar() - 4.),
        };
        self.open_send_to_at((right, top), Some(email), app, window, cx)
    }

    /// The panel's window, its top-right corner at `(right, top)` in `window`, kept on its
    /// screen however tall a step is.
    fn open_send_to_at(
        &mut self,
        (right, top): (f32, f32),
        email: Option<Email>,
        app: Option<SentApp>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let left = (right - WIDTH).max(8.);
        let origin = window.bounds().origin;
        let bounds = gpui::Bounds::new(
            gpui::point(
                origin.x + to_screen(left - MENU_MARGIN),
                origin.y + to_screen(top - MENU_MARGIN),
            ),
            gpui::size(
                to_screen(WIDTH + 2. * MENU_MARGIN),
                to_screen(6. * ROW + LINE + CHROME + 2. * MENU_MARGIN),
            ),
        );
        let display = crate::popup::display_of(window, cx);
        let mut bounds = bounds;
        if let Some(screen) = display.and_then(|id| cx.find_display(id)) {
            let lowest = screen.bounds().size.height - to_screen(TALLEST + 2. * MENU_MARGIN);
            bounds.origin.y = bounds.origin.y.min(lowest).max(px(0.));
        }
        let (owner, dark, sample) = (cx.weak_entity(), self.dark, self.is_demo());
        let opened = crate::popup::open(cx, bounds, display, true, true, |window, cx| {
            cx.new(|cx| SendToMenu::new(owner, email, app, dark, sample, window, cx))
        });
        self.send_to.window = opened.ok();
    }

    /// The same panel under a button of Settings' cards (its right and bottom), to connect
    /// `app`, or without one an app by its address, with no email to send.
    pub(super) fn open_connect_app(
        &mut self,
        under: (f32, f32),
        app: Option<SentApp>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(open) = self.send_to.window.take() {
            remove_popup(open, cx);
            return;
        }
        self.open_send_to_at(under, None, app, window, cx)
    }

    /// An email is in `app`: a notice says so, with a button to it when it has an address.
    fn sent_to(&mut self, app: SentApp, saved: Saved, cx: &mut Context<Self>) {
        let said = match &saved {
            // The app opens and takes it from there.
            Saved::Open(_) => t!("send-to-sent", app = app.name.clone()),
            Saved::There(_) => words(app.makes, &app.name).2,
            Saved::Partly(_) => t!("send-to-partly", app = app.name.clone()),
        };
        match saved {
            Saved::Open(link) => cx.open_url(&link),
            Saved::There(Some(link)) | Saved::Partly(Some(link)) => {
                self.notice_action = Some((said.clone(), NoticeAction::OpenLink(link)));
            }
            Saved::There(None) | Saved::Partly(None) => {}
        }
        self.send_to.last = Some(app);
        self.load_send_to(cx);
        self.tell(said);
        cx.notify();
    }

    /// Signs out of an app: Nimbra forgets it, its button goes.
    pub(super) fn leave_app(&mut self, id: String, cx: &mut Context<Self>) {
        if self.is_demo() {
            self.send_to.connected.retain(|app| app.id != id);
            return cx.notify();
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .spawn(async move { integrations::vault()?.leave(&id) })
                .await
                .ok();
            this.update(cx, |this, cx| this.load_send_to(cx)).ok();
        })
        .detach();
    }
}

/// The app last used, while it is still connected, and those signed in to.
/// The app last used, the connected ones, and whether they are never asked about senders.
fn read_apps(vault: &Vault) -> (Option<SentApp>, Vec<SentApp>, bool) {
    let (habits, apps) = (vault.habits(), vault.apps());
    let last = apps
        .iter()
        .find(|app| Some(&app.id) == habits.last.as_ref() && vault.ready(app))
        .cloned();
    let connected = apps.into_iter().filter(|app| vault.has(&app.id)).collect();
    (last, connected, !vault.asks_senders())
}

impl SendToMenu {
    #[allow(clippy::too_many_arguments)]
    fn new(
        owner: gpui::WeakEntity<Nimbra>,
        email: Option<Email>,
        app: Option<SentApp>,
        dark: bool,
        sample: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        close_on_outside_click(window, cx, MENU_MARGIN, Self::dismiss);
        let t = Theme::of(dark);
        let only_connects = email.is_none();
        let email = email.unwrap_or_default();
        let field = |label: SharedString, words: &str, cx: &mut Context<Self>| {
            let words = words.to_string();
            cx.new(|cx| {
                let mut input = TextInput::new(cx, &label, t.text3, t.violet);
                input.set_label(label);
                input.tab_moves_focus();
                input.set(words, 0, cx);
                input
            })
        };
        let title = field(t!("send-to-title-field"), &email.title, cx);
        let text = field(t!("send-to-text-field"), &email.text, cx);
        text.update(cx, |input, _| input.multiline());
        let address = field(t!("send-to-other-address"), "", cx);
        let pasted = field(t!("send-to-paste"), "", cx);
        // Whoever has it can write there.
        pasted.update(cx, |input, _| input.set_secret(true));
        let subscriptions = vec![
            cx.subscribe_in(&pasted, window, |this, _, event, window, cx| match event {
                InputEvent::Enter => this.paste(window, cx),
                InputEvent::Changed => {
                    this.fault = None;
                    cx.notify()
                }
                _ => {}
            }),
            cx.subscribe_in(&title, window, |this, _, event, window, cx| match event {
                // Return goes on to the text; ⌘Return sends.
                InputEvent::Enter => window.focus(&this.text.read(cx).focus_handle(cx), cx),
                InputEvent::Changed => cx.notify(),
                _ => {}
            }),
            cx.subscribe_in(&text, window, |this, _, event, window, cx| match event {
                InputEvent::Enter => this.send(window, cx),
                InputEvent::Changed => this.fit(cx),
                _ => {}
            }),
            cx.subscribe_in(&address, window, |this, _, event, window, cx| match event {
                InputEvent::Enter => this.add(window, cx),
                InputEvent::Changed => {
                    this.fault = None;
                    cx.notify()
                }
                _ => {}
            }),
            cx.observe_window_activation(window, |this: &mut Self, window, cx| {
                if window.is_window_active() {
                    this.was_active = true;
                } else if this.was_active && this.opened.elapsed() > Duration::from_millis(500) {
                    this.dismiss(window, cx);
                }
            }),
        ];
        let focus = cx.focus_handle();
        if only_connects && app.is_none() {
            window.focus(&address.read(cx).focus_handle(cx), cx);
        } else {
            window.focus(&focus, cx);
        }
        if sample {
            cx.defer_in(window, |this, window, cx| {
                this.apps = integrations::apps()
                    .into_iter()
                    .filter(|app| app.saves())
                    .map(|a| (a, true))
                    .collect();
                if let Some(app) = this.app.clone() {
                    this.loading = false;
                    this.choose(app, window, cx);
                }
                cx.notify();
            });
        }
        cx.spawn_in(window, async move |this, cx| {
            if sample {
                return;
            }
            let read = cx
                .background_executor()
                .spawn(async move {
                    let vault = integrations::vault()?;
                    let apps: Vec<_> = vault
                        .apps()
                        .into_iter()
                        // Settings connects those that only know about senders too.
                        .filter(|app| only_connects || app.saves())
                        .map(|app| {
                            let ready = vault.ready(&app);
                            (app, ready)
                        })
                        .collect();
                    let habits = vault.habits();
                    Ok::<_, Fault>((vault, apps, habits))
                })
                .await;
            this.update_in(cx, |this, window, cx| {
                this.loading = false;
                match read {
                    Ok((vault, apps, habits)) => {
                        this.vault = Some(vault);
                        this.apps = apps;
                        if let Some(app) = this.app.take() {
                            this.picked = habits.picked.get(&app.id).cloned().unwrap_or_default();
                            this.choose(app, window, cx);
                        }
                    }
                    Err(fault) => {
                        this.apps = integrations::apps()
                            .into_iter()
                            .filter(|app| app.saves())
                            .map(|app| (app, false))
                            .collect();
                        if !only_connects {
                            this.page = Page::Apps;
                        }
                        this.fail(&fault, cx);
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        Self {
            owner,
            // For an app already used, the email shows at once.
            page: match (only_connects, app.is_some()) {
                (true, true) if app.as_ref().is_some_and(|app| app.page().is_some()) => Page::Paste,
                (true, true) => Page::Waiting,
                (true, false) => Page::Other,
                (false, true) => Page::Form,
                (false, false) => Page::Apps,
            },
            loading: app.is_some(),
            apps: Vec::new(),
            app,
            email,
            title,
            text,
            address,
            pasted,
            picks: Vec::new(),
            picked: BTreeMap::new(),
            sending: false,
            fault: None,
            sel: 0,
            cancel: Cancel::new(),
            step: 0,
            asked: 0,
            vault: None,
            sample,
            scroll: gpui::ScrollHandle::new(),
            text_scroll: gpui::ScrollHandle::new(),
            only_connects,
            dark,
            focus,
            stops: [
                cx.focus_handle().tab_stop(true),
                cx.focus_handle().tab_stop(true),
            ],
            chips: std::array::from_fn(|_| cx.focus_handle().tab_stop(true)),
            page_stop: cx.focus_handle().tab_stop(true),
            was_active: false,
            opened: std::time::Instant::now(),
            _subscriptions: subscriptions,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::app_tests::{inbox, open_the_top, signed_in};
    use super::*;
    use crate::integrations::tests::{Fake, vault};

    /// The latest email open, and a webhook connected.
    fn with_webhook(
        test: impl FnOnce(&Entity<Nimbra>, &mut gpui::VisualTestContext, &Fake, SentApp),
    ) {
        let server = Fake::start();
        let vault = Arc::new(vault());
        let address = format!("{}/hook", server.base);
        let app = integrations::add(&address, &vault, &Cancel::new(), |_| {}).unwrap();
        integrations::TEST_VAULT.set(Some(vault));
        let mut gpui = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut gpui, inbox());
        open_the_top(cx);
        test(&nimbra, cx, &server, app);
        integrations::TEST_VAULT.set(None);
    }

    fn open_panel(
        nimbra: &Entity<Nimbra>,
        cx: &mut gpui::VisualTestContext,
        app: Option<SentApp>,
    ) -> gpui::WindowHandle<SendToMenu> {
        nimbra.update_in(cx, |n, window, cx| n.open_send_to(app, window, cx));
        cx.run_until_parked();
        nimbra
            .read_with(cx, |n, _| n.send_to.window)
            .expect("the panel opens")
    }

    #[test]
    fn an_email_is_sent_as_shown_and_its_app_gets_a_button() {
        with_webhook(|nimbra, cx, server, app| {
            let panel = open_panel(nimbra, cx, None);
            assert_eq!(panel.read_with(cx, |p, _| p.page).unwrap(), Page::Apps);
            panel
                .update(cx, |p, window, cx| p.choose(app.clone(), window, cx))
                .unwrap();
            cx.run_until_parked();
            let subject = nimbra.read_with(cx, |n, _| n.mails[n.selected].subject.clone());
            panel
                .update(cx, |p, _, cx| {
                    assert_eq!(p.page, Page::Form);
                    assert_eq!(p.title.read(cx).text(), subject);
                    p.title
                        .update(cx, |i, cx| i.set("Mine".into(), usize::MAX, cx));
                })
                .unwrap();
            // Nothing leaves before the button is pressed.
            assert!(server.state.lock().unwrap().calls.is_empty());
            panel
                .update(cx, |p, window, cx| p.send(window, cx))
                .unwrap();
            cx.run_until_parked();
            {
                let sent = &server.state.lock().unwrap().calls;
                assert_eq!(sent.len(), 1);
                assert_eq!(sent[0]["title"], "Mine");
            }
            nimbra.read_with(cx, |n, _| {
                assert!(n.send_to.window.is_none(), "the panel closes");
                assert_eq!(n.send_to.last.as_ref().unwrap().id, app.id);
                assert_eq!(n.send_to.connected.len(), 1);
            });
            // Its button goes straight to the email.
            let panel = open_panel(nimbra, cx, Some(app.clone()));
            assert_eq!(panel.read_with(cx, |p, _| p.page).unwrap(), Page::Form);
            cx.cx.simulate_keystrokes(panel.into(), "escape");
            cx.run_until_parked();
            assert!(nimbra.read_with(cx, |n, _| n.send_to.window.is_none()));
            // Disconnected, nothing of it is left.
            nimbra.update(cx, |n, cx| n.leave_app(app.id.clone(), cx));
            cx.run_until_parked();
            nimbra.read_with(cx, |n, _| {
                assert!(n.send_to.last.is_none() && n.send_to.connected.is_empty());
            });
        })
    }

    #[test]
    fn a_refusal_keeps_the_panel_and_what_was_typed() {
        with_webhook(|nimbra, cx, server, app| {
            let panel = open_panel(nimbra, cx, Some(app));
            server.state.lock().unwrap().refuses = true;
            panel
                .update(cx, |p, window, cx| {
                    p.title
                        .update(cx, |i, cx| i.set("Mine".into(), usize::MAX, cx));
                    p.send(window, cx)
                })
                .unwrap();
            cx.run_until_parked();
            panel
                .read_with(cx, |p, cx| {
                    assert!(p.fault.is_some() && !p.sending);
                    assert_eq!(p.title.read(cx).text(), "Mine");
                })
                .unwrap();
        })
    }

    #[test]
    fn the_keys_go_through_the_steps_and_back() {
        with_webhook(|nimbra, cx, _, _| {
            let panel = open_panel(nimbra, cx, None);
            let page = |cx: &mut gpui::VisualTestContext| panel.read_with(cx, |p, _| p.page);
            // Up from the first row: the last, another app.
            cx.cx.simulate_keystrokes(panel.into(), "up enter");
            cx.run_until_parked();
            assert_eq!(page(cx).unwrap(), Page::Other);
            cx.cx.simulate_keystrokes(panel.into(), "escape");
            cx.run_until_parked();
            assert_eq!(page(cx).unwrap(), Page::Apps);
        })
    }

    #[test]
    fn settings_connects_an_app_without_an_email() {
        with_webhook(|nimbra, cx, server, _| {
            nimbra.update_in(cx, |n, window, cx| {
                n.open_connect_app((400., 200.), None, window, cx)
            });
            cx.run_until_parked();
            let panel = nimbra
                .read_with(cx, |n, _| n.send_to.window)
                .expect("the panel opens");
            let address = format!("{}/hook?second", server.base);
            panel
                .update(cx, |p, window, cx| {
                    assert_eq!(p.page, Page::Other);
                    p.address.update(cx, |i, cx| i.set(address, usize::MAX, cx));
                    p.add(window, cx)
                })
                .unwrap();
            cx.run_until_parked();
            nimbra.read_with(cx, |n, _| {
                assert!(n.send_to.window.is_none(), "connected, the panel closes");
                assert_eq!(n.send_to.connected.len(), 2);
            });
            assert!(server.state.lock().unwrap().calls.is_empty());
        })
    }

    #[test]
    fn a_card_that_cannot_connect_says_why_in_place() {
        with_webhook(|nimbra, cx, server, _| {
            server.state.lock().unwrap().impostor = true;
            let app = Arc::new(server.app());
            nimbra.update_in(cx, |n, window, cx| {
                n.open_connect_app((400., 200.), Some(app), window, cx)
            });
            cx.run_until_parked();
            let panel = nimbra
                .read_with(cx, |n, _| n.send_to.window)
                .expect("the panel stays");
            panel
                .read_with(cx, |p, _| {
                    assert_eq!(p.page, Page::Waiting);
                    assert!(p.fault.is_some());
                })
                .unwrap();
            cx.cx.simulate_keystrokes(panel.into(), "escape");
            cx.run_until_parked();
            assert!(nimbra.read_with(cx, |n, _| n.send_to.window.is_none()));
        })
    }

    fn known(id: &str) -> SentApp {
        let mut apps = integrations::apps().into_iter();
        apps.find(|app| app.id == id).expect("an app's id")
    }

    #[test]
    fn an_app_with_a_token_asks_for_it_and_says_when_it_is_not_one() {
        with_webhook(|nimbra, cx, _, _| {
            let slack = known("slack");
            nimbra.update_in(cx, |n, window, cx| {
                n.open_connect_app((400., 200.), Some(slack), window, cx)
            });
            cx.run_until_parked();
            let panel = nimbra
                .read_with(cx, |n, _| n.send_to.window)
                .expect("the panel opens");
            assert!(
                panel
                    .read_with(cx, |p, cx| p.pasted.read(cx).text().is_empty())
                    .unwrap()
            );
            let paste = |cx: &mut gpui::VisualTestContext, words: &str| {
                let words = words.to_string();
                panel
                    .update(cx, |p, window, cx| {
                        assert_eq!(p.page, Page::Paste);
                        p.pasted.update(cx, |i, cx| i.set(words, usize::MAX, cx));
                        p.paste(window, cx)
                    })
                    .unwrap();
                cx.run_until_parked();
            };
            paste(cx, "https://elsewhere.example/hook");
            assert!(panel.read_with(cx, |p, _| p.fault.is_some()).unwrap());
            paste(cx, " https://hooks.slack.com/services/T/B/x ");
            nimbra.read_with(cx, |n, _| {
                assert!(n.send_to.window.is_none(), "connected, the panel closes");
                assert!(n.send_to.connected.iter().any(|app| app.id == "slack"));
            });
        })
    }

    #[test]
    fn a_token_pasted_for_one_app_is_gone_when_another_is_chosen() {
        with_webhook(|nimbra, cx, _, _| {
            let panel = open_panel(nimbra, cx, None);
            panel
                .update(cx, |p, window, cx| {
                    p.choose(known("github"), window, cx);
                    assert_eq!(p.page, Page::Paste);
                    p.pasted
                        .update(cx, |i, cx| i.set("secret".into(), usize::MAX, cx));
                    p.back(window, cx);
                    p.choose(known("asana"), window, cx);
                    assert_eq!(p.page, Page::Paste);
                    assert!(p.pasted.read(cx).text().is_empty());
                })
                .unwrap();
        })
    }

    #[test]
    fn a_contact_kept_from_another_email_sends_nothing() {
        with_webhook(|nimbra, cx, server, _| {
            let app = Arc::new(server.chained());
            let panel = open_panel(nimbra, cx, None);
            panel
                .update(cx, |p, _, cx| {
                    p.app = Some(app);
                    p.page = Page::Form;
                    p.loading = false;
                    p.picked.insert("project".into(), "one".into());
                    p.picked.insert("kind".into(), "one-task".into());
                    // What the app has for this email never came.
                    p.picks.clear();
                    assert!(!p.can_send(cx));
                })
                .unwrap();
        })
    }

    #[test]
    fn a_text_too_long_for_the_app_is_cut_where_it_shows() {
        with_webhook(|nimbra, cx, _, _| {
            let panel = open_panel(nimbra, cx, None);
            panel
                .update(cx, |p, _, cx| {
                    p.app = Some(known("discord"));
                    p.text
                        .update(cx, |i, cx| i.set("a".repeat(5000), usize::MAX, cx));
                    p.fit(cx);
                    assert_eq!(p.text.read(cx).text().chars().count(), 3500);
                })
                .unwrap();
        })
    }

    #[test]
    fn a_choice_that_changes_asks_again_for_the_ones_after_it() {
        with_webhook(|nimbra, cx, server, _| {
            let app = Arc::new(server.chained());
            let vault = integrations::vault().unwrap();
            vault
                .keep_token(
                    "chained",
                    &server.base,
                    crate::ai::providers::Key::new("access-0"),
                )
                .unwrap();
            let panel = open_panel(nimbra, cx, None);
            panel
                .update(cx, |p, window, cx| {
                    p.apps.push((app.clone(), true));
                    p.choose(app.clone(), window, cx)
                })
                .unwrap();
            cx.run_until_parked();
            let now = |cx: &mut gpui::VisualTestContext| {
                panel
                    .read_with(cx, |p, _| {
                        (p.picked["project"].clone(), p.picked["kind"].clone())
                    })
                    .unwrap()
            };
            assert_eq!(now(cx), ("one".into(), "one-task".into()));
            assert_eq!(panel.read_with(cx, |p, _| p.choices()).unwrap(), [0, 1]);
            panel
                .update(cx, |p, window, cx| {
                    p.show(Page::Picks(0), window, cx);
                    p.activate(1, window, cx)
                })
                .unwrap();
            cx.run_until_parked();
            assert_eq!(now(cx), ("two".into(), "two-task".into()));
            assert!(panel.read_with(cx, |p, cx| p.can_send(cx)).unwrap());
        })
    }

    #[test]
    fn the_history_quoted_under_an_email_is_not_sent() {
        let mut blocks = crate::rich::from_text(vec!["Hello".into(), "Bye".into()]);
        let mut quoted = blocks[0].clone();
        quoted.quote = 1;
        blocks.push(quoted);
        assert_eq!(email_text(&blocks), "Hello\n\nBye");
    }
}
