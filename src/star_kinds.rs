//! The kinds of star: six colours and six marks, as Gmail has. A conversation has one at
//! most. The mail server only ever knows a plain star; which kind it is stays on this
//! computer, encrypted in an app-wide store of its own (`Store::open_shared`), by account
//! and thread. A star with no kind kept (starred in another app) is a yellow one.
//! Settings › Reading › Stars says which are in use, and in what order (`InUse`).

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use gpui::{Hsla, SharedString};
use serde::{Deserialize, Serialize};

use nimbra_core::mailstore::{self, MailStore};
use nimbra_core::query::{Group, Query, Term, What};

use crate::data::Row;
use crate::mail::{Client, Summary, message_row, message_row_id, thread_of_row};
use crate::store::Store;
use crate::theme::Theme;

/// The record the kinds are kept under.
const RECORD: &str = "star-kinds";
/// A click (or S) this soon after the last goes on to the next star in use; later, it takes
/// the star off.
pub const CYCLE_WITHIN: Duration = Duration::from_millis(1500);
/// A star given this lately is not looked for on the server (`tidy`): it may not be there yet.
const SETTLED_MS: i64 = 10 * 60 * 1000;
/// How long a search for a kind looks through mail for one page of what it finds: what is
/// left is looked through as the next.
const SEARCH_FOR: Duration = Duration::from_secs(8);
const SEARCH_PAGE: usize = 100;

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum StarKind {
    #[default]
    Yellow,
    Orange,
    Red,
    Purple,
    Blue,
    Green,
    Important,
    Next,
    Attention,
    Done,
    Info,
    Question,
}

impl StarKind {
    pub const ALL: [StarKind; 12] = [
        StarKind::Yellow,
        StarKind::Orange,
        StarKind::Red,
        StarKind::Purple,
        StarKind::Blue,
        StarKind::Green,
        StarKind::Important,
        StarKind::Next,
        StarKind::Attention,
        StarKind::Done,
        StarKind::Info,
        StarKind::Question,
    ];

    pub fn name(self) -> SharedString {
        match self {
            StarKind::Yellow => t!("stars-yellow"),
            StarKind::Orange => t!("stars-orange"),
            StarKind::Red => t!("stars-red"),
            StarKind::Purple => t!("stars-purple"),
            StarKind::Blue => t!("stars-blue"),
            StarKind::Green => t!("stars-green"),
            StarKind::Important => t!("stars-important"),
            StarKind::Next => t!("stars-next"),
            StarKind::Attention => t!("stars-attention"),
            StarKind::Done => t!("stars-done"),
            StarKind::Info => t!("stars-info"),
            StarKind::Question => t!("stars-question"),
        }
    }

    /// Its icon, drawn in `color`.
    pub fn icon(self) -> &'static str {
        match self {
            StarKind::Important | StarKind::Attention => "star-bang",
            StarKind::Next => "star-next",
            StarKind::Done => "star-check",
            StarKind::Info => "star-info",
            StarKind::Question => "star-question",
            _ => crate::flags::icon("star-fill"),
        }
    }

    /// Its colour, in Mono too: it is what tells one from another.
    pub fn color(self, t: &Theme) -> Hsla {
        let (dark, light) = match self {
            // Apart from the orange one, which the theme's amber is too near.
            StarKind::Yellow | StarKind::Attention => (0xf4c430, 0xe3a600),
            StarKind::Orange | StarKind::Next => (0xf2994a, 0xdd7412),
            StarKind::Red | StarKind::Important => (0xeb5757, 0xd64545),
            StarKind::Purple | StarKind::Question => (0xb07cf2, 0x8e55dd),
            StarKind::Blue | StarKind::Info => (0x5b9cf2, 0x3579e0),
            StarKind::Green | StarKind::Done => (0x4cc38a, 0x2a9d64),
        };
        gpui::rgb(if t.dark { dark } else { light }).into()
    }

    /// What finds it in a search, whichever the mark is (`flags`): a colored one as a star or
    /// a flag, another by its name here or Gmail's.
    pub fn search_words(self) -> [&'static str; 2] {
        match self {
            StarKind::Yellow => ["has:yellow-star", "has:yellow-flag"],
            StarKind::Orange => ["has:orange-star", "has:orange-flag"],
            StarKind::Red => ["has:red-star", "has:red-flag"],
            StarKind::Purple => ["has:purple-star", "has:purple-flag"],
            StarKind::Blue => ["has:blue-star", "has:blue-flag"],
            StarKind::Green => ["has:green-star", "has:green-flag"],
            StarKind::Important => ["has:important", "has:red-bang"],
            StarKind::Next => ["has:next-up", "has:orange-guillemet"],
            StarKind::Attention => ["has:attention", "has:yellow-bang"],
            StarKind::Done => ["has:done", "has:green-check"],
            StarKind::Info => ["has:info", "has:blue-info"],
            StarKind::Question => ["has:question", "has:purple-question"],
        }
    }
}

