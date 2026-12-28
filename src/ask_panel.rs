//! The panel on the right of the mail where the user asks about it, answered by the model
//! chosen in Settings › AI, whichever it is (`crate::ai::ask`).
//!
//! To find an email, only the sentence goes to the model: it comes back as a search, which
//! the list shows like any other. To answer a question, Nimbra runs the search and the
//! model reads what it found; each sentence of the answer is followed by the emails it comes
//! from, a click away. What was found and not read is always said. The panel is a view of
//! its own, so an answer coming in draws the panel alone.

use std::borrow::Cow;

use std::sync::Arc;
use std::time::{Duration, Instant};

use futures::StreamExt as _;
use futures::channel::mpsc;
use gpui::{Role, ScrollHandle, Task, WeakEntity};
use nimbra_core::listing::Row;
use nimbra_core::query::{Query, Term, What};

use super::reader_keys::{AsStop as _, Scope, StopNext, StopPrev};
use super::*;
use crate::ai::{
    StopOnDrop,
    ask::{self, Email, Given, Past, Plan},
    context::Thread,
    model::{AiError, Cancel, Ending, Request},
    settings as ai_settings,
};
use crate::text_tail::TextTail;
use settings_window::settings_ai;

const WIDTH: f32 = 380.;
/// The room on each side of what the panel holds.
const SIDE: f32 = 16.;
/// A line of the panel's text.
const LINE: f32 = 21.;
/// Across a face beside the panel's small text.
const FACE: f32 = 18.;
/// Across the icon of something to ask.
const GLYPH: f32 = 15.;
/// The most lines the field shows before it scrolls.
const FIELD_LINES: f32 = 6.;
/// The most searches for one question.
const SEARCHES: usize = 3;
/// The most of one conversation the model reads, in characters.
const EXCERPT: usize = 12_000;

/// How many conversations a search gives `settings`' model at once, and how many it may
/// read for one question when asked to read more. A model here has a short memory.
fn room(settings: &ai_settings::Settings) -> (usize, usize) {
    if settings.stays_local() {
        (4, 12)
    } else {
        (8, 32)
    }
}

/// The panel in the main window: whether it is open, and its slide.
#[derive(Default)]
pub(super) struct Ask {
    panel: Option<Entity<AskPanel>>,
    open: bool,
    toggled: Option<Instant>,
    slides: usize,
}

impl Nimbra {
    /// ⌥⌘J, the reader's sparkles and the command bar: opens the panel with its field ready
    /// to type in, or closes it. What was said stays until New conversation.
    pub(super) fn toggle_ask(&mut self, cx: &mut Context<Self>) {
        if !self.ask.open && !ai_settings::load().ready() {
            return self.open_settings_on(Some(settings_window::Tab::Ai), None, cx);
        }
        self.ask.open = !self.ask.open;
        self.ask.toggled = (!crate::system::reduces_motion()).then(Instant::now);
        self.ask.slides += 1;
        if self.ask.open {
            let t = self.theme();
            let (owner, space) = (cx.entity(), self.ask_space());
            let panel = self
                .ask
                .panel
                .get_or_insert_with(|| cx.new(|cx| AskPanel::new(&owner, space, &t, cx)));
            self.pending_focus = Some(panel.read(cx).prompt.read(cx).focus_handle(cx));
        } else {
            self.pending_focus = Some(self.focus.clone());
        }
        cx.notify();
    }

    /// The width the panel takes from the panes.
    pub(super) fn ask_room(&self) -> f32 {
        if self.ask.open { WIDTH } else { 0. }
    }

    /// The panel's place in the window's row, sliding as the list's does.
    pub(super) fn ask_slot(&self) -> Option<AnyElement> {
        const SLIDE: Duration =
            Duration::from_millis((sidebar::PANEL_SLIDE_SECONDS * 1000.) as u64);
        let panel = self.ask.panel.as_ref()?;
        let moving = self.ask.toggled.is_some_and(|at| at.elapsed() < SLIDE);
        if !self.ask.open && !moving {
            return None;
        }
        let slot = div().flex_none().h_full().overflow_hidden().child(
            div().w(dp(WIDTH)).h_full().child(
                panel
                    .clone()
                    .cached(gpui::StyleRefinement::default().size_full()),
            ),
        );
        if !moving {
            return Some(slot.w(dp(WIDTH)).into_any_element());
        }
        let (from, to) = if self.ask.open { (0., 1.) } else { (1., 0.) };
        Some(
            slot.with_animation(
                ("ask-width", self.ask.slides),
                Animation::new(SLIDE).with_easing(sidebar::panel_ease),
                move |slot, delta| slot.w(dp(WIDTH * (from + (to - from) * delta))),
            )
            .into_any_element(),
        )
    }

    /// The reader toolbar's way in, once writing help is set up.
    pub(super) fn ask_button(&self, t: &Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        ai_settings::load().ready().then(|| {
            icon_button(t, "sparkles")
                .id("ask")
                .accessibility_id("reader-ask")
                .press(t)
                .role(Role::Button)
                .aria_expanded(self.ask.open)
                .labelled_tip(
                    t.dark,
                    t!("shortcuts-action-ai-ask"),
                    crate::shortcuts::label("ai-ask"),
                )
                .when(self.ask.open, |d| d.bg(t.selected))
                .on_click(cx.listener(|this, _, _, cx| this.toggle_ask(cx)))
                .into_any_element()
        })
    }

    /// NIMBRA_SCREEN=ask (screenshots): the panel open, asked what NIMBRA_ASK holds.
    pub(super) fn show_sample_ask(&mut self, cx: &mut Context<Self>) {
        self.toggle_ask(cx);
        if let (Some(panel), Ok(question)) = (self.ask.panel.clone(), std::env::var("NIMBRA_ASK")) {
            cx.defer(move |cx| panel.update(cx, |panel, cx| panel.ask(question.into(), None, cx)));
        }
    }

    /// The conversation the reader shows, as the panel can read it.
    fn ask_open(&self) -> Option<Cow<'_, Mail>> {
        if self.in_empty_space()
            || self.list_fills()
            || self.reader_waits()
            || self.subscriptions.is_open()
        {
            return None;
        }
        self.open_mail()
            .filter(|mail| mail.loaded && !self.visible().is_empty())
    }

    /// The mail a question is answered from: every account of the Space shown.
    fn ask_place(&self) -> Place {
        if self.is_demo() {
            // What is still to be sent is listed with it, but no search finds that.
            let sent = |mail: &&Mail| !mail.id.as_deref().is_some_and(scheduled_row);
            return Place::Sample(self.mails.iter().filter(sent).cloned().collect());
        }
        Place::Accounts(
            self.settings
                .space_accounts()
                .filter_map(|account| {
                    Some((account.id.clone(), self.client_for(Some(&account.id))?))
                })
                .collect(),
        )
    }

    /// The accounts of the Space shown: whose mail a conversation is about.
    fn ask_space(&self) -> Vec<String> {
        let accounts = self.settings.space_accounts();
        accounts.map(|account| account.id.clone()).collect()
    }

    /// Lists what `search` finds, as if it had been typed in the search panel: in every
    /// account of the Space, with the panel's field still ready to type in.
    fn ask_find(&mut self, search: &str, back_to: gpui::FocusHandle, cx: &mut Context<Self>) {
        self.ask_search(search, None, cx);
        self.show_list(true, cx);
        self.pending_focus = Some(back_to);
    }

    fn ask_search(&mut self, search: &str, open: Option<Mail>, cx: &mut Context<Self>) {
        if self.several_accounts() {
            self.finder_scope = Some(finder::Scope::All);
        }
        // Not among the recent searches, which are kept: nothing asked here is.
        self.search_unkept(search, open, cx);
    }

    /// How many `search` found, once the list shows all it will for now. `None` while it is
    /// on its way, and when the list shows something else.
    fn ask_found(&self, search: &str) -> Option<(usize, bool)> {
        if self.mailbox.base() != View::Search || self.typed_query() != search {
            return None;
        }
        if self.is_demo() {
            return Some((self.visible().len(), true));
        }
        if self.fetching() || !matches!(self.status, Status::Ready) {
            return None;
        }
        self.search_total()
            .or_else(|| (!self.mails.is_empty()).then_some((self.mails.len(), false)))
            .or_else(|| (!self.next_pages.contains_key(&self.mailbox)).then_some((0, true)))
    }

    /// Opens an email an answer came from: in the list if it has it, else among what
    /// `search` finds, which is how it was found (an archived one is in no inbox).
    fn ask_show(&mut self, mail: &Mail, search: Option<&str>, cx: &mut Context<Self>) {
        if self.compose.is_none() {
            self.leave_subscriptions();
        }
        // The sample's have no id to be opened by.
        let listed = |i: &usize| mail.id.is_none() && self.ask_same(&self.mails[*i], mail);
        if let Some(at) = self.visible().into_iter().find(listed) {
            self.open(at);
            self.open_selected(cx);
            return self.show_list(false, cx);
        }
        // Beside a message being written, not in its place.
        if self.compose.is_some() {
            return self.open_mail_window(mail.clone(), cx);
        }
        let account = self.account_of(mail).to_string();
        if let Some(id) = &mail.id
            && self.open_listed(&account, id, cx)
        {
            return;
        }
        match search {
            Some(search) => {
                self.ask_search(search, Some(mail.clone()), cx);
                self.show_list(false, cx);
            }
            None => self.open_mail_window(mail.clone(), cx),
        }
    }

    /// The conversation the reader shows, to know it again.
    fn ask_open_key(&self) -> Option<ThreadKey> {
        self.ask_open().map(|mail| self.thread_key(&mail))
    }

    /// Whether two rows are the same conversation, whichever message lists it.
    fn ask_same(&self, one: &Mail, other: &Mail) -> bool {
        let id = |mail: &Mail| {
            let key = message_window::key_of(mail);
            mail::thread_of_row(&key).to_string()
        };
        self.account_of(one) == self.account_of(other) && id(one) == id(other)
    }

    /// Whether the reader shows `mail`; `None` while it shows nothing yet.
    fn ask_shows(&self, mail: &Mail) -> Option<bool> {
        self.ask_open().map(|open| self.ask_same(&open, mail))
    }

    /// Opens a reply to the conversation shown, with writing help on it. Not over a message
    /// being written.
    fn ask_reply(&mut self, intent: String, cx: &mut Context<Self>) -> bool {
        if self.compose.is_some() || self.ask_open().is_none() {
            return false;
        }
        self.open_compose(ComposeKind::Reply, cx);
        self.start_review(crate::ai::actions::Action::Reply { intent }, cx);
        self.compose.is_some()
    }
}

