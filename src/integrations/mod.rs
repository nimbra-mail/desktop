//! Saving an email to another app (Linear, Todoist, a webhook…), straight from this computer:
//! no server of Nimbra's, and no AI model.
//!
//! An app is one file in `integrations/`: its name, how it is reached (`Connect`) and what
//! to send it (`Save`). `build.rs` builds the files in, so adding an app to one of the ways
//! below takes no code; `every_app_is_well_described` checks the file.
//!
//! What is sent is only what the person sees before they press Save. The log never has the
//! email, a token, or what an app answered.

mod add;
mod api;
mod fill;
mod mcp;
mod reminders;
mod signin;
#[cfg(test)]
pub mod tests;
mod vault;

use std::collections::BTreeMap;
use std::sync::{Arc, LazyLock};
#[cfg(not(test))]
use std::sync::{Mutex, PoisonError};

use serde::Deserialize;
use serde_json::Value;

/// The most choices an app has: what the panel has room for.
pub const MOST_CHOICES: usize = 3;

pub use add::{ADDED, add, connect, connect_with};
use api::ApiAt;
use signin::{SignIn, Start};
pub use vault::Vault;

include!(concat!(env!("OUT_DIR"), "/integrations.rs"));

/// An app emails can be saved to, as its file describes it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct App {
    /// Its file's name.
    #[serde(skip)]
    pub id: String,
    pub name: String,
    pub makes: Makes,
    /// Its logo's colour (`#rrggbb`), the words' own without one. The logo is
    /// `assets/icons/app-<id>.svg`.
    #[serde(default)]
    pub color: Option<String>,
    /// The one system it is on (`std::env::consts::OS`), if it is not on them all.
    #[serde(default)]
    only: Option<String>,
    pub connect: Connect,
    /// What an email sent there becomes. Left out for an app that only knows about senders.
    #[serde(default)]
    pub save: Save,
    /// What it knows about an email's sender, shown under the conversation's header.
    #[serde(default)]
    pub about: Option<About>,
}

/// What an email becomes there: the words of the menu and the sheet go by it, so that an app
/// needs no translation of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Makes {
    Task,
    Issue,
    Page,
    Message,
    /// A note on the sender's page in a CRM.
    Note,
    /// Nothing: it only knows about senders.
    About,
}

/// How an app is reached.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Connect {
    /// Its MCP server's address, which signs in through the browser (or with a token).
    Mcp(String),
    /// An app on this computer, by a link of its own (`things:///add`): nothing to sign in to.
    Open(String),
    /// Its own API, with a token the person pastes.
    Api(ApiAt),
    /// A webhook of the app's own kind, by the address it gives the person.
    Hook(HookAt),
    /// Any other webhook: an address the person gives, sent the email as JSON.
    Webhook,
    /// This Mac's Reminders.
    Reminders,
}

/// Whose webhooks an app's are.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HookAt {
    /// How their addresses begin.
    pub starts: Vec<String>,
    /// Where the person makes one.
    pub page: String,
}

/// What saving an email sends.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Save {
    /// The MCP tool to call, by the names it has had: the first the server has. For an API,
    /// a method and a path (`api`).
    #[serde(default)]
    tools: Vec<String>,
    /// What it is given, with `{title}` and the like where the email goes (`fill`).
    #[serde(default)]
    with: Value,
    /// What the person picks first (a project, a team), each a `{id}` in `with`.
    #[serde(default)]
    pub choices: Vec<Choice>,
    /// The most characters of the email's text it takes.
    #[serde(default)]
    pub most: Option<usize>,
    /// Called next, for an app that takes the text apart. `{made}` is what the first made.
    #[serde(default)]
    then: Option<Then>,
    /// Where to read what was made, for an app that answers with no address: each `{key}`
    /// is found by its name in the answer.
    #[serde(default)]
    page: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Then {
    tools: Vec<String>,
    with: Value,
}