/// The stars in use, in the order clicks go through them: never none, and each once.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Vec<serde_json::Value>", into = "Vec<StarKind>")]
pub struct InUse {
    kinds: [StarKind; StarKind::ALL.len()],
    len: usize,
}

impl Default for InUse {
    fn default() -> Self {
        InUse::of([StarKind::Yellow])
    }
}

impl InUse {
    pub fn of(kinds: impl IntoIterator<Item = StarKind>) -> InUse {
        let mut in_use = InUse {
            kinds: Default::default(),
            len: 0,
        };
        for kind in kinds {
            if !in_use.has(kind) {
                in_use.kinds[in_use.len] = kind;
                in_use.len += 1;
            }
        }
        // With none, the yellow one, which the rest of `kinds` already is.
        in_use.len = in_use.len.max(1);
        in_use
    }

    pub fn list(&self) -> &[StarKind] {
        &self.kinds[..self.len]
    }

    pub fn has(&self, kind: StarKind) -> bool {
        self.list().contains(&kind)
    }

    /// The one a plain Star gives.
    pub fn first(&self) -> StarKind {
        self.kinds[0]
    }

    /// Whether there is one to choose.
    pub fn several(&self) -> bool {
        self.len > 1
    }

    /// Those not in use, in their usual order.
    pub fn rest(&self) -> Vec<StarKind> {
        let all = StarKind::ALL.into_iter();
        all.filter(|kind| !self.has(*kind)).collect()
    }

    /// With `kind` at place `to`: the others make room.
    pub fn moved(self, kind: StarKind, to: usize) -> InUse {
        let mut list = self.list().to_vec();
        list.retain(|k| *k != kind);
        list.insert(to.min(list.len()), kind);
        InUse::of(list)
    }

    /// Without `kind`, unless it is the only one.
    pub fn without(self, kind: StarKind) -> InUse {
        if self.list() == [kind] {
            return self;
        }
        InUse::of(self.list().iter().copied().filter(|k| *k != kind))
    }

    /// What a click makes of the star `now` (None: not starred): the first one, or none, or
    /// with the last click only just before (`quick`) the next, and none after the last.
    pub fn clicked(&self, now: Option<StarKind>, quick: bool) -> Option<StarKind> {
        let Some(now) = now else {
            return Some(self.first());
        };
        if !quick {
            return None;
        }
        let at = self.list().iter().position(|k| *k == now)?;
        self.list().get(at + 1).copied()
    }
}

/// A star a later version added is left out, and the others stay.
impl From<Vec<serde_json::Value>> for InUse {
    fn from(list: Vec<serde_json::Value>) -> Self {
        InUse::of(
            list.into_iter()
                .filter_map(|kind| serde_json::from_value(kind).ok()),
        )
    }
}