/// Where the emails that answer a question are looked for.
enum Place {
    Accounts(Vec<(String, Arc<mail::Client>)>),
    Sample(Vec<Mail>),
}

/// What the work on a question reports, in order.
enum Said {
    /// The list is to show this search; the work ends there.
    Find(String),
    /// A reply is to be opened, saying this; the work ends there.
    Reply(String),
    /// The same, to this email: it is opened first.
    ReplyTo(Mail, String),
    Step(Step),
    /// The emails handed over, with those that are not.
    Read(Mails),
    /// The answer so far, whole.
    Text(String),
    Over(Result<Ending, AiError>),
}

#[derive(Clone, Debug, PartialEq)]
enum Step {
    Searched(SharedString),
    Read(SharedString),
}

/// What the searches for a question found: the emails the model reads, as the answer's ids
/// count them, and those it doesn't.
#[derive(Clone, Default)]
struct Mails {
    read: Vec<Mail>,
    /// Encrypted, so kept from a company.
    sealed: Vec<Mail>,
    /// For want of room, newest first.
    left: Vec<Mail>,
    /// More were found than were listed.
    more: bool,
}

impl Mails {
    fn count(&self) -> usize {
        self.read.len() + self.sealed.len() + self.left.len()
    }

    /// How many were found and whether there are more than that, when some are left.
    fn found(&self) -> Option<(usize, bool)> {
        (self.more || !self.left.is_empty()).then(|| (self.count(), self.more))
    }

    /// Whether `mail` was read or kept from the model already. The sample's have no id.
    fn has(&self, mail: &Mail) -> bool {
        let same = |known: &&Mail| {
            known.account == mail.account
                && match (&known.id, &mail.id) {
                    (None, None) => {
                        known.subject == mail.subject && known.timestamp_ms == mail.timestamp_ms
                    }
                    (one, other) => one == other,
                }
        };
        self.read
            .iter()
            .chain(&self.sealed)
            .any(|known| same(&known))
    }
}

/// What is known of a question before the model is asked, from what was pressed for it.
#[derive(Clone, Default)]
struct Start {
    /// A suggestion's, or a search made wider.
    plan: Option<Plan>,
    /// The question itself, when what is shown is a button's words ("Read 7 more").
    question: Option<String>,
    /// What was found for it already, to read more of.
    mails: Option<Mails>,
}

impl From<Option<Plan>> for Start {
    fn from(plan: Option<Plan>) -> Self {
        Self {
            plan,
            ..Self::default()
        }
    }
}

/// A question to work on, with all it needs off the main thread.
struct Work {
    question: String,
    past: Vec<Past>,
    start: Start,
    open: Option<Mail>,
    place: Place,
    settings: ai_settings::Settings,
    /// What was answered before came from encrypted mail.
    sealed: bool,
    cancel: Cancel,
    say: mpsc::UnboundedSender<Said>,
}

impl Work {
    fn say(&self, said: Said) {
        let _ = self.say.unbounded_send(said);
    }

    fn step(&self, step: Step) {
        self.say(Said::Step(step));
    }

    /// Blocking (network).
    fn run(mut self) {
        let started = Instant::now();
        let ended = self.work();
        log::info!(
            "ai: question with {} in {} ms: {}",
            self.settings.provider.id(),
            started.elapsed().as_millis(),
            ended.as_ref().err().map_or("done", |e| e.message_key())
        );
        if let Some(over) = ended.transpose() {
            self.say(Said::Over(over));
        }
    }

    /// `None` when the window does the rest (`Said::Find`, `Said::Reply`, `Said::ReplyTo`).
    fn work(&mut self) -> Result<Option<Ending>, AiError> {
        let plan = match self.start.plan.take() {
            // To find, whatever the model makes of it: it was offered as a search.
            Some(Plan::Find(search)) if search.is_empty() => match self.planned()? {
                Plan::Find(search) | Plan::Answer(search) => Plan::Find(search),
                _ => return Err(AiError::BadAnswer),
            },
            Some(plan) => plan,
            None => self.planned()?,
        };
        let search = match plan {
            Plan::Find(search) => {
                self.say(Said::Find(readable(&search)?));
                return Ok(None);
            }
            Plan::Reply(intent) => {
                self.say(Said::Reply(intent));
                return Ok(None);
            }
            Plan::ReplyTo { search, say } => {
                let search = readable(&search)?;
                self.step(Step::Searched(search.clone().into()));
                let (left, _) = self.list(&search, room(&self.settings).0)?;
                let mut mails = Mails {
                    left,
                    ..Mails::default()
                };
                self.read(&mut mails, 1)?;
                mails.left.clear();
                let to = mails.read.first().cloned();
                self.say(Said::Read(mails));
                self.say(match to {
                    Some(mail) => Said::ReplyTo(mail, say),
                    None => Said::Find(search),
                });
                return Ok(None);
            }
            Plan::Open => {
                let mails = Mails {
                    read: vec![self.open.take().ok_or(AiError::BadAnswer)?],
                    ..Mails::default()
                };
                return self.answered(mails, Vec::new(), None).map(Some);
            }
            Plan::Answer(search) => readable(&search)?,
        };
        let Some(mut mails) = self.start.mails.take() else {
            return self
                .answered(Mails::default(), Vec::new(), Some(search))
                .map(Some);
        };
        // More of what was found for it.
        self.read(&mut mails, room(&self.settings).1)?;
        self.answered(mails, vec![search], None).map(Some)
    }

    fn planned(&self) -> Result<Plan, AiError> {
        let open = self.open.is_some();
        let request = ask::plan_request(
            &self.question,
            &self.past,
            &today(),
            open,
            self.settings.answer_limit(),
        );
        let (answer, _) = self.asked(&request, |_| {})?;
        ask::read_plan(&answer, open).ok_or(AiError::BadAnswer)
    }

    fn asked(
        &self,
        request: &Request,
        mut on_text: impl FnMut(&str),
    ) -> Result<(String, Ending), AiError> {
        if self.cancel.is_cancelled() {
            return Err(AiError::Cancelled);
        }
        // Reads the key, which can wait on the system's own question.
        let model = self.settings.model()?;
        if self.cancel.is_cancelled() {
            return Err(AiError::Cancelled);
        }
        let mut answer = String::new();
        let ending = model.run(request, &self.cancel, &mut |text| {
            answer.push_str(text);
            on_text(&answer);
        })?;
        Ok((answer, ending))
    }

    /// Answers from `mails`, which `searches` found, and from what `search` finds, looking
    /// again when the model asks.
    fn answered(
        &self,
        mut mails: Mails,
        mut searches: Vec<String>,
        mut search: Option<String>,
    ) -> Result<Ending, AiError> {
        let looks = search.is_some() || !searches.is_empty();
        loop {
            if let Some(search) = search.take() {
                self.step(Step::Searched(search.clone().into()));
                self.gather(&search, &mut mails)?;
                searches.push(search);
            }
            let each = (self.settings.budget() / mails.read.len().max(1)).min(EXCERPT);
            let emails: Vec<Email> = mails
                .read
                .iter()
                .map(|mail| {
                    let thread = Thread::from_row(mail);
                    let (text, _) = thread.render(each);
                    Email {
                        subject: thread.subject,
                        text,
                    }
                })
                .collect();
            self.say(Said::Read(mails.clone()));
            let kept = self.kept_from_searches(&mails.read);
            let again = looks && searches.len() < SEARCHES && !kept;
            let given = Given {
                emails: &emails,
                searches: &searches,
                found: mails.found(),
                may_search: again,
                // What is asked next is searched for too.
                may_offer: !kept,
            };
            let request = ask::answer_request(
                &self.question,
                &self.past,
                given,
                &today(),
                self.settings.answer_limit(),
            );
            let (answer, ending) = self.asked(&request, |so_far| {
                if ask::is_answer(so_far) {
                    self.say(Said::Text(so_far.to_string()));
                }
            })?;
            match ask::another_search(&answer) {
                Some(other) if again => {
                    let other = readable(&other)?;
                    // The same again would find the same.
                    if searches.contains(&other) {
                        return Err(AiError::BadAnswer);
                    }
                    search = Some(other);
                }
                None if ask::is_answer(ask::offered(&answer).0) => return Ok(ending),
                _ => return Err(AiError::BadAnswer),
            }
        }
    }

    /// Whether the model read encrypted mail. The words of a search go to the mail's servers,
    /// so it makes none after that.
    fn kept_from_searches(&self, mails: &[Mail]) -> bool {
        self.sealed || mails.iter().any(sealed)
    }