/// What an app knows about a sender: `first` finds who that is there, then `tool` lists it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct About {
    #[serde(default)]
    first: Vec<Step>,
    tool: String,
    #[serde(default)]
    with: Value,
    items: String,
    /// The path of a text that has to have the sender's address in it: for an app whose search
    /// also gives what only looks like it.
    #[serde(default)]
    only: Option<String>,
    /// How each entry reads, with `{path}` where the entry's own goes. Left out for a payment,
    /// which goes by its amount.
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    detail: Option<String>,
    /// The path of where it stands (`State::of`).
    #[serde(default)]
    state: Option<String>,
    #[serde(default)]
    amount: Option<Amount>,
    /// The paths of when it is paid next, the first there is, and of what says that it is not:
    /// it ends then.
    #[serde(default)]
    next: Vec<String>,
    #[serde(default)]
    ends: Option<String>,
    /// The path of when it was last paid, or was to be.
    #[serde(default)]
    last: Option<String>,
    /// The path of its web address.
    #[serde(default)]
    url: Option<String>,
    /// The sender's own page there, by what `first` kept.
    #[serde(default)]
    page: Option<String>,
    /// Asked instead when there is nothing, with what `first` kept.
    #[serde(default)]
    or: Option<Box<About>>,
}

/// One question on the way: `take` keeps parts of its first entry, by name.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Step {
    tool: String,
    #[serde(default)]
    with: Value,
    items: String,
    take: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Amount {
    value: String,
    currency: String,
    #[serde(default)]
    cents: bool,
    /// The path of how many of it there are.
    #[serde(default)]
    times: Option<String>,
    /// The paths of the time it is paid for (`month`), and of how many of them.
    #[serde(default)]
    every: Option<(String, String)>,
}

/// What an app knows about a sender.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Known {
    /// What matters first is first.
    pub facts: Vec<Fact>,
    /// The sender's page there.
    pub page: Option<String>,
}

/// One thing an app knows about a sender.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fact {
    /// Empty for a payment.
    pub title: String,
    /// The app's own words.
    pub detail: String,
    pub state: Option<State>,
    pub amount: Option<Money>,
    pub every: Option<Every>,
    /// When it is paid next, and when it last was or was to be, in milliseconds since 1970.
    pub next: Option<i64>,
    pub last: Option<i64>,
    pub link: Option<String>,
}

impl Fact {
    /// Whether it is about payments, and not one of a list of issues or deals.
    pub fn is_paid(&self) -> bool {
        self.every.is_some() || self.next.is_some() || self.last.is_some()
    }
}

/// Where something stands, whatever the app calls it. In the order it matters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum State {
    /// Its payment failed.
    Late,
    Doing,
    Todo,
    Done,
    Dropped,
}

impl State {
    fn of(word: &str) -> Option<Self> {
        Some(match word.to_lowercase().as_str() {
            "past_due" | "unpaid" | "incomplete" | "failed" => Self::Late,
            "started" | "open" | "active" | "trialing" | "pending" => Self::Doing,
            "triage" | "backlog" | "unstarted" => Self::Todo,
            "completed" | "won" | "closedwon" | "succeeded" => Self::Done,
            "canceled" | "duplicate" | "lost" | "closedlost" => Self::Dropped,
            _ => return None,
        })
    }
}

/// A sum, in its currency's own units.
#[derive(Clone, Debug, PartialEq)]
pub struct Money {
    pub value: f64,
    /// Its code: `EUR`. Empty when the app gives none.
    pub currency: String,
}

/// How often a subscription is paid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Every {
    Day,
    Week,
    Month,
    Year,
}

/// The most shown of what an app knows about a sender.
const MOST_FACTS: usize = 3;

/// A list to pick from, that the app itself gives.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    pub id: String,
    /// The MCP tool that lists it.
    tool: String,
    #[serde(default)]
    with: Value,
    /// Where the list is in the answer, and each entry's value and name.
    items: String,
    value: String,
    name: String,
    /// Whether the app needs one picked.
    #[serde(default)]
    pub needed: bool,
    /// Whether it is the sender there, found by their address: nothing to pick.
    #[serde(default)]
    pub sender: bool,
}