impl From<InUse> for Vec<StarKind> {
    fn from(in_use: InUse) -> Self {
        in_use.list().to_vec()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Given {
    kind: StarKind,
    at_ms: i64,
}

/// Every kind kept: by account id, then by thread id, then by message id, for a list of
/// messages (`message_row`), or "" for the whole conversation.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Kinds(HashMap<String, HashMap<String, HashMap<String, Given>>>);

/// A row's thread, and its message when it is a message's row.
fn split(id: &str) -> (&str, &str) {
    message_row(id).unwrap_or((id, ""))
}

impl Kinds {
    /// The kind of the star on the row `id`. A message's is its conversation's unless it was
    /// given its own; a conversation's, the last one given to a message in it.
    pub fn get(&self, account: &str, id: &str) -> StarKind {
        let (thread, message) = split(id);
        let Some(given) = self.0.get(account).and_then(|threads| threads.get(thread)) else {
            return StarKind::Yellow;
        };
        given
            .get(message)
            .or_else(|| match message {
                "" => given.values().max_by_key(|g| g.at_ms),
                _ => given.get(""),
            })
            .map_or(StarKind::Yellow, |g| g.kind)
    }

    /// Gives the row's star a kind, or forgets it with the star (None). Whether it changed.
    pub fn set(&mut self, account: &str, id: &str, kind: Option<StarKind>, at_ms: i64) -> bool {
        let (thread, message) = split(id);
        let threads = self.0.entry(account.to_string()).or_default();
        let was = threads.get(thread).cloned().unwrap_or_default();
        let mut given = was.clone();
        if message.is_empty() {
            // The whole conversation's: none of its messages has its own any more.
            given.clear();
        }
        match kind {
            // As a star with nothing kept is.
            Some(StarKind::Yellow) if given.is_empty() => {}
            Some(kind) => {
                given.insert(message.to_string(), Given { kind, at_ms });
            }
            None => {
                given.remove(message);
            }
        }
        let same = given.len() == was.len()
            && given
                .iter()
                .all(|(m, g)| was.get(m).is_some_and(|w| w.kind == g.kind));
        if same {
            // Nothing to write.
        } else if given.is_empty() {
            threads.remove(thread);
        } else {
            threads.insert(thread.to_string(), given);
        }
        self.0.retain(|_, threads| !threads.is_empty());
        !same
    }

    /// The account's rows with a kind of their own, each with it, and those given before
    /// `before_ms` only.
    fn rows(&self, account: &str, before_ms: i64) -> Vec<(String, StarKind)> {
        let threads = self.0.get(account).into_iter().flatten();
        threads
            .flat_map(|(thread, given)| {
                given.iter().map(move |(message, g)| {
                    let id = match message.as_str() {
                        "" => thread.clone(),
                        message => message_row_id(thread, message),
                    };
                    (id, *g)
                })
            })
            .filter(|(_, g)| g.at_ms < before_ms)
            .map(|(id, g)| (id, g.kind))
            .collect()
    }

    /// The account's kinds on conversations that have another id `now`
    /// (`Provider::threads_now`), moved to it. Whether any moved.
    fn moved(&mut self, account: &str, now: &HashMap<String, String>) -> bool {
        let Some(threads) = self.0.get_mut(account) else {
            return false;
        };
        let mut moving: Vec<(String, HashMap<String, Given>)> = threads
            .keys()
            .filter_map(|id| Some((id.clone(), now.get(id)?.clone())))
            .collect::<Vec<_>>()
            .into_iter()
            .filter(|(was, to)| was != to)
            .filter_map(|(was, to)| Some((to, threads.remove(&was)?)))
            .collect();
        moving.sort_by(|a, b| a.0.cmp(&b.0));
        let changed = !moving.is_empty();
        for (to, given) in moving {
            merge_given(threads.entry(to).or_default(), given);
        }
        changed
    }

    /// For a backup, by their accounts' addresses (`accounts`: id and address): an account
    /// has another id on another computer.
    pub fn for_backup<'a>(&self, accounts: impl Iterator<Item = (&'a str, &'a str)>) -> Kinds {
        Kinds(
            accounts
                .filter_map(|(id, address)| {
                    Some((address.trim().to_lowercase(), self.0.get(id)?.clone()))
                })
                .collect(),
        )
    }

    /// A backup's (`for_backup`) by the ids `accounts` have here, without those of an
    /// account that is not here.
    pub fn by_ids<'a>(mut self, accounts: impl Iterator<Item = (&'a str, &'a str)>) -> Kinds {
        Kinds(
            accounts
                .filter_map(|(id, address)| {
                    Some((
                        id.to_string(),
                        self.0.remove(&address.trim().to_lowercase())?,
                    ))
                })
                .collect(),
        )
    }

    /// Adds `from`'s (a backup's): of two on one conversation, the later given stays.
    /// Whether any changed.
    fn merge(&mut self, from: Kinds) -> bool {
        let was = self.clone();
        for (account, threads) in from.0 {
            let here = self.0.entry(account).or_default();
            for (thread, given) in threads {
                merge_given(here.entry(thread).or_default(), given);
            }
        }
        *self != was
    }
}