    /// The newest conversations `search` finds, `most` at most, and whether there are more.
    /// Fails when no account could be asked.
    fn list(&self, search: &str, most: usize) -> Result<(Vec<Mail>, bool), AiError> {
        let mut found: Vec<Mail> = Vec::new();
        let mut more = false;
        match &self.place {
            Place::Sample(all) => found.extend(
                all.iter()
                    .filter(|mail| finder::sample_found(mail, search))
                    .cloned(),
            ),
            Place::Accounts(accounts) => {
                let listed: Vec<Option<(Vec<Mail>, bool)>> = std::thread::scope(|scope| {
                    let asked: Vec<_> = accounts
                        .iter()
                        .map(|(account, client)| {
                            scope.spawn(move || {
                                let (threads, next) = client
                                    .threads_page(mail::View::Search, Some(search), most, None)
                                    .ok()?;
                                let row = |thread| Row {
                                    account: Some(account.clone()),
                                    ..Row::listed(thread, mail::View::Search)
                                };
                                let rows = threads.into_iter().map(row).map(Mail::from);
                                Some((rows.collect(), next.is_some()))
                            })
                        })
                        .collect();
                    asked
                        .into_iter()
                        .map(|asked| asked.join().ok().flatten())
                        .collect()
                });
                if listed.iter().all(Option::is_none) {
                    return Err(AiError::Unreachable);
                }
                // An account that could not be asked may have some too.
                more = listed
                    .iter()
                    .any(|one| one.as_ref().is_none_or(|(_, more)| *more));
                found.extend(listed.into_iter().flatten().flat_map(|(rows, _)| rows));
            }
        }
        found.sort_by_key(|mail| std::cmp::Reverse(mail.timestamp_ms));
        more |= found.len() > most;
        found.truncate(most);
        Ok((found, more))
    }

    /// Adds the newest conversations `search` finds to `mails`, read, as many as go to the
    /// model at once. The others it found are what is left.
    fn gather(&self, search: &str, mails: &mut Mails) -> Result<(), AiError> {
        let (at_once, most) = room(&self.settings);
        (mails.left, mails.more) = self.list(search, most)?;
        self.read(mails, mails.read.len() + at_once)
    }

    /// Reads what is left of `mails`, newest first, until `most` are read.
    fn read(&self, mails: &mut Mails, most: usize) -> Result<(), AiError> {
        let mut left = Vec::new();
        for mut mail in std::mem::take(&mut mails.left) {
            if self.cancel.is_cancelled() {
                return Err(AiError::Cancelled);
            }
            if mails.has(&mail) {
                continue;
            }
            if mails.read.len() >= most {
                left.push(mail);
                continue;
            }
            if let Place::Accounts(accounts) = &self.place {
                let client = accounts
                    .iter()
                    .find(|(account, _)| Some(account) == mail.account.as_ref())
                    .map(|(_, client)| client);
                let read = client.zip(mail.id.as_ref()).map(|(c, id)| c.thread(id));
                // One gone or refused since the search: the others can still answer.
                let Some(Ok(messages)) = read else {
                    left.push(mail);
                    continue;
                };
                mail.fill(messages);
            }
            if sealed(&mail) && !self.settings.stays_local() {
                mails.sealed.push(mail);
                continue;
            }
            self.step(Step::Read(mail.shown_subject()));
            mails.read.push(mail);
        }
        mails.left = left;
        Ok(())
    }
}

/// Whether a message of `mail` was encrypted: meant to be read by nobody else, so no
/// company gets it unless it is the email asked about.
fn sealed(mail: &Mail) -> bool {
    let messages = mail.messages();
    let headers = messages.iter().map(|message| &message.header);
    headers
        .chain([&mail.header])
        .any(|header| !header.security.encryption.is_none())
}

/// `search` as every account reads it.
fn readable(search: &str) -> Result<String, AiError> {
    finder::read_query(&people(search))
        .map(|query| query.to_string())
        .ok_or(AiError::BadAnswer)
}

/// The Inbox's last seven days: on a Monday, a model told "this week" looks at that day.
fn last_days() -> String {
    let first = chrono::Local::now().date_naive() - chrono::Days::new(6);
    format!("in:inbox after:{first}")
}

/// `search` with each `with:` a name as from or to it: `with:` itself takes an address only,
/// and a question names people.
fn people(search: &str) -> String {
    let mut quoted = false;
    let words = search.split(|c: char| {
        quoted ^= c == '"';
        c.is_whitespace() && !quoted
    });
    let words = words.map(|word| {
        let bare = word.strip_prefix('-');
        let Some(who) = bare.unwrap_or(word).strip_prefix("with:") else {
            return word.to_string();
        };
        if who.contains('@') {
            word.to_string()
        } else if bare.is_some() {
            format!("-from:{who} -to:{who}")
        } else {
            format!("from:{who} OR to:{who}")
        }
    });
    words.collect::<Vec<_>>().join(" ")
}

fn today() -> String {
    chrono::Local::now().format("%A %Y-%m-%d").to_string()
}

/// What a search looks for, in words: "from Orange, “invoice”, since Sep 22, 2026".
fn describe(search: &str) -> String {
    let Some(query) = finder::read_query(search) else {
        return search.to_string();
    };
    let today = nimbra_core::query::today();
    let day = |when: &nimbra_core::query::When| {
        when.day(today)
            .map(|day| crate::when::day(day, crate::when::DAY_MONTH_YEAR))
            .unwrap_or_default()
    };
    let term = |term: &Term| {
        let words = match &term.what {
            What::Text(word) => t!("ask-with-word", word = word.as_str()),
            What::From(who) => t!("ask-with-from", who = who.as_str()),
            What::To(who) => t!("ask-with-to", who = who.as_str()),
            What::With(who) => t!("ask-with-person", who = who.as_str()),
            What::Subject(word) => t!("ask-with-subject", word = word.as_str()),
            What::Attachment => t!("ask-with-attachment"),
            What::Before(when) => t!("ask-with-before", day = day(when)),
            What::Since(when) => t!("ask-with-since", day = day(when)),
            _ => return one_term(term),
        };
        if term.not {
            t!("ask-with-not", what = words.as_ref()).to_string()
        } else {
            words.to_string()
        }
    };
    let either = format!(" {} ", t!("ask-with-or"));
    let group = |terms: &[Term]| {
        let mut said: Vec<String> = Vec::new();
        let mut rest = terms;
        while let [first, after @ ..] = rest {
            // From or to someone (`people`): with them.
            if let (What::From(from), Some(What::To(to))) =
                (&first.what, after.first().map(|t| &t.what))
                && from == to
                && !first.not
                && !after[0].not
            {
                said.push(t!("ask-with-person", who = from.as_str()).to_string());
                rest = &after[1..];
                continue;
            }
            said.push(term(first));
            rest = after;
        }
        said.join(&either)
    };
    let groups = query.groups.iter().map(|g| group(&g.0));
    groups.collect::<Vec<_>>().join(", ")
}

/// A search word as it is typed.
fn one_term(term: &Term) -> String {
    Query {
        groups: vec![nimbra_core::query::Group(vec![term.clone()])],
    }
    .to_string()
}

/// The searches to offer beside `search`, each looking for less: at any date, then without
/// its plain words. Made here, with nothing asked of the model.
fn wider(search: &str) -> Vec<(&'static str, String)> {
    let Some(query) = finder::read_query(search) else {
        return Vec::new();
    };
    let without = |out: fn(&What) -> bool| {
        let kept: Vec<_> = query
            .groups
            .iter()
            .filter(|group| !group.0.iter().any(|term| out(&term.what)))
            .cloned()
            .collect();
        (!kept.is_empty() && kept.len() < query.groups.len())
            .then(|| Query { groups: kept }.to_string())
    };
    [
        (
            "ask-wider-dates",
            without(|what| matches!(what, What::Before(_) | What::Since(_))),
        ),
        (
            "ask-wider-words",
            without(|what| matches!(what, What::Text(_) | What::Subject(_))),
        ),
    ]
    .into_iter()
    .filter_map(|(key, search)| Some((key, search?)))
    .collect()
}

/// What still has to be done before the first question.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Missing {
    /// No model that can answer (Settings › AI).
    Model,
    /// The user hasn't said yes to their questions and mail going to this company.
    Consent(String),
}

fn missing(settings: &ai_settings::Settings) -> Option<Missing> {
    if !settings.ready() {
        return Some(Missing::Model);
    }
    settings
        .needs_ask_notice()
        .then(|| Missing::Consent(settings_ai::where_to(settings)))
}

/// Who gets what is asked: `None` for a model on this computer.
fn company(settings: &ai_settings::Settings) -> Option<String> {
    (!settings.stays_local()).then(|| settings_ai::where_to(settings))
}

enum TurnState {
    /// Stopped when it goes, whatever ends it.
    Working {
        _stop: StopOnDrop,
    },
    /// The list shows the search, and how many it found once it is known.
    Found(Option<(usize, bool)>),
    /// The email to reply to is on its way to the reader, over the one that was there.
    Opening {
        mail: Box<Mail>,
        over: Option<ThreadKey>,
        intent: String,
    },
    /// The reply is open, or could not be over a message being written.
    Replying(bool),
    Done(Ending),
    Stopped,
    Failed(AiError),
}

/// A thing the answer says, and the emails it comes from (places in `Turn::read`).
#[derive(Debug, Default, PartialEq)]
struct Statement {
    said: ai_ui::Paragraph,
    from: Vec<usize>,
}