/// One entry of a `Choice`.
#[derive(Clone, Debug, PartialEq)]
pub struct Pick {
    pub value: String,
    pub name: String,
}

/// The email, as the person left it in the sheet.
#[derive(Clone, Default)]
pub struct Email {
    pub title: String,
    pub text: String,
    /// Its `nimbra://` link.
    pub link: String,
    /// What that link reads as where it is shown (`Email::see`).
    pub link_words: String,
    pub from_name: String,
    pub from: String,
}

/// What a file's `with` can name, beside its own choices.
#[cfg(test)]
const FIELDS: [&str; 11] = [
    "title",
    "text",
    "link",
    "see",
    "from_name",
    "from",
    "link_words",
    "title_html",
    "text_html",
    "see_html",
    "now",
];

impl Email {
    /// The email in the forms apps ask for, by their field's name.
    fn forms(&self) -> BTreeMap<&'static str, String> {
        let html = |text: &str| {
            text.replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;")
                .replace('"', "&quot;")
                .replace('\n', "<br>")
        };
        let see_html = if self.link.is_empty() {
            String::new()
        } else {
            let (link, words) = (html(&self.link), html(&self.link_words));
            format!("<a href=\"{link}\">{words}</a>")
        };
        let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        let now = since.map_or(0, |since| since.as_millis());
        BTreeMap::from([
            ("see", self.see()),
            ("title_html", html(&self.title)),
            ("text_html", html(&self.text)),
            ("see_html", see_html),
            ("now", now.to_string()),
        ])
    }

    /// The link as Markdown, its words instead of its address: "[View message](nimbra://…)".
    fn see(&self) -> String {
        if self.link.is_empty() {
            return String::new();
        }
        // A bracket would end the link early.
        let to = self.link.replace('(', "%28").replace(')', "%29");
        format!("[{}]({to})", self.link_words)
    }

    fn field(&self, name: &str) -> Option<&str> {
        Some(match name {
            "title" => &self.title,
            "text" => &self.text,
            "link" => &self.link,
            "from_name" => &self.from_name,
            "from" => &self.from,
            "link_words" => &self.link_words,
            _ => return None,
        })
    }
}

/// What came of saving an email.
#[derive(Debug, PartialEq)]
pub enum Saved {
    /// It is there, at this address when the app gave one.
    There(Option<String>),
    /// It is there, without its text: the app did not take that part.
    Partly(Option<String>),
    /// This link opens it in its app, for the caller to open.
    Open(String),
}

/// Why an app could not be reached or did not take the email.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fault {
    /// The address is not one Nimbra talks to (`ai::http::endpoint`).
    BadAddress,
    Unreachable,
    TimedOut,
    /// Not signed in, or not any more.
    SignedOut,
    /// The person said no in the browser, or closed the sheet.
    Cancelled,
    /// The app takes no sign-in from an app it does not know: it needs a token.
    NeedsToken,
    /// The token pasted is not one the app takes.
    BadToken,
    /// This Mac does not let Nimbra into Reminders.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    NotAllowed,
    /// The server has none of the tools the file names.
    NoTool,
    /// The app said no, in its own words (short, on one line).
    Refused(String),
    /// Nothing Nimbra could read.
    BadAnswer,
    /// The sign-in could not be kept (the Keychain).
    NotKept,
}

/// Every app Nimbra knows on this system, by name. A webhook is not one: it is added with
/// its address (`add`).
pub fn apps() -> Vec<Arc<App>> {
    static APPS: LazyLock<Vec<Arc<App>>> = LazyLock::new(|| {
        let mut apps: Vec<Arc<App>> = SOURCES
            .iter()
            .filter_map(|(id, text)| read(id, text).ok())
            .filter(|app| app.is_here() && app.connect != Connect::Webhook)
            .map(Arc::new)
            .collect();
        apps.sort_by_key(|app| app.name.to_lowercase());
        apps
    });
    APPS.clone()
}