/// Adds `from` to `here`, the later given staying.
fn merge_given(here: &mut HashMap<String, Given>, from: HashMap<String, Given>) {
    for (message, given) in from {
        if here.get(&message).is_none_or(|was| was.at_ms < given.at_ms) {
            here.insert(message, given);
        }
    }
}

struct Kept {
    store: Option<Arc<Store>>,
    kinds: Kinds,
}

/// None until read from the store (`load`).
static KEPT: Mutex<Option<Kept>> = Mutex::new(None);

fn kept<T>(f: impl FnOnce(&mut Option<Kept>) -> T) -> T {
    f(&mut KEPT.lock().unwrap_or_else(PoisonError::into_inner))
}

/// Reads the kinds from their store, once, as `notes::load`. Blocking (the keychain): off
/// the main thread. Test copies and screenshots keep theirs in memory only.
pub fn load() {
    if kept(|k| k.is_some()) {
        return;
    }
    let store = (crate::window_frame::kept() && !cfg!(test))
        .then(|| Store::open_shared(RECORD).ok().map(Arc::new))
        .flatten();
    let kinds = store
        .as_ref()
        .and_then(|s| s.load::<Kinds>(RECORD))
        .unwrap_or_default();
    kept(|k| {
        k.get_or_insert(Kept { store, kinds });
    });
    crate::integration::post(crate::integration::Event::Stars);
}

/// Every kind; None before they are read.
pub fn read<T>(f: impl FnOnce(&Kinds) -> T) -> Option<T> {
    kept(|k| k.as_ref().map(|k| f(&k.kinds)))
}

/// The kind of the star on a row, for a row that has one.
pub fn get(account: &str, id: &str) -> StarKind {
    read(|kinds| kinds.get(account, id)).unwrap_or_default()
}

/// Gives the stars of `rows` (account and id) a kind, or forgets it with the stars; every
/// window shows it.
pub fn set<'a>(rows: impl IntoIterator<Item = (&'a str, &'a str)>, kind: Option<StarKind>) {
    let at_ms = crate::when::now_ms();
    change(|kinds| {
        rows.into_iter().fold(false, |any, (account, id)| {
            kinds.set(account, id, kind, at_ms) || any
        })
    });
}

/// A backup's, added to these.
pub fn restore(from: Kinds) {
    change(|kinds| kinds.merge(from));
}

/// Lets go of a removed account's.
pub fn forget_account(account: &str) {
    change(|kinds| kinds.0.remove(account).is_some());
}

/// Changes the kinds with `f` and, if it did, keeps them and shows them in every window.
fn change(f: impl FnOnce(&mut Kinds) -> bool) -> bool {
    let changed = kept(|k| {
        let k = k.as_mut()?;
        f(&mut k.kinds).then(|| (k.store.clone(), k.kinds.clone()))
    });
    let Some((store, kinds)) = changed else {
        return false;
    };
    if let Some(store) = store {
        store.save_soon(RECORD, kinds);
    }
    crate::integration::post(crate::integration::Event::Stars);
    true
}

/// Moves the kinds on conversations `client` knows by another id now to it, as
/// `notes::follow`. Off the main thread.
pub fn follow(client: &Client, account: &str) {
    let ids: Vec<String> = read(|kinds| {
        let threads = kinds.0.get(account).into_iter().flat_map(HashMap::keys);
        threads.cloned().collect()
    })
    .unwrap_or_default();
    if ids.is_empty() {
        return;
    }
    let now = client.threads_now(&ids);
    if !now.is_empty() {
        change(|kinds| kinds.moved(account, &now));
    }
}

/// Whether a conversation is one Starred lists.
fn listed(summary: &Summary) -> bool {
    let away = |l: &String| l == "TRASH" || l == "SPAM";
    summary.starred && !summary.labels.iter().any(away)
}