/// The answer's paragraphs, each with the emails it names out of the `emails` read. One
/// that names the email the paragraph above it does leaves it there: it shows once.
fn statements(answer: &str, emails: usize) -> Vec<Statement> {
    let mut all: Vec<Statement> = Vec::new();
    let mut above: Vec<usize> = Vec::new();
    for line in answer.lines() {
        let (text, named) = ask::cited(line, emails);
        let from = named.iter().copied().filter(|at| !above.contains(at));
        let from: Vec<usize> = from.collect();
        if !named.is_empty() {
            above = named;
        }
        // Nothing but its emails: they are the paragraph's before it. A point still to be
        // written has nothing yet.
        if matches!(text.as_str(), "" | "-" | "*" | "•") {
            if let Some(last) = all.last_mut() {
                last.from.extend(from);
            }
            continue;
        }
        all.push(Statement {
            said: ai_ui::summary_line(&text),
            from,
        });
    }
    all
}

/// A question and its answer.
struct Turn {
    /// As it is shown.
    question: SharedString,
    /// What it started from, for Try again.
    start: Start,
    steps: Vec<Step>,
    unfolded: bool,
    /// The last one run.
    search: Option<String>,
    mails: Mails,
    /// `mails` were handed over: what is waited for is the answer.
    handed: bool,
    /// The answer as it is copied and followed up on, without its emails' ids.
    answer: String,
    statements: Vec<Statement>,
    /// Questions the model offers to ask next.
    offers: Vec<String>,
    /// Who it was asked of (`company`).
    company: Option<String>,
    /// The conversation that was open.
    open: Option<ThreadKey>,
    state: TurnState,
}

impl Turn {
    fn new(question: SharedString, start: Start, state: TurnState) -> Self {
        Self {
            question,
            start,
            steps: Vec::new(),
            unfolded: false,
            search: None,
            mails: Mails::default(),
            handed: false,
            answer: String::new(),
            statements: Vec::new(),
            offers: Vec::new(),
            company: None,
            open: None,
            state,
        }
    }

    fn working(&self) -> bool {
        matches!(
            self.state,
            TurnState::Working { .. } | TurnState::Opening { .. }
        )
    }

    /// What was asked, whatever button asked it.
    fn asked(&self) -> String {
        let asked = self.start.question.clone();
        asked.unwrap_or_else(|| self.question.to_string())
    }

    fn past(&self) -> Past {
        Past {
            question: self.asked(),
            search: self.search.clone(),
            answer: self.answer.clone(),
        }
    }

    fn hear(&mut self, said: Said) {
        if !self.working() {
            return;
        }
        match said {
            Said::Find(search) => {
                self.search = Some(search);
                self.state = TurnState::Found(None);
            }
            Said::Reply(_) | Said::ReplyTo(..) => {}
            Said::Step(step) => {
                if let Step::Searched(search) = &step {
                    self.search = Some(search.to_string());
                }
                self.steps.push(step);
                self.handed = false;
            }
            Said::Read(mails) => {
                self.handed = !mails.read.is_empty();
                self.mails = mails;
            }
            Said::Text(text) => {
                let (text, offers) = ask::offered(&text);
                let read = self.mails.read.len();
                self.answer = ask::cited(text, read).0;
                self.statements = statements(text, read);
                self.offers = offers;
            }
            Said::Over(Ok(ending)) => self.state = TurnState::Done(ending),
            Said::Over(Err(why)) => self.state = TurnState::Failed(why),
        }
    }
}

pub(super) struct AskPanel {
    nimbra: WeakEntity<Nimbra>,
    prompt: Entity<TextInput>,
    turns: Vec<Turn>,
    hearing: Option<Task<()>>,
    scroll: ScrollHandle,
    /// The field's, once the question is longer than it shows.
    typed: ScrollHandle,
    /// What Tab goes through, from the field and back to it.
    stops: Scope,
    missing: Option<Missing>,
    /// The Space `turns` is about (`Nimbra::ask_space`), and the other Spaces' own.
    space: Vec<String>,
    others: HashMap<Vec<String>, Vec<Turn>>,
    copied: Option<usize>,
    _watch: gpui::Subscription,
    _typing: gpui::Subscription,
}

impl AskPanel {
    fn new(nimbra: &Entity<Nimbra>, space: Vec<String>, t: &Theme, cx: &mut Context<Self>) -> Self {
        let prompt = cx.new(|cx| {
            let mut input = TextInput::new(cx, &t!("ask-placeholder"), t.faint, t.violet);
            input.multiline();
            input.return_submits();
            input
        });
        let typing = cx.subscribe(
            &prompt,
            |this, prompt, event: &InputEvent, cx| match event {
                InputEvent::Enter => this.ask_typed(cx),
                InputEvent::Changed => {
                    let prompt = prompt.read(cx);
                    if prompt.cursor() == prompt.text().len() {
                        this.typed.scroll_to_bottom();
                    }
                    cx.notify();
                }
                _ => {}
            },
        );
        let watch = cx.observe(nimbra, |this, nimbra, cx| {
            this.missing = missing(&ai_settings::load());
            this.follow_space(nimbra.read(cx).ask_space(), cx);
            this.count(nimbra.read(cx));
            this.reply_once_open(cx);
            cx.notify();
        });
        Self {
            nimbra: nimbra.downgrade(),
            prompt,
            turns: Vec::new(),
            hearing: None,
            scroll: ScrollHandle::new(),
            typed: ScrollHandle::new(),
            stops: Scope::default(),
            missing: missing(&ai_settings::load()),
            space,
            others: HashMap::new(),
            copied: None,
            _watch: watch,
            _typing: typing,
        }
    }

    /// How many the last search found, as the list comes to know it.
    fn count(&mut self, nimbra: &Nimbra) {
        if let Some(Turn {
            search: Some(search),
            state: TurnState::Found(count),
            ..
        }) = self.turns.last_mut()
            && let Some(found) = nimbra.ask_found(search)
        {
            *count = Some(found);
        }
    }

    fn answering(&self) -> bool {
        self.turns.last().is_some_and(Turn::working)
    }

    fn ask_typed(&mut self, cx: &mut Context<Self>) {
        let question = self.prompt.read(cx).text().trim().to_string();
        self.missing = missing(&ai_settings::load());
        if question.is_empty() || self.answering() || self.missing.is_some() {
            return cx.notify();
        }
        self.prompt
            .update(cx, |prompt, cx| prompt.set(String::new(), 0, cx));
        self.ask(question.into(), None, cx);
    }

    fn ask(&mut self, question: SharedString, start: impl Into<Start>, cx: &mut Context<Self>) {
        // The settings it goes with are those agreed to, whatever changed since the last draw.
        let settings = ai_settings::load();
        self.missing = missing(&settings);
        if self.answering() || self.missing.is_some() {
            return cx.notify();
        }
        let Ok((open, key, place, space)) = self.nimbra.read_with(cx, |nimbra, _| {
            (
                nimbra.ask_open().map(Cow::into_owned),
                nimbra.ask_open_key(),
                nimbra.ask_place(),
                nimbra.ask_space(),
            )
        }) else {
            return;
        };
        self.follow_space(space, cx);
        let cancel = Cancel::new();
        let (say, mut said) = mpsc::unbounded();
        let company = company(&settings);
        let state = TurnState::Working {
            _stop: StopOnDrop(cancel.clone()),
        };
        let mut turn = Turn {
            company: company.clone(),
            open: key,
            ..Turn::new(question, start.into(), state)
        };
        let work = Work {
            question: turn.asked(),
            past: self.past(company.as_deref()).map(Turn::past).collect(),
            sealed: self
                .past(company.as_deref())
                .any(|turn| turn.mails.read.iter().any(sealed)),
            start: turn.start.clone(),
            open,
            place,
            settings,
            cancel: cancel.clone(),
            say,
        };
        let spawned = std::thread::Builder::new()
            .name("nimbra-ask".into())
            .spawn(move || work.run());
        if spawned.is_err() {
            turn.state = TurnState::Failed(AiError::Provider);
        }
        self.push(turn, cx);
        self.hearing = Some(cx.spawn(async move |this, cx| {
            while let Some(said) = said.next().await {
                if this.update(cx, |this, cx| this.hear(said, cx)).is_err() {
                    break;
                }
            }
        }));
    }

    /// Adds a question, which goes to the top and stays there: its answer is read from its
    /// start.
    fn push(&mut self, turn: Turn, cx: &mut Context<Self>) {
        self.turns.push(turn);
        self.scroll.scroll_to_top_of_item(self.turns.len() - 1);
        self.prompt_for_turns(cx);
    }

    /// Opens `mail`, then a reply to it saying `intent`: the last question's answer.
    fn reply_to(&mut self, mail: Mail, intent: String, cx: &mut Context<Self>) {
        let search = self.search_for(&mail);
        let state = self.nimbra.update(cx, |nimbra, cx| {
            // Never over a message being written.
            if nimbra.compose.is_some() {
                return TurnState::Replying(false);
            }
            let over = nimbra.ask_open_key();
            if nimbra.ask_shows(&mail) != Some(true) {
                nimbra.ask_show(&mail, search.as_deref(), cx);
            }
            TurnState::Opening {
                mail: Box::new(mail),
                over,
                intent,
            }
        });
        if let (Some(turn), Ok(state)) = (self.turns.last_mut(), state) {
            turn.state = state;
        }
        self.reply_once_open(cx);
        cx.notify();
    }