fn read(id: &str, text: &str) -> serde_json::Result<App> {
    let mut app: App = serde_json::from_str(text)?;
    app.id = id.to_string();
    Ok(app)
}

/// Made the first time the sign-ins are opened, so that a start of the app asks the Keychain
/// for them only where they were ever used.
const USED: &str = "integrations.used";

/// The sign-ins, if they were ever opened here. Blocking.
pub fn vault_if_used() -> Option<Arc<Vault>> {
    let used = cfg!(test) || crate::folders::data_file(USED)?.is_file();
    if used { vault().ok() } else { None }
}

/// The sign-ins, opened once. Blocking the first time (the Keychain).
#[cfg(not(test))]
pub fn vault() -> Result<Arc<Vault>, Fault> {
    static OPENED: Mutex<Option<Arc<Vault>>> = Mutex::new(None);
    let mut opened = OPENED.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(vault) = &*opened {
        return Ok(vault.clone());
    }
    let vault = Arc::new(Vault::open()?);
    if let Some(used) = crate::folders::data_file(USED) {
        let _ = std::fs::write(used, b"");
    }
    *opened = Some(vault.clone());
    Ok(vault)
}

#[cfg(test)]
thread_local! {
    /// The sign-ins of the test on this thread: none unless it sets them.
    pub static TEST_VAULT: std::cell::RefCell<Option<Arc<Vault>>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
pub fn vault() -> Result<Arc<Vault>, Fault> {
    TEST_VAULT.with_borrow(|vault| vault.clone().ok_or(Fault::NotKept))
}

impl App {
    /// Its icon's name (`ui::icon`): its logo, or an arrow for one added by its address.
    pub fn icon(&self) -> String {
        if self.id.starts_with(add::ADDED) {
            "external".into()
        } else {
            format!("app-{}", self.id)
        }
    }

    fn is_here(&self) -> bool {
        self.only
            .as_deref()
            .is_none_or(|os| os == std::env::consts::OS)
    }

    /// Whether an email can be sent to it. One that cannot only knows about senders.
    pub fn saves(&self) -> bool {
        !self.save.with.is_null()
    }

    /// Where the person makes what they paste to connect it. None for a sign-in in the browser.
    pub fn page(&self) -> Option<&str> {
        match &self.connect {
            Connect::Api(api) => Some(&api.page),
            Connect::Hook(hook) => Some(&hook.page),
            _ => None,
        }
    }

    /// What its token has to allow, in the app's own words.
    pub fn needs(&self) -> Option<&str> {
        match &self.connect {
            Connect::Api(api) => api.needs.as_deref(),
            _ => None,
        }
    }

    /// Whether there is nothing to sign in to: it is on this computer.
    pub fn is_local(&self) -> bool {
        matches!(self.connect, Connect::Open(_) | Connect::Reminders)
    }

    /// The entries of one of its choices, asked of the app, with what is picked in the ones
    /// before it. Blocking.
    pub fn picks(
        &self,
        choice: &Choice,
        email: &Email,
        picked: &BTreeMap<String, String>,
        vault: &Vault,
    ) -> Result<Vec<Pick>, Fault> {
        if self.connect == Connect::Reminders {
            return reminders::lists();
        }
        let forms = email.forms();
        let field = |name: &str| self.field(name, email, &forms, picked);
        let mut session = vault.session(self)?;
        let answer = session.call(
            std::slice::from_ref(&choice.tool),
            given(&fill::fill(&choice.with, &field)),
            &field,
        )?;
        Ok(list_in(&answer.data, &choice.items)
            .ok_or(Fault::BadAnswer)?
            .into_iter()
            .filter_map(|entry| {
                Some(Pick {
                    value: at_path(entry, &choice.value).and_then(words)?,
                    name: at_path(entry, &choice.name).and_then(words)?,
                })
            })
            .collect())
    }

    /// What `{name}` stands for: the email's, or what was picked.
    fn field<'a>(
        &self,
        name: &str,
        email: &'a Email,
        forms: &'a BTreeMap<&'static str, String>,
        picked: &'a BTreeMap<String, String>,
    ) -> &'a str {
        email
            .field(name)
            .or_else(|| forms.get(name).map(String::as_str))
            .or_else(|| picked.get(name).map(String::as_str))
            .unwrap_or_default()
    }

    /// Saves `email` there, with what was picked by the choices' ids. Blocking. Never tried
    /// again by itself once sent: the app may have it though its answer was lost.
    pub fn save(
        &self,
        email: &Email,
        picked: &BTreeMap<String, String>,
        vault: &Vault,
    ) -> Result<Saved, Fault> {
        let mut email = email.clone();
        if let Some(most) = self.save.most {
            cut(&mut email.text, most);
        }
        let forms = email.forms();
        let field = |name: &str| self.field(name, &email, &forms, picked);
        let with = fill::fill(&self.save.with, &field);
        match &self.connect {
            Connect::Mcp(_) | Connect::Api(_) => {
                let mut session = vault.session(self)?;
                let made = session.call(&self.save.tools, given(&with), &field)?;
                let link = made.link().or_else(|| {
                    let page = self.save.page.as_ref()?;
                    page_at(page, |name| named(&made.data, name))
                });
                let Some(then) = &self.save.then else {
                    return Ok(Saved::There(link));
                };
                // What was made is there whatever becomes of the rest: never an error, which
                // would have it made twice.
                let Some(id) = made_id(&made.data) else {
                    return Ok(Saved::Partly(link));
                };
                let field = |name: &str| if name == "made" { &id } else { field(name) };
                let with = given(&fill::fill(&then.with, &field));
                Ok(match session.call(&then.tools, with, &field) {
                    Ok(_) => Saved::There(link),
                    Err(_) => Saved::Partly(link),
                })
            }
            Connect::Open(address) => open_link(address, &with).map(Saved::Open),
            Connect::Reminders => reminders::add(&with).map(|()| Saved::There(None)),
            Connect::Webhook | Connect::Hook(_) => {
                let address = vault.address(&self.id)?.ok_or(Fault::SignedOut)?;
                mcp::post_json(&address, &with)?;
                Ok(Saved::There(None))
            }
        }
    }

    /// What the app has about whoever is at `address`: nothing for someone it does not know.
    /// Blocking.
    pub fn about(&self, address: &str, vault: &Vault) -> Result<Known, Fault> {
        let Some(mut about) = self.about.as_ref() else {
            return Ok(Known::default());
        };
        let email = Email {
            from: address.into(),
            ..Email::default()
        };
        let (none, mut found) = (BTreeMap::new(), BTreeMap::new());
        let mut session = vault.session(self)?;
        for step in &about.first {
            let answer = {
                let field = |name: &str| self.field(name, &email, &none, &found);
                let with = given(&fill::fill(&step.with, &field));
                session.call(std::slice::from_ref(&step.tool), with, &field)?
            };
            let list = list_in(&answer.data, &step.items).ok_or(Fault::BadAnswer)?;
            let Some(entry) = list.first() else {
                return Ok(Known::default());
            };
            for (id, path) in &step.take {
                let value = match at_path(entry, path) {
                    Some(Value::Bool(yes)) => Some(yes.to_string()),
                    value => value.and_then(words),
                };
                let value = value.ok_or(Fault::BadAnswer)?;
                found.insert(id.clone(), value);
            }
        }
        let page = about
            .page
            .as_ref()
            .and_then(|page| page_at(page, |name| found.get(name).cloned()));
        let field = |name: &str| self.field(name, &email, &none, &found);
        loop {
            let with = given(&fill::fill(&about.with, &field));
            let answer = session.call(std::slice::from_ref(&about.tool), with, &field)?;
            let list = list_in(&answer.data, &about.items).ok_or(Fault::BadAnswer)?;
            let mut facts: Vec<Fact> = list
                .into_iter()
                .filter(|entry| about.is_on(entry, address))
                .filter_map(|entry| about.fact(entry))
                .collect();
            match &about.or {
                Some(or) if facts.is_empty() => about = or,
                _ => {
                    // One in no known state is before the ones that are over.
                    facts.sort_by_key(|fact| fact.state.unwrap_or(State::Todo));
                    facts.truncate(MOST_FACTS);
                    return Ok(Known { facts, page });
                }
            }
        }
    }
}