/// Asks the account about the conversations with a kind: those no longer starred (the star
/// was taken off in another app) or gone lose it. Answers the kinds of those Starred lists.
/// `waiting`: rows with a change still on its way, left as they are. Blocking (network).
pub fn tidy(client: &Client, account: &str, waiting: &HashSet<String>) -> Vec<StarKind> {
    follow(client, account);
    let now = crate::when::now_ms();
    let rows = read(|kinds| kinds.rows(account, i64::MAX)).unwrap_or_default();
    if rows.is_empty() {
        return Vec::new();
    }
    let ids: Vec<String> = rows.iter().map(|(id, _)| id.clone()).collect();
    let Ok(found) = client.summaries(&ids, false) else {
        return rows.into_iter().map(|(_, kind)| kind).collect();
    };
    let settled: HashSet<String> = read(|kinds| kinds.rows(account, now - SETTLED_MS))
        .unwrap_or_default()
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    let gone = |id: &String| settled.contains(id) && !waiting.contains(thread_of_row(id));
    let mut there = Vec::new();
    let mut over = Vec::new();
    for ((id, kind), summary) in rows.into_iter().zip(found) {
        if summary.as_ref().is_some_and(listed) {
            there.push(kind);
        } else if summary.is_none_or(|s| !s.starred) && gone(&id) {
            over.push(id);
        }
    }
    if !over.is_empty() {
        change(|kinds| {
            // Not one given again meanwhile.
            let still: HashSet<String> = kinds
                .rows(account, now - SETTLED_MS)
                .into_iter()
                .map(|(id, _)| id)
                .collect();
            let mut changed = false;
            for id in over.iter().filter(|id| still.contains(*id)) {
                changed |= kinds.set(account, id, None, now);
            }
            changed
        });
    }
    there
}

/// A search with words for kinds of star, which no server knows: taken apart into searches
/// a server can answer, each for the conversations with some of the stars.
#[derive(Clone, Debug, PartialEq)]
pub struct Asks(Vec<Part>);

/// What the server is asked (`query`), and the stars that what it finds may have here
/// (`None`: no star). No star is in two parts.
#[derive(Clone, Debug, PartialEq)]
struct Part {
    stars: Vec<Option<StarKind>>,
    query: String,
}

/// Where the next page of a search for stars starts (`Asks::page`): this, then each part's.
const NEXT: &str = "stars:";

impl Asks {
    /// None for a search with no such word.
    pub fn of(text: &str) -> Option<Asks> {
        if !text.to_ascii_lowercase().contains("has:") {
            return None;
        }
        let query = Query::parse_with(text, &crate::when::date_words()).ok()?;
        if !query.terms().any(|term| asked(term).is_some()) {
            return None;
        }
        // What is left to ask of a conversation with each star, those with the same together.
        let mut left: Vec<(Query, Vec<Option<StarKind>>)> = Vec::new();
        let kinds = StarKind::ALL.into_iter().map(Some);
        for star in std::iter::once(None).chain(kinds) {
            let Some(rest) = without_stars(&query, star) else {
                continue;
            };
            match left.iter_mut().find(|(query, _)| *query == rest) {
                Some((_, stars)) => stars.push(star),
                None => left.push((rest, vec![star])),
            }
        }
        let mut parts = Vec::new();
        for (rest, stars) in left {
            let (with, none): (Vec<_>, Vec<_>) = stars.into_iter().partition(Option::is_some);
            // Any star or none: only the rest is asked, when there is any.
            if !with.is_empty() && !none.is_empty() && !rest.is_empty() {
                let stars = [none, with].concat();
                let query = rest.to_string();
                parts.push(Part { stars, query });
                continue;
            }
            for (stars, word) in [(with, "is:starred"), (none, "-is:starred")] {
                if !stars.is_empty() {
                    let query = format!("{word} {rest}").trim_end().to_string();
                    parts.push(Part { stars, query });
                }
            }
        }
        Some(Asks(parts))
    }

    /// What the rest of the search asks of a row of `account`, starred or not. None: its
    /// star is not one asked for.
    pub fn rest(&self, account: &str, id: &str, starred: bool) -> Option<&str> {
        let star = starred.then(|| get(account, id));
        let part = self.0.iter().find(|part| part.stars.contains(&star))?;
        Some(&part.query)
    }