    /// The reply `reply_to` is after, once the reader shows its email. Not if the user has
    /// opened another one since.
    fn reply_once_open(&mut self, cx: &mut Context<Self>) {
        let Some(turn) = self.turns.last_mut() else {
            return;
        };
        let TurnState::Opening { mail, over, intent } = &turn.state else {
            return;
        };
        let state = self.nimbra.update(cx, |nimbra, cx| {
            Some(match nimbra.ask_shows(mail)? {
                true => TurnState::Replying(nimbra.ask_reply(intent.clone(), cx)),
                false if nimbra.ask_open_key() == *over => return None,
                false => TurnState::Stopped,
            })
        });
        if let Ok(Some(state)) = state {
            turn.state = state;
        }
    }

    /// What was said before, for a model of `company`'s: only what was asked of it already.
    /// All of it for a model on this computer (`None`).
    fn past(&self, company: Option<&str>) -> impl Iterator<Item = &Turn> {
        let known = move |turn: &&Turn| company.is_none() || turn.company.as_deref() == company;
        self.turns.iter().filter(known)
    }

    /// Each Space has its own conversation, as it has its own mail: what was asked in one is
    /// neither shown nor sent in another.
    fn follow_space(&mut self, space: Vec<String>, cx: &mut Context<Self>) {
        if space == self.space {
            return;
        }
        self.stop(cx);
        let turns = std::mem::take(&mut self.turns);
        let before = std::mem::replace(&mut self.space, space);
        self.others.insert(before, turns);
        self.turns = self.others.remove(&self.space).unwrap_or_default();
        self.prompt_for_turns(cx);
    }

    fn prompt_for_turns(&self, cx: &mut Context<Self>) {
        let words = if self.turns.is_empty() {
            t!("ask-placeholder")
        } else {
            t!("ask-placeholder-next")
        };
        self.prompt
            .update(cx, |prompt, cx| prompt.set_placeholder(&words, cx));
        cx.notify();
    }

    fn hear(&mut self, said: Said, cx: &mut Context<Self>) {
        let Some(turn) = self.turns.last_mut().filter(|turn| turn.working()) else {
            return;
        };
        match &said {
            Said::Find(search) => {
                let (search, focus) = (search.clone(), self.prompt.read(cx).focus_handle(cx));
                self.nimbra
                    .update(cx, |nimbra, cx| nimbra.ask_find(&search, focus, cx))
                    .ok();
            }
            Said::Reply(intent) => {
                // For the email that was open then, and whoever was asked: not another one
                // opened since, nor another company.
                let (intent, open) = (intent.clone(), turn.open.clone());
                let same = turn.company == company(&ai_settings::load());
                let opened = self.nimbra.update(cx, |nimbra, cx| {
                    (same && nimbra.ask_open_key() == open).then(|| nimbra.ask_reply(intent, cx))
                });
                turn.state = match opened.ok().flatten() {
                    Some(opened) => TurnState::Replying(opened),
                    None => TurnState::Stopped,
                };
            }
            // Of whoever was asked, as above: its text goes to them.
            Said::ReplyTo(..) if turn.company != company(&ai_settings::load()) => {
                turn.state = TurnState::Stopped;
            }
            Said::ReplyTo(mail, intent) => {
                return self.reply_to(mail.clone(), intent.clone(), cx);
            }
            _ => {}
        }
        turn.hear(said);
        cx.notify();
    }

    fn stop(&mut self, cx: &mut Context<Self>) {
        if let Some(turn) = self.turns.last_mut().filter(|turn| turn.working()) {
            turn.state = TurnState::Stopped;
            self.hearing = None;
            cx.notify();
        }
    }

    /// The last question once more.
    fn again(&mut self, cx: &mut Context<Self>) {
        if let Some(turn) = self.turns.pop() {
            self.ask(turn.question, turn.start, cx);
        }
    }

    fn start_over(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.hearing = None;
        self.turns.clear();
        self.prompt_for_turns(cx);
        self.type_in(window, cx);
    }