impl About {
    fn is_on(&self, entry: &Value, address: &str) -> bool {
        self.only.as_ref().is_none_or(|path| {
            let text = at_path(entry, path).and_then(Value::as_str);
            text.is_some_and(|text| has_address(text, address))
        })
    }

    fn fact(&self, entry: &Value) -> Option<Fact> {
        let word = |path: &String| at_path(entry, path).and_then(words);
        let shown = |template: &Option<String>| {
            let mut text = template.clone()?;
            // Each `{path}` in turn, the entry's own.
            for name in fill::names(&Value::String(text.clone())) {
                text = text.replace(&format!("{{{name}}}"), &word(&name).unwrap_or_default());
            }
            Some(mcp::shown(&text)).filter(|text| !text.is_empty())
        };
        // Seconds since 1970, as Stripe's are.
        let when = |path: &String| at_path(entry, path)?.as_i64()?.checked_mul(1000);
        let amount = self.amount.as_ref();
        let sum = amount.and_then(|amount| {
            let times = amount.times.as_ref().and_then(word);
            let times: f64 = times.and_then(|n| n.parse().ok()).unwrap_or(1.);
            let value: f64 = word(&amount.value)?.parse().ok()?;
            let currency = word(&amount.currency).unwrap_or_default();
            Some(money(value * times, &currency, amount.cents))
        });
        let title = match &self.title {
            Some(_) => shown(&self.title)?,
            None => {
                sum.as_ref()?;
                String::new()
            }
        };
        let ends = self.ends.as_ref().and_then(|path| at_path(entry, path));
        Some(Fact {
            title,
            detail: shown(&self.detail).unwrap_or_default(),
            state: self
                .state
                .as_ref()
                .and_then(word)
                .and_then(|w| State::of(&w)),
            amount: sum,
            every: amount
                .and_then(|amount| amount.every.as_ref())
                // Every third month is not a price by the month.
                .filter(|(_, count)| word(count).is_none_or(|n| n == "1"))
                .and_then(|(unit, _)| serde_json::from_value(at_path(entry, unit)?.clone()).ok()),
            next: self
                .next
                .iter()
                .find_map(when)
                .filter(|_| ends.and_then(Value::as_bool) != Some(true)),
            last: self.last.as_ref().and_then(when),
            link: self
                .url
                .as_ref()
                .and_then(word)
                .and_then(|url| mcp::web(&url)),
        })
    }
}