    /// A page of the conversations of `account` it finds (with `messages`, its messages one
    /// by one), newest first: about `count`, or fewer when few have those stars, and where
    /// the next page starts. Blocking (network).
    pub fn page(
        &self,
        client: &Client,
        account: &str,
        messages: bool,
        count: usize,
        from: Option<&str>,
    ) -> anyhow::Result<(Vec<Summary>, Option<String>)> {
        follow(client, account);
        // Each part's own next page: "" its first, None once it is over.
        let mut next: Vec<Option<String>> = from
            .and_then(|from| serde_json::from_str(from.strip_prefix(NEXT)?).ok())
            .filter(|next: &Vec<_>| next.len() == self.0.len())
            .unwrap_or_else(|| vec![Some(String::new()); self.0.len()]);
        let began = std::time::Instant::now();
        let mut found = Vec::new();
        let mut size = count;
        loop {
            for (part, next) in self.0.iter().zip(&mut next) {
                let Some(from) = next.take() else {
                    continue;
                };
                let rows = if let Some(ids) = part.known(account).filter(|_| !messages) {
                    let rows = client.summaries(&ids, false)?;
                    rows.into_iter().flatten().filter(listed).collect()
                } else {
                    let (view, query) = (crate::mail::View::Search, Some(part.query.as_str()));
                    let from = Some(from.as_str()).filter(|from| !from.is_empty());
                    let (rows, more) = if messages {
                        client.messages_page(view, query, size, from)?
                    } else {
                        client.threads_page(view, query, size, from)?
                    };
                    *next = more;
                    rows
                };
                found.extend(rows.into_iter().filter(|s: &Summary| {
                    let star = s.starred.then(|| get(account, &s.id));
                    part.stars.contains(&star)
                }));
            }
            let over = next.iter().all(Option::is_none);
            if over || found.len() >= count || began.elapsed() > SEARCH_FOR {
                found.sort_by_key(|s| std::cmp::Reverse(s.timestamp_ms));
                let next = (!over)
                    .then(|| serde_json::to_string(&next))
                    .transpose()?
                    .map(|next| format!("{NEXT}{next}"));
                return Ok((found, next));
            }
            // Few of those had the star: more at a time.
            size = SEARCH_PAGE;
        }
    }
}

/// How many rows a search for stars reads of the kept mail at a time.
const KEPT_PAGE: usize = 200;

impl Asks {
    /// What the mail kept on this computer has of it, offline too: rows of `account` in
    /// `db`, or with `messages` its messages. `read` makes a part's words a query, and
    /// `label` is as for `MailStore::search`. Without words to look for, only what is
    /// starred is found. Blocking (disk).
    pub fn kept(
        &self,
        db: &MailStore,
        account: &str,
        messages: bool,
        read: impl Fn(&str) -> Option<Query>,
        label: impl Fn(&str) -> Option<String>,
    ) -> Vec<Row> {
        let mut found = Vec::new();
        for part in &self.0 {
            if let Some(ids) = part.known(account).filter(|_| !messages) {
                let rows = ids.iter().filter_map(|id| db.thread(id).ok().flatten());
                found.extend(rows.filter(|row| row.starred));
                continue;
            }
            let any = part.query == "is:starred";
            let query = read(&part.query).filter(|query| !any && mailstore::can_search(query));
            if query.is_none() && !any {
                continue;
            }
            let mut after: Option<String> = None;
            loop {
                let from = after.as_deref();
                // The rows, and where the next ones start.
                let page = match &query {
                    Some(query) if messages => {
                        (db.search_messages(query, 10 * KEPT_PAGE, &label)).map(|rows| (rows, None))
                    }
                    Some(query) => match from {
                        Some(from) => db.search_after(query, KEPT_PAGE, &label, from),
                        None => db.search(query, KEPT_PAGE, &label),
                    }
                    .map(|rows| {
                        let last = rows.last().filter(|_| rows.len() == KEPT_PAGE);
                        let next = last.and_then(|row| row.id.clone());
                        (rows, next)
                    }),
                    None => {
                        let view = crate::mail::View::Starred;
                        db.page_of(view, None, from, KEPT_PAGE, messages)
                            .map(|page| {
                                (
                                    page.rows,
                                    page.cursor.filter(|_| !page.at_edge && !page.end),
                                )
                            })
                    }
                };
                let Ok((rows, next)) = page else {
                    break;
                };
                found.extend(rows.into_iter().filter(|row| {
                    let id = row.id.as_deref().unwrap_or_default();
                    part.stars.contains(&row.starred.then(|| get(account, id)))
                }));
                if next.is_none() || next == after {
                    break;
                }
                after = next;
            }
        }
        found
    }
}