    /// Gives the field the keys.
    fn type_in(&self, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.prompt.read(cx).focus_handle(cx), cx);
    }

    /// Tab (Shift-Tab) from the field into what the panel shows, and from there on, back to
    /// the field past either end.
    fn step(&self, forward: bool, window: &mut Window, cx: &mut Context<Self>) {
        let typing = self.prompt.read(cx).focus_handle(cx).is_focused(window);
        let moved = if typing {
            self.stops.enter(forward, window, cx)
        } else {
            self.stops.step(forward, window, cx)
        };
        if !moved {
            self.type_in(window, cx);
        }
    }

    fn allow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.type_in(window, cx);
        // Yes to the company named, not to one picked in Settings since.
        let named = std::mem::replace(&mut self.missing, missing(&ai_settings::load()));
        if self.missing != named {
            return cx.notify();
        }
        ai_settings::change(|settings| settings.accept_ask_notice());
        self.missing = missing(&ai_settings::load());
        // What was typed while it asked goes now.
        self.ask_typed(cx);
        cx.notify();
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        self.nimbra
            .update(cx, |nimbra, cx| nimbra.toggle_ask(cx))
            .ok();
    }

    fn open_settings(&mut self, cx: &mut Context<Self>) {
        self.nimbra
            .update(cx, |nimbra, cx| {
                nimbra.open_settings_on(Some(settings_window::Tab::Ai), None, cx)
            })
            .ok();
    }

    fn copy(&mut self, turn: usize, cx: &mut Context<Self>) {
        let Some(answer) = self.turns.get(turn).map(|turn| &turn.answer) else {
            return;
        };
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(answer.replace("**", "")));
        self.copied = Some(turn);
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(2)).await;
            this.update(cx, |this, cx| {
                this.copied = None;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn header(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let settings = ai_settings::load();
        reading::toolbar(t)
            .pl(dp(SIDE))
            .gap(dp(8.))
            .child(icon("sparkles", 16., t.mint))
            .child(
                div()
                    .id("ask-title")
                    .role(Role::Heading)
                    .aria_level(2)
                    .aria_label(t!("ask-title"))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(t!("ask-title")),
            )
            .child(
                meta(SharedString::from(ai_ui::source(&settings)), t.text3)
                    .flex_1()
                    .min_w(dp(0.))
                    .truncate(),
            )
            .when(!self.turns.is_empty(), |d| {
                d.child(
                    icon_button(t, "plus")
                        .id("ask-new")
                        .press(t)
                        .role(Role::Button)
                        .labelled_tip(t.dark, t!("ask-new"), "")
                        .reader_stop(Some(self.stops.stop("ask-new", cx).fixed()), 8., t.focus)
                        .on_click(cx.listener(|this, _, window, cx| this.start_over(window, cx))),
                )
            })
            .child(
                icon_button(t, "x")
                    .id("ask-close")
                    .press(t)
                    .role(Role::Button)
                    .labelled_tip(
                        t.dark,
                        t!("ai-card-close"),
                        crate::shortcuts::label("ai-ask"),
                    )
                    .reader_stop(Some(self.stops.stop("ask-close", cx).fixed()), 8., t.focus)
                    .on_click(cx.listener(|this, _, _, cx| this.close(cx))),
            )
            .into_any_element()
    }

    /// Something to ask with a click: its words, and what is planned for it already.
    fn suggestion(
        &self,
        t: &Theme,
        key: &'static str,
        glyph: &'static str,
        plan: Option<Plan>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let words = crate::i18n::lookup(key, None);
        let hover = t.hover;
        div()
            .id(key)
            .a11y_button(words.clone())
            .flex()
            .items_center()
            .gap(dp(10.))
            .mx(dp(-8.))
            .px(dp(8.))
            .py(dp(6.))
            .rounded(dp(8.))
            .cursor_pointer()
            .hover(move |s| s.bg(hover))
            .press_soft()
            .reader_stop(Some(self.stops.stop(key, cx)), 8., t.focus)
            .child(icon(glyph, GLYPH, t.text3))
            .child(div().flex_1().min_w(dp(0.)).child(words.clone()))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.type_in(window, cx);
                this.ask(words.clone(), plan.clone(), cx)
            }))
            .into_any_element()
    }

    /// Before the first question, right over the field: a few to start from, about the
    /// email that is open and about all the mail.
    fn suggestions(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let open = self
            .nimbra
            .read_with(cx, |nimbra, _| {
                let mail = nimbra.ask_open()?;
                let face = nimbra.sender_avatar(&mail, false, FACE);
                Some((mail.shown_subject(), face))
            })
            .ok()
            .flatten();
        let reply = Plan::Reply(String::new());
        let mut groups = Vec::new();
        if let Some((subject, face)) = open {
            groups.push((
                t!("ask-about-open", subject = subject.as_ref()),
                Some(face),
                [
                    ("ask-suggest-todo", "circle-check", Some(Plan::Open)),
                    ("ask-suggest-reply", "reply", Some(reply)),
                ],
            ));
        }
        groups.push((
            t!("ask-about-all"),
            None,
            [
                ("ask-suggest-week", "inbox", Some(Plan::Answer(last_days()))),
                (
                    "ask-suggest-find",
                    "search",
                    Some(Plan::Find(String::new())),
                ),
            ],
        ));
        let groups: Vec<AnyElement> = groups
            .into_iter()
            .enumerate()
            .map(|(n, (about, face, asks))| {
                div()
                    .id(("ask-about", n))
                    .role(Role::Group)
                    .aria_label(about.clone())
                    .flex()
                    .flex_col()
                    .gap(dp(4.))
                    // Its words over its questions', the face over their icons.
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(dp(10.))
                            .h(dp(FACE))
                            .child(
                                div()
                                    .flex()
                                    .flex_none()
                                    .justify_center()
                                    .w(dp(GLYPH))
                                    .children(face),
                            )
                            .child(meta(about, t.text3).min_w(dp(0.)).truncate()),
                    )
                    .children(
                        asks.into_iter()
                            .map(|(key, glyph, plan)| self.suggestion(t, key, glyph, plan, cx)),
                    )
                    .into_any_element()
            })
            .collect();
        div()
            .flex()
            .flex_col()
            .gap(dp(18.))
            .text_size(dp(14.))
            .children(groups)
            .into_any_element()
    }

    fn set_up(&self, t: &Theme, missing: &Missing, cx: &mut Context<Self>) -> AnyElement {
        let stop = |id: &'static str| Some(self.stops.stop(id, cx));
        let (words, answers) = match missing {
            Missing::Model => (
                t!("ask-needs-model"),
                vec![
                    button(t, ButtonKind::Primary, &t!("ai-card-open-settings"), None)
                        .id("ask-settings")
                        .a11y_button(t!("ai-card-open-settings"))
                        .relative()
                        .reader_stop(stop("ask-settings"), 9., t.focus)
                        .press_soft()
                        .on_click(cx.listener(|this, _, _, cx| this.open_settings(cx))),
                ],
            ),
            Missing::Consent(company) => (
                t!("ask-notice", provider = company.as_str()),
                vec![
                    button(t, ButtonKind::Primary, &t!("ai-card-continue"), None)
                        .id("ask-continue")
                        .a11y_button(t!("ai-card-continue"))
                        .relative()
                        .reader_stop(stop("ask-continue"), 9., t.focus)
                        .press_soft()
                        .on_click(cx.listener(|this, _, window, cx| this.allow(window, cx))),
                    button(t, ButtonKind::Ghost, &t!("ai-card-cancel"), None)
                        .id("ask-cancel")
                        .a11y_button(t!("ai-card-cancel"))
                        .relative()
                        .reader_stop(stop("ask-cancel"), 9., t.focus)
                        .press_soft()
                        .on_click(cx.listener(|this, _, _, cx| this.close(cx))),
                ],
            ),
        };
        ai_ui::consent(t, "ask-consent", words, answers).into_any_element()
    }

    fn turn(&self, t: &Theme, at: usize, turn: &Turn, cx: &mut Context<Self>) -> AnyElement {
        let last = at + 1 == self.turns.len();
        let waiting = turn.working() && turn.statements.is_empty();
        let state = match &turn.state {
            TurnState::Failed(why) => {
                // The model answers, but nothing that can be used: other words may do.
                let words = match why {
                    AiError::BadAnswer => t!("ask-unclear"),
                    _ => settings_ai::error_text(*why),
                };
                let after = last.then(|| self.after_error(t, *why, cx));
                Some(
                    div()
                        .id(("ask-error", at))
                        .role(Role::Alert)
                        .aria_live(gpui::Live::Assertive)
                        .aria_label(words.clone())
                        .child(crate::ui::error_callout(t, &words, after))
                        .into_any_element(),
                )
            }
            TurnState::Stopped => Some(meta(t!("ask-stopped"), t.text3).into_any_element()),
            TurnState::Found(count) => Some(self.found(t, at, turn, *count)),
            TurnState::Opening { .. } => Some(working(t, at, t!("ask-looking"))),
            TurnState::Replying(opened) => Some(told(
                at,
                if *opened {
                    t!("ask-replying")
                } else {
                    t!("ask-reply-busy")
                },
            )),
            TurnState::Done(Ending::Cut) => Some(settings_ai::limit_callout(t, None)),
            // One line that says what is done now.
            _ if waiting => {
                let step = turn.steps.last().filter(|_| !turn.handed);
                let step = step.map(Step::words);
                Some(working(t, at, step.unwrap_or(t!("ai-card-thinking"))))
            }
            _ => None,
        };
        div()
            .flex()
            .flex_col()
            .flex_none()
            // The last one has the panel's height, so its question can go to the top.
            .when(last, |d| d.min_h_full())
            .gap(dp(12.))
            .pt(dp(18.))
            .pb(dp(8.))
            .child(asked(t, at, &turn.question))
            .when(!turn.statements.is_empty(), |d| {
                d.child(self.answer(t, at, turn, cx))
            })
            .children(self.kept_out(t, at, turn, cx))
            .children(state)
            .children(self.footer(t, at, turn, cx))
            .when(turn.unfolded, |d| d.child(self.sources(t, at, turn, cx)))
            .into_any_element()
    }

    /// Under an error: once more, or the settings when that is where it can be put right.
    fn after_error(&self, t: &Theme, why: AiError, cx: &mut Context<Self>) -> AnyElement {
        let again = button(t, ButtonKind::Secondary, &t!("ai-card-again"), None)
            .id("ask-again")
            .a11y_button(t!("ai-card-again"))
            .relative()
            .reader_stop(Some(self.stops.stop("ask-again", cx)), 9., t.focus)
            .press_soft()
            .on_click(cx.listener(|this, _, _, cx| this.again(cx)));
        let elsewhere = matches!(
            why,
            AiError::BadAnswer
                | AiError::Provider
                | AiError::RateLimited
                | AiError::TimedOut
                | AiError::TooLong
                | AiError::Cancelled
        );
        let settings = (!elsewhere).then(|| {
            button(t, ButtonKind::Ghost, &t!("ai-card-open-settings"), None)
                .id("ask-error-settings")
                .a11y_button(t!("ai-card-open-settings"))
                .relative()
                .reader_stop(Some(self.stops.stop("ask-error-settings", cx)), 9., t.focus)
                .press_soft()
                .on_click(cx.listener(|this, _, _, cx| this.open_settings(cx)))
        });
        div()
            .flex()
            .gap(dp(8.))
            .children(settings)
            .child(again)
            .into_any_element()
    }

    /// A search shown in the list: how many it found, and what was looked for.
    fn found(&self, t: &Theme, at: usize, turn: &Turn, count: Option<(usize, bool)>) -> AnyElement {
        let search = turn.search.as_deref().unwrap_or_default();
        let head = match count {
            None => working(t, at, t!("ask-looking")),
            Some((0, _)) => told(at, t!("ask-found-none")),
            Some((n, exact)) => {
                let shown = crate::i18n::number(n as u64);
                told(
                    at,
                    if exact {
                        t!("ask-found", n = n, count = shown)
                    } else {
                        t!("ask-found-about", n = n, count = shown)
                    },
                )
            }
        };
        div()
            .flex()
            .flex_col()
            .gap(dp(6.))
            .child(head)
            .child(fact(t, "search", describe(search)))
            .into_any_element()
    }

    /// The answer, the emails each thing it says comes from right after it. All from the only
    /// email read: once, at its end.
    fn answer(
        &self,
        t: &Theme,
        at: usize,
        turn: &Turn,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let one = turn.mails.read.len() == 1;
        let named = turn.statements.iter().rposition(|s| !s.from.is_empty());
        let statements: Vec<AnyElement> = turn
            .statements
            .iter()
            .enumerate()
            .map(|(n, statement)| {
                let id = at * 1000 + n;
                let from = if one && named != Some(n) {
                    &[]
                } else {
                    statement.from.as_slice()
                };
                let chips = from.iter().filter_map(|&k| {
                    let mail = turn.mails.read.get(k)?;
                    Some(self.chip(t, id * 100 + k, mail, cx))
                });
                paragraph(t, id, &statement.said, chips.collect())
            })
            .collect();
        div()
            .id(("ask-answer", at))
            .role(Role::Group)
            // Said once it is whole, not at each word.
            .when(matches!(turn.state, TurnState::Done(_)), |d| {
                d.role(Role::Status)
                    .aria_live(gpui::Live::Polite)
                    .aria_label(SharedString::from(turn.answer.clone()))
            })
            .flex()
            .flex_col()
            .gap(dp(10.))
            .text_size(dp(14.))
            .line_height(dp(LINE))
            .text_color(t.text)
            .children(statements)
    }

    /// An email a sentence comes from, in the sentence's line: whose it is and when. It opens
    /// in the reader.
    fn chip(&self, t: &Theme, id: usize, mail: &Mail, cx: &mut Context<Self>) -> AnyElement {
        let face = self
            .nimbra
            .read_with(cx, |nimbra, _| nimbra.sender_avatar(mail, false, 16.))
            .ok();
        let (sender, subject) = (mail.shown_sender(false), mail.shown_subject());
        let id = ("ask-chip", id);
        let (under, words) = (t.selected, t.text);
        div()
            .id(id)
            .role(Role::Button)
            .labelled_tip(t.dark, subject.clone(), "")
            .aria_label(format!("{sender}, {subject}"))
            .flex()
            .flex_none()
            .items_center()
            .gap(dp(5.))
            .h(dp(20.))
            .pl(dp(2.))
            .pr(dp(7.))
            .rounded_full()
            .bg(t.hover)
            .text_size(dp(12.))
            .line_height(dp(20.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(t.text2)
            .whitespace_nowrap()
            .cursor_pointer()
            .hover(move |s| s.bg(under).text_color(words))
            .press_soft()
            .reader_stop(Some(self.stops.stop(id, cx)), 10., t.focus)
            .children(face)
            .child(div().max_w(dp(150.)).truncate().child(sender))
            .child(
                div()
                    .font_weight(FontWeight::NORMAL)
                    .child(mail.time.clone()),
            )
            .on_click(self.opens(mail, cx))
            .into_any_element()
    }

    /// The search that found `mail`.
    fn search_for(&self, mail: &Mail) -> Option<String> {
        let found = |turn: &&Turn| turn.mails.has(mail);
        self.turns.iter().rev().find(found)?.search.clone()
    }

    /// What a click on an email of the panel does.
    fn opens(
        &self,
        mail: &Mail,
        cx: &mut Context<Self>,
    ) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
        let mail = mail.clone();
        cx.listener(move |this, _, _, cx| {
            let search = this.search_for(&mail);
            this.nimbra
                .update(cx, |nimbra, cx| {
                    nimbra.ask_show(&mail, search.as_deref(), cx)
                })
                .ok();
        })
    }

    /// An email as the reader draws a folded message: whose it is, its subject and when. It
    /// opens in the reader. `filled` on its own, plain in the list of all that was read.
    fn mail_line(
        &self,
        t: &Theme,
        id: usize,
        mail: &Mail,
        filled: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let face = self
            .nimbra
            .read_with(cx, |nimbra, _| nimbra.sender_avatar(mail, false, 20.))
            .ok();
        let (sender, subject) = (mail.shown_sender(false), mail.shown_subject());
        let id = ("ask-mail", id);
        let under = if filled { t.selected } else { t.hover };
        div()
            .id(id)
            .a11y_button(format!("{sender}, {subject}"))
            .flex()
            .items_center()
            .gap(dp(8.))
            .h(dp(32.))
            .pl(dp(6.))
            .pr(dp(if filled { 10. } else { 6. }))
            .rounded(dp(8.))
            .when(filled, |d| d.bg(t.hover))
            .text_size(dp(13.))
            .cursor_pointer()
            .hover(move |s| s.bg(under))
            .press_soft()
            .reader_stop(Some(self.stops.stop(id, cx)), 8., t.focus)
            .children(face)
            .child(
                div()
                    .flex_none()
                    .max_w(dp(130.))
                    .truncate()
                    .font_weight(FontWeight::MEDIUM)
                    .child(sender),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(dp(0.))
                    .truncate()
                    .text_color(t.text2)
                    .child(subject),
            )
            .child(crate::ui::mono(mail.time.clone(), t.text3))
            .on_click(self.opens(mail, cx))
            .into_any_element()
    }

    /// The encrypted mail that was found and not given to the company asked: the answer may
    /// miss what it says.
    fn kept_out(
        &self,
        t: &Theme,
        at: usize,
        turn: &Turn,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let sealed = &turn.mails.sealed;
        let company = turn.company.as_deref().filter(|_| !sealed.is_empty())?;
        let words = t!(
            "ask-sealed",
            count = sealed.len() as i64,
            provider = company
        );
        let lines: Vec<AnyElement> = sealed
            .iter()
            .take(3)
            .enumerate()
            .map(|(k, mail)| self.mail_line(t, at * 100_000 + 99_000 + k, mail, true, cx))
            .collect();
        Some(
            div()
                .id(("ask-sealed", at))
                .role(Role::Note)
                .aria_label(words.clone())
                .flex()
                .flex_col()
                .gap(dp(10.))
                .px(dp(12.))
                .py(dp(11.))
                .rounded(dp(12.))
                .border_1()
                .border_color(t.border_strong)
                .child(
                    div()
                        .flex()
                        .gap(dp(9.))
                        .text_size(dp(13.))
                        .line_height(dp(19.))
                        .child(div().pt(dp(2.)).child(icon("lock", 14., t.text3)))
                        .child(div().flex_1().min_w(dp(0.)).child(words)),
                )
                .child(div().flex().flex_col().gap(dp(4.)).children(lines))
                .into_any_element(),
        )
    }

    /// Under what came of a question: how much of the mail found the model read, which
    /// unfolds to all of it, and Copy once there is an answer.
    fn footer(
        &self,
        t: &Theme,
        at: usize,
        turn: &Turn,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let over = match turn.state {
            TurnState::Done(_) => true,
            TurnState::Stopped => !turn.statements.is_empty(),
            _ => false,
        };
        let read = turn.mails.read.len();
        let shown = match turn.state {
            TurnState::Found(_) => true,
            TurnState::Replying(_) => false,
            _ => over || read > 0 && !turn.working(),
        };
        if !shown {
            return None;
        }
        let summary = match turn.mails.found() {
            None => t!("ask-read", count = read as i64),
            Some((found, false)) => t!("ask-read-of", count = read, found = found),
            Some((found, true)) => t!("ask-read-of-more", count = read, found = found),
        };
        let words = meta(summary.clone(), t.text3).min_w(dp(0.));
        let hover = t.hover;
        let read = div().flex().items_center().gap(dp(6.)).min_h(dp(26.));
        let read = if turn.steps.is_empty() {
            read.child(words).into_any_element()
        } else {
            let fold = if turn.unfolded { "up" } else { "down" };
            read.child(words)
                .child(icon(fold, 12., t.text3))
                .id(("ask-steps", at))
                .a11y_button(summary)
                .aria_expanded(turn.unfolded)
                .min_w(dp(0.))
                .ml(dp(-6.))
                .px(dp(6.))
                .rounded(dp(6.))
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .reader_stop(Some(self.stops.stop(("ask-steps", at), cx)), 6., t.focus)
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(turn) = this.turns.get_mut(at) {
                        turn.unfolded = !turn.unfolded;
                        cx.notify();
                    }
                }))
                .into_any_element()
        };
        Some(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(read)
                .when(over && !turn.answer.is_empty(), |d| {
                    d.child(self.copy_button(t, at, cx))
                })
                .into_any_element(),
        )
    }

    /// What can be asked next with a click, over the field: to read more of what was found,
    /// a wider search, a reply to the email the answer starts from, and the questions the
    /// model offers.
    fn next(&self) -> Vec<Offer> {
        const MOST: usize = 3;
        let settings = ai_settings::load();
        let Some(turn) = self.turns.last() else {
            return Vec::new();
        };
        // What it says came from mail given to that company alone.
        if self.missing.is_some() || turn.company != company(&settings) {
            return Vec::new();
        }
        let search = turn.search.as_deref().unwrap_or_default();
        let wider = |plan: fn(String) -> Plan| {
            wider(search).into_iter().map(move |(key, search)| {
                let start = Start {
                    plan: Some(plan(search)),
                    question: Some(turn.asked()),
                    mails: None,
                };
                Offer::Ask(crate::i18n::lookup(key, None), start)
            })
        };
        let mails = &turn.mails;
        let ask = |offer: &String| Offer::Ask(offer.clone().into(), Start::default());
        let asks = turn.offers.iter().map(ask);
        let mut next: Vec<Offer> = match turn.state {
            TurnState::Found(Some(_)) => wider(Plan::Find).collect(),
            TurnState::Done(_) if mails.read.is_empty() => {
                wider(Plan::Answer).chain(asks).collect()
            }
            TurnState::Done(_) => {
                let room = room(&settings).1.saturating_sub(mails.read.len());
                let more = mails.left.len().min(room);
                let more = (more > 0).then(|| {
                    let start = Start {
                        plan: Some(Plan::Answer(search.to_string())),
                        question: Some(turn.asked()),
                        mails: Some(mails.clone()),
                    };
                    Offer::Ask(t!("ask-read-more", count = more as i64), start)
                });
                let first = turn.statements.iter().find_map(|s| s.from.first());
                let first = first.and_then(|&k| mails.read.get(k));
                let reply = first.filter(|mail| answerable(mail)).map(|mail| {
                    let name = mail.shown_sender(false);
                    let words = t!("ask-reply-to", name = name.as_ref());
                    Offer::Reply(words, Box::new(mail.clone()))
                });
                more.into_iter().chain(reply).chain(asks).collect()
            }
            _ => Vec::new(),
        };
        next.truncate(MOST);
        next
    }

    fn take(&mut self, offer: Offer, cx: &mut Context<Self>) {
        match offer {
            Offer::Ask(words, start) => self.ask(words, start, cx),
            Offer::Reply(words, mail) => {
                let turn = Turn::new(words, Start::default(), TurnState::Stopped);
                self.push(turn, cx);
                self.reply_to(*mail, String::new(), cx);
            }
        }
    }

    fn pills(&self, t: &Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        let next = self.next();
        if next.is_empty() {
            return None;
        }
        let pills: Vec<AnyElement> = next
            .into_iter()
            .enumerate()
            .map(|(n, offer)| {
                let words = offer.words().clone();
                let id = ("ask-next", n);
                let (under, over) = (t.hover, t.text);
                div()
                    .id(id)
                    .a11y_button(words.clone())
                    .flex_none()
                    .max_w_full()
                    .truncate()
                    .px(dp(11.))
                    .py(dp(4.))
                    .rounded_full()
                    .border_1()
                    .border_color(t.border_strong)
                    .text_size(dp(13.))
                    .line_height(dp(18.))
                    .text_color(t.text2)
                    .cursor_pointer()
                    .hover(move |s| s.bg(under).text_color(over))
                    .press_soft()
                    .reader_stop(Some(self.stops.stop(id, cx)), 14., t.focus)
                    .child(words)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.type_in(window, cx);
                        this.take(offer.clone(), cx);
                    }))
                    .into_any_element()
            })
            .collect();
        Some(
            div()
                .flex()
                .flex_none()
                .flex_wrap()
                .gap(dp(6.))
                .px(dp(SIDE - 2.))
                .pt(dp(8.))
                .children(pills)
                .into_any_element(),
        )
    }

    fn copy_button(&self, t: &Theme, at: usize, cx: &mut Context<Self>) -> AnyElement {
        let copied = self.copied == Some(at);
        // As small as the rest of its line, its edge on the text's.
        crate::ui::icon_button_small(t, if copied { "done" } else { "copy" })
            .id(("ask-copy", at))
            .mr(dp(-6.))
            .press(t)
            .role(Role::Button)
            .labelled_tip(
                t.dark,
                if copied {
                    t!("reading-copied")
                } else {
                    t!("ai-card-copy")
                },
                "",
            )
            .reader_stop(Some(self.stops.stop(("ask-copy", at), cx)), 8., t.focus)
            .on_click(cx.listener(move |this, _, _, cx| this.copy(at, cx)))
            .into_any_element()
    }

    /// What the footer unfolds to: the searches run, and every email read.
    fn sources(&self, t: &Theme, at: usize, turn: &Turn, cx: &mut Context<Self>) -> AnyElement {
        let searches = turn.steps.iter();
        let searches = searches.filter(|step| matches!(step, Step::Searched(_)));
        let read = turn.mails.read.iter().enumerate();
        let mails: Vec<AnyElement> = read
            .map(|(k, mail)| self.mail_line(t, at * 100_000 + 98_000 + k, mail, false, cx))
            .collect();
        div()
            .flex()
            .flex_col()
            .gap(dp(4.))
            .children(searches.map(|step| fact(t, "search", step.words())))
            .child(div().flex().flex_col().mx(dp(-6.)).children(mails))
            .into_any_element()
    }

    fn field(&self, t: &Theme, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let prompt = self.prompt.read(cx);
        let focused = prompt.focus_handle(cx).is_focused(window);
        let ready = !prompt.text().trim().is_empty() && self.missing.is_none();
        let go = if self.answering() {
            icon_button(t, "stop")
                .id("ask-stop")
                .role(Role::Button)
                .labelled_tip(t.dark, t!("settings-signature-ai-stop"), "esc")
                .press(t)
                .on_click(cx.listener(|this, _, _, cx| this.stop(cx)))
        } else if ready {
            let go = div()
                .id("ask-send")
                .role(Role::Button)
                .labelled_tip(t.dark, t!("ask-send"), "↵")
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(dp(30.))
                .rounded(dp(8.))
                .cursor_pointer()
                .own_press()
                .press_soft()
                .child(icon("arrow-up", 16., crate::theme::primary_words()))
                .on_click(cx.listener(|this, _, _, cx| this.ask_typed(cx)));
            crate::ui::glow(go, "ask-send", true)
        } else {
            // Nothing to ask yet.
            div()
                .id("ask-send")
                .role(Role::Button)
                .aria_label(t!("ask-send"))
                .aria_disabled(true)
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(dp(30.))
                .child(icon("arrow-up", 16., t.text3))
        };
        div()
            .flex_none()
            .px(dp(SIDE - 2.))
            .pb(dp(14.))
            .pt(dp(6.))
            .child(
                crate::ui::search_frame(t, false, focused)
                    .h_auto()
                    .items_end()
                    .pl(dp(12.))
                    .pr(dp(5.))
                    .py(dp(5.))
                    .rounded(dp(12.))
                    .text_size(dp(14.))
                    .line_height(dp(LINE))
                    .child(
                        div()
                            .id("ask-field")
                            .flex_1()
                            .min_w(dp(0.))
                            .my(dp((30. - LINE) / 2.))
                            .max_h(dp(FIELD_LINES * LINE))
                            .overflow_y_scroll()
                            .track_scroll(&self.typed)
                            .child(self.prompt.clone()),
                    )
                    .child(go)
                    // Tab goes on into the panel, not to the window's other controls.
                    .capture_action(cx.listener(|this, _: &crate::input::Tab, window, cx| {
                        cx.stop_propagation();
                        this.step(true, window, cx);
                    }))
                    .capture_action(cx.listener(|this, _: &crate::input::BackTab, window, cx| {
                        cx.stop_propagation();
                        this.step(false, window, cx);
                    })),
            )
            .into_any_element()
    }
}