/// Whether `text` has `address` in it, whole: not as a part of a longer one.
fn has_address(text: &str, address: &str) -> bool {
    let (text, address) = (text.to_lowercase(), address.to_lowercase());
    let inside = |c: char| c.is_alphanumeric() || "_%+-".contains(c);
    text.match_indices(&address).any(|(at, _)| {
        let mut before = text[..at].chars().rev();
        let mut after = text[at + address.len()..].chars();
        let starts = before
            .next()
            .is_none_or(|c| !inside(c) && (c != '.' || !before.next().is_some_and(inside)));
        let ends = after
            .next()
            .is_none_or(|c| !inside(c) && (c != '.' || !after.next().is_some_and(inside)));
        starts && ends
    })
}

/// `cents`: the value counts the currency's smallest coin, as Stripe's do.
fn money(value: f64, currency: &str, cents: bool) -> Money {
    let currency = currency.to_uppercase();
    let value = if cents && has_cents(&currency) {
        value / 100.
    } else {
        value
    };
    Money { value, currency }
}

/// Whether a currency, by its code, has a coin smaller than one.
pub fn has_cents(currency: &str) -> bool {
    const NONE: [&str; 16] = [
        "BIF", "CLP", "DJF", "GNF", "JPY", "KMF", "KRW", "MGA", "PYG", "RWF", "UGX", "VND", "VUV",
        "XAF", "XOF", "XPF",
    ];
    !NONE.contains(&currency)
}