impl Part {
    /// The conversations it finds, when only their star is asked for and each is kept here.
    fn known(&self, account: &str) -> Option<Vec<String>> {
        let kept = |star: &Option<StarKind>| star.is_some_and(|kind| kind != StarKind::Yellow);
        if self.query != "is:starred" || !self.stars.iter().all(kept) {
            return None;
        }
        let rows = read(|kinds| kinds.rows(account, i64::MAX)).unwrap_or_default();
        let mut ids: Vec<String> = rows
            .into_iter()
            .map(|(id, _)| thread_of_row(&id).to_string())
            .filter(|id| self.stars.contains(&Some(get(account, id))))
            .collect();
        ids.sort_unstable();
        ids.dedup();
        Some(ids)
    }
}

/// The kind of star a search word asks for.
fn asked(term: &Term) -> Option<StarKind> {
    let What::Gmail(word) = &term.what else {
        return None;
    };
    let word = word.to_ascii_lowercase();
    let mut all = StarKind::ALL.into_iter();
    all.find(|kind| kind.search_words().contains(&word.as_str()))
}

/// What `query` still asks of a conversation with this star. None: it can't be found.
fn without_stars(query: &Query, star: Option<StarKind>) -> Option<Query> {
    let mut left = Query::default();
    for group in &query.groups {
        let has = |term: &Term| asked(term).map(|kind| (star == Some(kind)) != term.not);
        if group.0.iter().any(|term| has(term) == Some(true)) {
            continue;
        }
        let rest = group.0.iter().filter(|term| has(term).is_none());
        let rest: Vec<Term> = rest.cloned().collect();
        if rest.is_empty() {
            return None;
        }
        left.groups.push(Group(rest));
    }
    Some(left)
}

#[cfg(test)]
mod tests {
    use super::StarKind::*;
    use super::*;

    #[test]
    fn quick_clicks_go_through_the_stars_in_use_and_a_later_one_takes_it_off() {
        let in_use = InUse::of([Yellow, Important, Info]);
        assert_eq!(in_use.clicked(None, false), Some(Yellow));
        assert_eq!(in_use.clicked(Some(Yellow), true), Some(Important));
        assert_eq!(in_use.clicked(Some(Important), true), Some(Info));
        assert_eq!(in_use.clicked(Some(Info), true), None);
        assert_eq!(in_use.clicked(None, true), Some(Yellow));
        assert_eq!(in_use.clicked(Some(Important), false), None);
        // One star in use: on and off, however quick.
        let one = InUse::default();
        assert_eq!(one.clicked(None, true), Some(Yellow));
        assert_eq!(one.clicked(Some(Yellow), true), None);
        // Given while it was in use: off.
        assert_eq!(one.clicked(Some(Info), true), None);
    }

    #[test]
    fn the_stars_in_use_are_never_none_and_each_is_there_once() {
        let one = InUse::default();
        assert_eq!(one.without(Yellow).list(), [Yellow]);
        let two = one.moved(Info, 0);
        assert_eq!(two.list(), [Info, Yellow]);
        assert_eq!(two.moved(Yellow, 0).list(), [Yellow, Info]);
        assert_eq!(two.moved(Info, usize::MAX).list(), [Yellow, Info]);
        assert_eq!(two.without(Yellow).list(), [Info]);
        assert_eq!(two.rest().len(), 10);
        assert_eq!(InUse::of(StarKind::ALL).rest(), []);
    }