/// Something to ask next, by its button's words.
#[derive(Clone)]
enum Offer {
    Ask(SharedString, Start),
    Reply(SharedString, Box<Mail>),
}

impl Offer {
    fn words(&self) -> &SharedString {
        match self {
            Offer::Ask(words, _) | Offer::Reply(words, _) => words,
        }
    }
}

/// Whether a person wrote `mail` and waits for an answer to it, as far as its headers say.
fn answerable(mail: &Mail) -> bool {
    let from = &mail.header.from.address;
    let bulk = |label: &String| label.starts_with("CATEGORY_") && label != "CATEGORY_PERSONAL";
    mail.names_someone()
        && !crate::data::own_copy(mail)
        && !nimbra_core::contacts::automated(from)
        && mail.header.unsubscribe.is_none()
        && !mail.labels.iter().any(bulk)
}

impl Step {
    fn words(&self) -> SharedString {
        match self {
            Step::Searched(search) => t!("ask-step-searched", what = describe(search)),
            Step::Read(subject) => t!("ask-step-read", subject = subject.as_ref()),
        }
    }
}

/// The question, as the user's side of the conversation.
fn asked(t: &Theme, at: usize, question: &SharedString) -> AnyElement {
    div()
        .flex()
        .justify_end()
        .child(
            div()
                .id(("ask-question", at))
                .role(Role::Heading)
                .aria_level(3)
                .aria_label(question.clone())
                .max_w(dp(300.))
                .px(dp(13.))
                .py(dp(8.))
                .rounded(dp(14.))
                .rounded_br(dp(4.))
                .bg(t.selected)
                .text_size(dp(14.))
                .line_height(dp(LINE))
                .child(question.clone()),
        )
        .into_any_element()
}