/// The web address `page` makes with what `find` gives for each `{name}`: none when one is
/// missing, or is more than an id.
fn page_at(page: &str, find: impl Fn(&str) -> Option<String>) -> Option<String> {
    let mut at = page.to_string();
    for name in fill::names(&Value::String(at.clone())) {
        let id = find(&name)?;
        if !id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_".contains(c))
        {
            return None;
        }
        at = at.replace(&format!("{{{name}}}"), &id);
    }
    mcp::web(&at)
}

/// The first value called `name` in an answer, the outermost first.
fn named(data: &Value, name: &str) -> Option<String> {
    match data {
        Value::Object(entries) => entries
            .get(name)
            .and_then(words)
            .or_else(|| entries.values().find_map(|value| named(value, name))),
        Value::Array(items) => items.iter().find_map(|item| named(item, name)),
        _ => None,
    }
}

/// `text` cut to `most` characters, saying so.
pub fn cut(text: &mut String, most: usize) {
    if text.chars().count() > most {
        *text = text.chars().take(most.saturating_sub(1)).collect();
        text.push('…');
    }
}

/// The list called `name` in an answer, wherever it is there, every one of them where there
/// are more (the lists of each folder). An answer that is but a list needs no name.
fn list_in<'a>(data: &'a Value, name: &str) -> Option<Vec<&'a Value>> {
    fn look<'a>(data: &'a Value, name: &str, found: &mut Option<Vec<&'a Value>>) {
        match data {
            Value::Object(entries) => match entries.get(name) {
                Some(Value::Array(list)) => found.get_or_insert_default().extend(list),
                _ => entries.values().for_each(|value| look(value, name, found)),
            },
            Value::Array(items) => items.iter().for_each(|item| look(item, name, found)),
            _ => {}
        }
    }
    let mut found = None;
    if !name.is_empty() {
        look(data, name, &mut found);
    }
    found.or_else(|| match data {
        Value::Array(list) => Some(list.iter().collect()),
        // As MCP wraps a list: `{"result": […]}`.
        Value::Object(entries) if entries.len() == 1 => {
            Some(entries.values().next()?.as_array()?.iter().collect())
        }
        _ => None,
    })
}

/// `price.0.amount` in `data`.
fn at_path<'a>(data: &'a Value, path: &str) -> Option<&'a Value> {
    path.split('.').try_fold(data, |data, part| match data {
        Value::Array(items) => items.get(part.parse::<usize>().ok()?),
        _ => data.get(part),
    })
}

/// The id of what was just made: the first there is in the answer.
fn made_id(data: &Value) -> Option<String> {
    match data {
        Value::Object(entries) => ["id", "item_id", "itemId"]
            .iter()
            .find_map(|key| entries.get(*key).and_then(words))
            .or_else(|| entries.values().find_map(made_id)),
        Value::Array(items) => items.iter().find_map(made_id),
        _ => None,
    }
}

/// A tool's arguments: always an object.
fn given(with: &Value) -> Value {
    if with.is_object() {
        with.clone()
    } else {
        Value::Object(Default::default())
    }
}

/// A value to show or send back: a string, or a number as one.
fn words(value: &Value) -> Option<String> {
    match value {
        Value::String(s) if !s.is_empty() => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

/// `address` with `with`'s fields as its query, spaces as `%20`: apps read a `+` as a plus.
fn open_link(address: &str, with: &Value) -> Result<String, Fault> {
    let mut url = url::Url::parse(address).map_err(|_| Fault::BadAddress)?;
    for (key, value) in with.as_object().into_iter().flatten() {
        if let Some(value) = words(value) {
            url.query_pairs_mut().append_pair(key, &value);
        }
    }
    // A plus of the email's own is `%2B` by now: any left is a space.
    let query = url.query().map(|q| q.replace('+', "%20"));
    url.set_query(query.as_deref());
    Ok(url.into())
}