    #[test]
    fn the_stars_in_use_are_kept_and_an_unknown_one_is_left_out() {
        let in_use = InUse::of([Info, Yellow]);
        let kept = serde_json::to_string(&in_use).unwrap();
        assert_eq!(kept, r#"["info","yellow"]"#);
        assert_eq!(serde_json::from_str::<InUse>(&kept).unwrap(), in_use);
        let later: InUse = serde_json::from_str(r#"["sparkle","info","info"]"#).unwrap();
        assert_eq!(later.list(), [Info]);
        let none: InUse = serde_json::from_str("[]").unwrap();
        assert_eq!(none, InUse::default());
    }

    #[test]
    fn a_kind_goes_with_its_star_and_yellow_is_what_is_not_kept() {
        let mut kinds = Kinds::default();
        assert_eq!(kinds.get("a", "t1"), Yellow);
        assert!(kinds.set("a", "t1", Some(Info), 1));
        assert!(!kinds.set("a", "t1", Some(Info), 2));
        assert_eq!(kinds.get("a", "t1"), Info);
        assert_eq!(kinds.get("b", "t1"), Yellow);
        assert!(kinds.set("a", "t1", None, 3));
        assert_eq!(kinds, Kinds::default());
        assert!(!kinds.set("a", "t1", Some(Yellow), 4));
        assert_eq!(kinds, Kinds::default());
    }

    #[test]
    fn a_message_has_its_conversations_kind_until_it_has_its_own() {
        let mut kinds = Kinds::default();
        let (one, two) = (message_row_id("t1", "m1"), message_row_id("t1", "m2"));
        kinds.set("a", "t1", Some(Info), 1);
        assert_eq!(kinds.get("a", &one), Info);
        kinds.set("a", &one, Some(Yellow), 2);
        assert_eq!((kinds.get("a", &one), kinds.get("a", &two)), (Yellow, Info));
        kinds.set("a", &two, Some(Done), 3);
        assert_eq!(kinds.get("a", "t1"), Info);
        // The conversation's again: for all of them.
        kinds.set("a", "t1", Some(Red), 4);
        assert_eq!((kinds.get("a", &one), kinds.get("a", &two)), (Red, Red));
        // Only a message's: the conversation shows it.
        kinds.set("a", "t1", None, 5);
        kinds.set("a", &two, Some(Done), 6);
        assert_eq!(kinds.get("a", "t1"), Done);
    }

    #[test]
    fn kinds_follow_a_conversation_and_a_backup() {
        let mut kinds = Kinds::default();
        kinds.set("a", "t1", Some(Info), 1);
        kinds.set("a", "t2", Some(Red), 2);
        let now = HashMap::from([("t1".into(), "g9".into()), ("t2".into(), "g9".into())]);
        assert!(kinds.moved("a", &now));
        assert_eq!((kinds.get("a", "g9"), kinds.get("a", "t1")), (Red, Yellow));
        assert!(!kinds.moved("a", &now), "once");

        let file = kinds.for_backup([("a", "Ana@Example.com ")].into_iter());
        let there = file.by_ids([("x", "ana@example.com"), ("y", "bo@example.com")].into_iter());
        assert_eq!(there.get("x", "g9"), Red);
        let mut here = Kinds::default();
        here.set("x", "g9", Some(Done), 9);
        assert!(!here.merge(there.clone()), "given here later");
        assert!(Kinds::default().merge(there));
    }

    #[test]
    fn a_search_for_stars_is_one_a_server_can_answer_for_each_star() {
        // Each part's query, and whether it takes: no star, yellow, Important, Info.
        let asks = |text: &str| -> Vec<(String, [bool; 4])> {
            let parts = Asks::of(text).unwrap().0.into_iter();
            parts
                .map(|part| {
                    let takes = [None, Some(Yellow), Some(Important), Some(Info)];
                    (part.query, takes.map(|star| part.stars.contains(&star)))
                })
                .collect()
        };
        let one = |query: &str, takes: [bool; 4]| (query.to_string(), takes);
        let important = [false, false, true, false];
        assert_eq!(
            asks("from:ana HAS:important roof"),
            [one("is:starred from:ana roof", important)]
        );
        assert_eq!(asks("has:red-bang"), [one("is:starred", important)]);
        // A flag's word is the star's, whichever the mark is.
        for color in ["yellow", "orange", "red", "purple", "blue", "green"] {
            let flag = Asks::of(&format!("has:{color}-flag roof"));
            assert!(flag.is_some(), "{color}");
            assert_eq!(flag, Asks::of(&format!("has:{color}-star roof")));
        }
        let either = [one("is:starred roof", [false, false, true, true])];
        assert_eq!(asks("(has:important OR has:info) roof"), either);
        assert_eq!(asks("{has:important has:info} roof"), either);
        // Left out: any other star, or none.
        let not_info = [true, true, true, false];
        assert_eq!(asks("roof -has:info"), [one("roof", not_info)]);
        assert_eq!(
            asks("-has:info"),
            [
                one("is:starred", [false, true, true, false]),
                one("-is:starred", [true, false, false, false])
            ]
        );
        // One with the star whatever it says, and the others by their words.
        assert_eq!(
            asks("has:important OR from:ana"),
            [
                one("from:ana", [true, true, false, true]),
                one("is:starred", important)
            ]
        );
        // A conversation has one star.
        assert_eq!(asks("has:important has:info"), []);
        for text in ["important is:starred", "has:attachment", "\"has:info\"", ""] {
            assert_eq!(Asks::of(text), None, "{text}");
        }
    }
}