/// A sentence of the panel's own.
fn told(at: usize, words: SharedString) -> AnyElement {
    div()
        .id(("ask-told", at))
        .role(Role::Status)
        .aria_live(gpui::Live::Polite)
        .aria_label(words.clone())
        .text_size(dp(14.))
        .line_height(dp(LINE))
        .child(words)
        .into_any_element()
}

fn working(t: &Theme, at: usize, words: SharedString) -> AnyElement {
    crate::ui::ai_working(
        t,
        meta(words.clone(), t.text3)
            .id(("ask-working", at))
            .role(Role::Status)
            .aria_live(gpui::Live::Polite)
            .aria_label(words),
    )
    .into_any_element()
}

/// A small line on what was done, whole: a search is there to be checked.
fn fact(t: &Theme, glyph: &'static str, words: impl Into<SharedString>) -> AnyElement {
    div()
        .flex()
        .gap(dp(8.))
        .child(div().pt(dp(1.)).child(icon(glyph, 14., t.text3)))
        .child(meta(words, t.text3).flex_1().min_w(dp(0.)))
        .into_any_element()
}

/// How far a point's words are from its bullet's left.
const POINT: f32 = 14.;

/// A paragraph of the answer, `tail` after its last word.
fn paragraph(t: &Theme, id: usize, said: &ai_ui::Paragraph, tail: Vec<AnyElement>) -> AnyElement {
    let words = SharedString::from(said.text.clone());
    div()
        .flex()
        .when(said.point, |d| {
            d.child(
                div()
                    .flex_none()
                    .w(dp(POINT))
                    .text_color(t.text3)
                    .child("•"),
            )
        })
        .child(
            div()
                .id(("ask-text", id))
                .role(Role::Paragraph)
                .aria_label(words.clone())
                .flex_1()
                .min_w(dp(0.))
                .child(TextTail::new(words, said.bold.clone(), tail)),
        )
        .into_any_element()
}

impl Render for AskPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Ok(t) = self.nimbra.read_with(cx, |nimbra, _| nimbra.theme()) else {
            return div().into_any_element();
        };
        self.stops.begin("ask", &self.scroll);
        let start = match &self.missing {
            Some(missing) => Some(self.set_up(&t, missing, cx)),
            None if self.turns.is_empty() => Some(self.suggestions(&t, cx)),
            None => None,
        };
        let turns: Vec<AnyElement> = match start {
            Some(_) => Vec::new(),
            None => (0..self.turns.len())
                .map(|at| self.turn(&t, at, &self.turns[at], cx))
                .collect(),
        };
        div()
            .id("ask")
            .role(Role::Complementary)
            .aria_label(t!("ask-title"))
            .size_full()
            .flex()
            .flex_col()
            .bg(t.surface)
            .border_l_1()
            .border_color(t.border)
            .on_action(cx.listener(|this, _: &Dismiss, window, cx| {
                if this.answering() {
                    return this.stop(cx);
                }
                this.nimbra
                    .read_with(cx, |nimbra, _| nimbra.focus.clone())
                    .map(|focus| window.focus(&focus, cx))
                    .ok();
            }))
            .on_action(cx.listener(|this, _: &StopNext, window, cx| this.step(true, window, cx)))
            .on_action(cx.listener(|this, _: &StopPrev, window, cx| this.step(false, window, cx)))
            .child(self.header(&t, cx))
            .child(
                div()
                    .id("ask-turns")
                    .flex_1()
                    .min_h(dp(0.))
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .flex()
                    .flex_col()
                    .px(dp(SIDE))
                    .children(turns)
                    // What there is to start from sits on the field, where the keys are.
                    .when_some(start, |d, start| {
                        d.child(div().flex_1())
                            .child(div().flex_none().pt(dp(SIDE)).pb(dp(10.)).child(start))
                    }),
            )
            .children(self.pills(&t, cx))
            // Before the first yes too: what is typed waits here instead of reaching the
            // mail's one-letter shortcuts.
            .child(self.field(&t, window, cx))
            .into_any_element()
    }
}

#[cfg(test)]
#[path = "ask_panel_tests.rs"]
mod tests;
