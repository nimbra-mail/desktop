//! What a change here does to mailboxes other than the one on screen, before their own
//! listing shows it: a thread starred shows in Starred at once, one moved to Trash or
//! Spam, archived or labelled shows there, and goes from where it left.
//!
//! A mailbox is shown from memory, from its store or freshly listed, and any of those can
//! be from before the change. So the changes are kept here and applied to each of them
//! (`apply`), until a fresh listing agrees with one or a while has passed.

use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use crate::data::Mail;
use crate::mail::View;

/// How long a change is applied for, at most: the listing has caught up long before.
const KEPT: Duration = Duration::from_secs(120);

/// A change, by the mailbox it is in or out of (its `base`: one account's Starred, or
/// every one's), the account and the thread. One each: a later change replaces it.
type Key = (View, String, String);

#[derive(Clone)]
struct Entry {
    /// The thread as it is now, when it went in; `None` when it went out. As `reflect`
    /// gives it: without its messages' text and HTML, which opening it reads again.
    mail: Option<Mail>,
    /// When it went out (`mail` is `None`), its newest message then if known: a newer
    /// message since means the thread is active again and should not be hidden by search.
    newest: Option<i64>,
    at: Instant,
    /// Applied until it is taken out, not only for `KEPT`: its server can't be reached, so
    /// no listing will have it (`hold`).
    held: bool,
    /// When it was made among the others, so they are applied in that order.
    order: u64,
}

/// Whether a thread was left read and starred, by what was done to it here.
#[derive(Clone)]
struct Mark {
    unread: bool,
    starred: bool,
    /// Its newest message then: a newer one is not read because those before it were.
    newest: i64,
    at: Instant,
}

#[derive(Clone, Default)]
pub struct Pending {
    entries: HashMap<Key, Entry>,
    /// By account and thread. For searches (`search`): other lists in memory are changed as
    /// the thread is.
    marks: HashMap<(String, String), Mark>,
    /// The mailboxes `entries` has had changes for: where to look for a thread (`each_row`),
    /// rather than through every change.
    views: HashSet<View>,
    made: u64,
}

impl Pending {
    fn put(
        &mut self,
        view: View,
        account: &str,
        thread: String,
        mail: Option<Mail>,
        newest: Option<i64>,
    ) {
        self.made += 1;
        let view = view.base();
        self.views.insert(view);
        self.entries.insert(
            (view, account.to_string(), thread),
            Entry {
                mail,
                newest,
                at: Instant::now(),
                held: false,
                order: self.made,
            },
        );
    }

    /// `mail` (of `account`) is now in `view`.
    pub fn add(&mut self, view: View, account: &str, mail: &Mail) {
        let Some(thread) = mail.id.clone() else {
            return;
        };
        self.put(view, account, thread, Some(mail.clone()), None);
    }

    /// `mail` (of `account`) was just read, starred or the opposite: as it is now.
    pub fn mark(&mut self, account: &str, mail: &Mail) {
        let Some(thread) = mail.id.clone() else {
            return;
        };
        let mark = Mark {
            unread: mail.unread,
            starred: mail.starred,
            newest: mail.timestamp_ms,
            at: Instant::now(),
        };
        self.marks.insert((account.to_string(), thread), mark);
    }

    /// Forgets any pending read/star mark for `thread` of `account`.
    pub fn forget_mark(&mut self, account: &str, thread: &str) {
        self.marks
            .remove(&(account.to_string(), thread.to_string()));
    }

    /// Applies the changes to what a search found. It reads the kept mail, which may not have
    /// them written yet: what was deleted here is taken out, unless it was found as deleted
    /// (looked for in Trash), `include_trash` holds for a thread moved to Trash, a newer
    /// message arrived since, or `keep` holds, and the rest shows as it was left.
    pub fn search(
        &self,
        mails: &mut Vec<Mail>,
        include_trash: bool,
        keep: impl Fn(&Mail) -> bool,
        account_of: impl Fn(&Mail) -> String,
    ) {
        self.search_at(Instant::now(), mails, include_trash, keep, account_of);
    }

    fn search_at(
        &self,
        now: Instant,
        mails: &mut Vec<Mail>,
        include_trash: bool,
        keep: impl Fn(&Mail) -> bool,
        account_of: impl Fn(&Mail) -> String,
    ) {
        let fresh = |entry: &&Entry| entry.held || now.saturating_duration_since(entry.at) < KEPT;
        mails.retain_mut(|mail| {
            let Some(thread) = mail.id.clone() else {
                return true;
            };
            let whose = (account_of(mail), thread);
            let mark = self.marks.get(&whose);
            if let Some(mark) = mark.filter(|mark| {
                now.saturating_duration_since(mark.at) < KEPT && mail.timestamp_ms <= mark.newest
            }) {
                mail.unread = mark.unread;
                mail.starred = mark.starred;
            }
            let (account, thread) = whose;
            let binned = mail.labels.iter().any(|l| l == "TRASH" || l == "SPAM");
            if binned || keep(mail) {
                return true;
            }
            let key = (View::AllMail, account, thread);
            let Some(entry) = self.entries.get(&key).filter(fresh) else {
                return true;
            };
            if entry.mail.is_some()
                || entry
                    .newest
                    .is_some_and(|newest| mail.timestamp_ms > newest)
            {
                return true;
            }
            if include_trash {
                let (_, account, thread) = key;
                let trashed = self
                    .entries
                    .get(&(View::Trash, account, thread))
                    .filter(fresh)
                    .is_some_and(|entry| entry.mail.is_some());
                if trashed {
                    return true;
                }
            }
            false
        });
    }

    /// What is pending for the thread (of `account`) in `view`, if anything, stays until it
    /// is taken out.
    pub fn hold(&mut self, view: View, account: &str, thread: &str) {
        let key = (view.base(), account.to_string(), thread.to_string());
        if let Some(entry) = self.entries.get_mut(&key) {
            entry.held = true;
        }
    }

    /// The thread (of `account`) is no longer in `view`.
    pub fn remove(&mut self, view: View, account: &str, thread: &str) {
        self.put(view, account, thread.to_string(), None, None);
    }

    /// The thread (of `account`) left `view` when its newest message was at `newest`.
    pub fn remove_at(&mut self, view: View, account: &str, thread: &str, newest: i64) {
        self.put(view, account, thread.to_string(), None, Some(newest));
    }

    /// The thread `from` (of `account`) is `to` now (a draft Gmail moved to another thread
    /// as it was saved): what is pending for it in `view` is for `to`, its row too.
    pub fn rename(&mut self, view: View, account: &str, from: &str, to: &str) {
        let view = view.base();
        self.forget(view, account, to);
        if let Some(mut entry) = self
            .entries
            .remove(&(view, account.to_string(), from.to_string()))
        {
            if let Some(mail) = &mut entry.mail {
                mail.id = Some(to.to_string());
            }
            self.entries
                .insert((view, account.to_string(), to.to_string()), entry);
        }
    }

    /// The thread (of `account`) as it is kept for each mailbox it went into, given to
    /// `each`.
    fn each_row(&mut self, account: &str, thread: &str, mut each: impl FnMut(&mut Mail)) {
        let mut key = (View::Inbox, account.to_string(), thread.to_string());
        for view in &self.views {
            key.0 = *view;
            let entry = self.entries.get_mut(&key);
            if let Some(mail) = entry.and_then(|entry| entry.mail.as_mut()) {
                each(mail);
            }
        }
    }

    /// The thread (of `account`) is read and starred as `now` is, wherever it is kept.
    pub fn show_as(&mut self, account: &str, thread: &str, now: &Mail) {
        self.each_row(account, thread, |mail| {
            mail.starred = now.starred;
            mail.unread = now.unread;
        });
    }

    /// The thread (of `account`) as it is kept for a mailbox it went into, if any.
    pub fn row_of(&mut self, account: &str, thread: &str) -> Option<Mail> {
        let mut row = None;
        self.each_row(account, thread, |mail| row = Some(mail.clone()));
        row
    }

    pub fn forget(&mut self, view: View, account: &str, thread: &str) {
        self.entries
            .remove(&(view.base(), account.to_string(), thread.to_string()));
    }

    /// The mail `sender` wrote is sorted into another inbox category of `account` now: the
    /// rows kept for the one it was in (of `categories`: back from Undo, just arrived) are
    /// over, for the listing to say where it goes. What left a category stays out of it.
    pub fn sorted_anew(&mut self, account: &str, sender: &str, categories: &[View]) {
        let sender = sender.trim();
        self.entries.retain(|(view, of, _), entry| {
            let theirs = |mail: &Mail| {
                crate::data::latest_writer(mail)
                    .is_some_and(|from| from.address.trim().eq_ignore_ascii_case(sender))
                    || mail
                        .cast
                        .senders
                        .iter()
                        .any(|from| from.address.trim().eq_ignore_ascii_case(sender))
            };
            of != account || !categories.contains(view) || !entry.mail.as_ref().is_some_and(theirs)
        });
    }

    /// Applies the changes to `mails`, the listing of `view` with `shown` the account on
    /// screen (`account_of` says each row's). `listed`: freshly listed by the server, so a
    /// change it already shows is no longer kept. `remove`: threads that left are taken
    /// out, but for those `keep` holds: the list on screen keeps its own (they stay in it,
    /// cleared, for Undo). Every account's mailboxes take only the changes of the accounts
    /// `in_space` holds for (the Space shown's): another Space's never show in them.
    #[allow(clippy::too_many_arguments)]
    pub fn apply(
        &mut self,
        view: View,
        shown: &str,
        mails: &mut Vec<Mail>,
        listed: bool,
        include_trash: bool,
        keep: impl Fn(&Mail) -> bool,
        account_of: impl Fn(&Mail) -> String,
        in_space: impl Fn(&str) -> bool,
    ) {
        self.entries.retain(|_, e| e.held || e.at.elapsed() < KEPT);
        self.marks.retain(|_, mark| mark.at.elapsed() < KEPT);
        if view.base() == View::Search {
            self.search(mails, include_trash, keep, account_of);
            return;
        }
        if self.entries.is_empty() {
            return;
        }
        let every = matches!(view, View::Every(_));
        let base = view.base();
        let mut ours: Vec<(&Key, &Entry)> = self
            .entries
            .iter()
            .filter(|((v, account, _), _)| {
                *v == base
                    && if every {
                        in_space(account)
                    } else {
                        account == shown
                    }
            })
            .collect();
        if ours.is_empty() {
            return;
        }
        ours.sort_by_key(|(_, e)| e.order);
        // Each row's thread and account, looked up once rather than once per change.
        let whose: Vec<Option<(String, String)>> = mails
            .iter()
            .map(|m| m.id.clone().map(|id| (id, account_of(m))))
            .collect();
        let there: HashSet<(&str, &str)> = whose
            .iter()
            .flatten()
            .map(|(id, account)| (id.as_str(), account.as_str()))
            .collect();
        let mut agreed = Vec::new();
        let mut leaving: HashSet<(String, String)> = HashSet::new();
        let mut coming = Vec::new();
        for (key, entry) in ours {
            let (_, account, thread) = key;
            let listed_there = there.contains(&(thread.as_str(), account.as_str()));
            match (&entry.mail, listed_there) {
                (Some(_), true) | (None, false) => {
                    if listed {
                        agreed.push(key.clone());
                    }
                }
                (Some(mail), false) => {
                    let mut mail = mail.clone();
                    // A row names its account when it is not the one on screen.
                    mail.account = (every || account != shown).then(|| account.clone());
                    coming.push(mail);
                }
                (None, true) => {
                    leaving.insert((thread.clone(), account.clone()));
                }
            }
        }
        // The first row of each thread that left goes, unless `keep` holds for it.
        if !leaving.is_empty() {
            let mut gone = whose
                .iter()
                .map(|row| row.as_ref().is_some_and(|row| leaving.remove(row)));
            let mut keeping = Vec::with_capacity(mails.len());
            for mail in mails.drain(..) {
                if gone.next() != Some(true) || keep(&mail) {
                    keeping.push(mail);
                }
            }
            *mails = keeping;
        }
        put_in(mails, coming);
        for key in agreed {
            self.entries.remove(&key);
        }
    }

    /// Forgets the changes to `account`'s threads: it was signed out or turned off.
    pub fn forget_account(&mut self, account: &str) {
        self.entries.retain(|(_, of, _), _| of != account);
        self.marks.retain(|(of, _), _| of != account);
    }

    /// Forgets the changes to label mailboxes, which are known by their place in one
    /// account's labels.
    pub fn forget_labels(&mut self) {
        self.entries
            .retain(|(v, _, _), _| !matches!(v, View::Label(_)));
    }

    #[cfg(test)]
    pub fn is_held(&self, view: View, account: &str, thread: &str) -> bool {
        let key = (view.base(), account.to_string(), thread.to_string());
        self.entries.get(&key).is_some_and(|entry| entry.held)
    }

    #[cfg(test)]
    pub fn clear(&mut self) {
        self.entries.clear();
        self.marks.clear();
    }
}

/// The lists kept in memory for a return, by mailbox (`Nimbra::cache`).
pub type Kept = std::collections::HashMap<View, Vec<Mail>>;

/// The rows changes took out of the lists kept for a return, each with the list it was in,
/// by thread (id, account), for Undo to put back (`Nimbra::pruned`).
pub type Pruned = HashMap<(String, String), Vec<(View, Mail)>>;

/// How many threads' rows are kept for Undo, which is soon or not at all.
const PRUNED_KEPT: usize = 256;

/// Up to how many rows are put back in a list one by one: each looks through the list,
/// where more go in together, which copies the list whole.
const FEW: usize = 4;

/// What a change to a thread does to the lists kept for a return (`reflect`).
pub struct Changed {
    /// Its id and account.
    pub thread: (String, String),
    pub starred: bool,
    pub unread: bool,
    /// The mailboxes it left, by their `base`.
    pub left: &'static [View],
    /// It takes a change back: the rows that one took out go in again.
    pub back: bool,
}

impl Changed {
    fn key(&self) -> (&str, &str) {
        (&self.thread.0, &self.thread.1)
    }
}

/// Shows changes, in the order they were made, in every list kept for a return: the
/// thread's star and read state, then its row out of the mailboxes it left, or back in
/// those a change it undoes took it out of. It leaves one account's lists (the one
/// `shown`'s, as its rows name no account) and every account's, but not `skip`, the list on
/// screen, which keeps its own for Undo. Changes made together take one pass over each list,
/// not one each.
pub fn reflect(kept: &mut Kept, pruned: &mut Pruned, changes: &[Changed], skip: View, shown: &str) {
    let mut rest = changes;
    while let Some(first) = rest.first() {
        // As many as come out of one pass as they would one by one: each to another thread,
        // and all taking rows out or all putting them back.
        let mut places = HashMap::new();
        for change in rest {
            if change.back != first.back || places.contains_key(&change.key()) {
                break;
            }
            places.insert(change.key(), places.len());
        }
        let (now, later) = rest.split_at(places.len());
        rest = later;
        let place = |mail: &Mail| {
            let key = (
                mail.id.as_deref()?,
                mail.account.as_deref().unwrap_or(shown),
            );
            match now {
                [only] => (only.key() == key).then_some(0),
                _ => places.get(&key).copied(),
            }
        };
        let mut taken = vec![Vec::new(); now.len()];
        for (view, list) in kept.iter_mut() {
            let leaves = |change: &Changed| {
                *view != skip
                    && change.left.contains(&view.base())
                    && (view.is_every() || change.thread.1 == shown)
            };
            let gone = list.extract_if(.., |mail| {
                let Some(change) = place(mail).map(|at| &now[at]) else {
                    return false;
                };
                if (mail.starred, mail.unread) != (change.starred, change.unread) {
                    (mail.starred, mail.unread) = (change.starred, change.unread);
                }
                leaves(change)
            });
            for mail in gone {
                if let Some(at) = place(&mail) {
                    taken[at].push((*view, mail));
                }
            }
        }
        if first.back {
            let back = now
                .iter()
                .filter_map(|change| pruned.remove(&change.thread));
            put_back(kept, back.flatten().collect());
            continue;
        }
        for (change, taken) in now.iter().zip(taken).filter(|(_, t)| !t.is_empty()) {
            if pruned.len() >= PRUNED_KEPT {
                pruned.clear();
            }
            pruned
                .entry(change.thread.clone())
                .or_default()
                .extend(taken);
        }
    }
}

/// Puts back rows `reflect` took out, in the order given and each at its date, in the lists
/// still kept that do not have it.
fn put_back(kept: &mut Kept, taken: Vec<(View, Mail)>) {
    let mut coming: HashMap<View, Vec<Mail>> = HashMap::new();
    for (view, mail) in taken {
        coming.entry(view).or_default().push(mail);
    }
    for (view, mut coming) in coming {
        let Some(list) = kept.get_mut(&view) else {
            continue;
        };
        if coming.len() <= FEW {
            for mail in coming {
                if list.iter().any(|m| row_key(m) == row_key(&mail)) {
                    continue;
                }
                let older = |m: &Mail| m.timestamp_ms < mail.timestamp_ms;
                let at = list.iter().position(older).unwrap_or(list.len());
                list.insert(at, mail);
            }
            continue;
        }
        let mut there: HashSet<_> = list.iter().map(row_key).collect();
        let missing: Vec<bool> = coming.iter().map(|m| there.insert(row_key(m))).collect();
        let mut missing = missing.into_iter();
        coming.retain(|_| missing.next() == Some(true));
        put_in(list, coming);
    }
}

/// A row's thread and the account it names, as two rows of a list are the same.
fn row_key(mail: &Mail) -> (Option<&str>, Option<&str>) {
    (mail.id.as_deref(), mail.account.as_deref())
}

/// Puts rows in a list by their date, in one pass: each before the first row older than it,
/// after those as old, and after the ones as old put in before it (the list is newest first).
fn put_in(list: &mut Vec<Mail>, mut coming: Vec<Mail>) {
    if coming.is_empty() {
        return;
    }
    coming.sort_by_key(|m| std::cmp::Reverse(m.timestamp_ms));
    let mut coming = coming.into_iter().peekable();
    let mut merged = Vec::with_capacity(list.len() + coming.len());
    for mail in list.drain(..) {
        while let Some(newer) = coming.next_if(|c| mail.timestamp_ms < c.timestamp_ms) {
            merged.push(newer);
        }
        merged.push(mail);
    }
    merged.extend(coming);
    *list = merged;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mail(id: &str, at: i64) -> Mail {
        Mail {
            row: crate::data::Row {
                id: Some(id.into()),
                timestamp_ms: at,
                ..Default::default()
            }
            .into(),
            ..Default::default()
        }
    }

    fn ids(mails: &[Mail]) -> Vec<&str> {
        mails.iter().filter_map(|m| m.id.as_deref()).collect()
    }

    #[test]
    fn a_search_shows_what_was_done_here_before_the_kept_mail_has_it() {
        let mut pending = Pending::default();
        for id in ["deleted", "looked for"] {
            pending.remove(View::AllMail, "a", id);
        }
        for id in ["read", "answered since"] {
            pending.mark("a", &mail(id, 10));
        }
        let found = |id: &str, at: i64, label: &str| {
            let mut mail = mail(id, at);
            mail.unread = true;
            mail.labels = vec![label.into()];
            mail
        };
        let mut mails = vec![
            found("deleted", 10, "INBOX"),
            found("looked for", 10, "TRASH"),
            found("read", 10, "INBOX"),
            found("answered since", 20, "INBOX"),
        ];
        let whose = |_: &Mail| "a".to_string();
        pending.apply(
            View::Search,
            "a",
            &mut mails,
            false,
            false,
            |_| false,
            whose,
            |_| true,
        );
        assert_eq!(ids(&mails), ["looked for", "read", "answered since"]);
        let unread: Vec<bool> = mails.iter().map(|m| m.unread).collect();
        assert_eq!(unread, [true, false, true]);
    }

    #[test]
    fn a_search_keeps_threads_answered_since_deletion_and_trashed_ones_when_asked() {
        let mut pending = Pending::default();
        pending.remove_at(View::AllMail, "a", "replied", 10);
        pending.remove_at(View::AllMail, "a", "trashed", 10);
        pending.add(View::Trash, "a", &mail("trashed", 10));
        pending.remove_at(View::AllMail, "a", "spammed", 10);
        pending.add(View::Spam, "a", &mail("spammed", 10));

        let whose = |_: &Mail| "a".to_string();
        let inbox = |id: &str, at: i64| {
            let mut m = mail(id, at);
            m.labels = vec!["INBOX".into()];
            m
        };
        // Normal search hides deleted, trashed and spammed threads, but keeps one that
        // received a newer message since it was deleted.
        let mut normal = vec![
            inbox("replied", 20),
            inbox("trashed", 10),
            inbox("spammed", 10),
        ];
        pending.search(&mut normal, false, |_| false, whose);
        assert_eq!(ids(&normal), ["replied"]);

        // A search that includes Trash keeps freshly trashed threads while excluding Spam.
        let mut with_trash = vec![
            inbox("replied", 10),
            inbox("trashed", 10),
            inbox("spammed", 10),
        ];
        pending.search(&mut with_trash, true, |_| false, whose);
        assert_eq!(ids(&with_trash), ["trashed"]);
    }

    #[test]
    fn a_search_respects_expiry_and_forgotten_marks() {
        let mut pending = Pending::default();
        pending.remove_at(View::AllMail, "a", "expired", 10);
        pending.remove_at(View::AllMail, "a", "held", 10);
        pending.hold(View::AllMail, "a", "held");
        pending.mark("a", &mail("read", 10));
        pending.mark("a", &mail("undone", 10));
        pending.forget_mark("a", "undone");

        let whose = |_: &Mail| "a".to_string();
        let unread_inbox = |id: &str| {
            let mut m = mail(id, 10);
            m.unread = true;
            m.labels = vec!["INBOX".into()];
            m
        };
        // Before expiry: forgotten mark leaves unread alone; active mark applies.
        let mut now = vec![unread_inbox("read"), unread_inbox("undone")];
        pending.search(&mut now, false, |_| false, whose);
        assert!(!now[0].unread);
        assert!(now[1].unread);

        // Past KEPT: expired deletion and mark are ignored, while held deletion still hides.
        let later = Instant::now() + KEPT + Duration::from_secs(1);
        let mut after = vec![
            unread_inbox("expired"),
            unread_inbox("held"),
            unread_inbox("read"),
        ];
        pending.search_at(later, &mut after, false, |_| false, whose);
        assert_eq!(ids(&after), ["expired", "read"]);
        assert!(after[1].unread);
    }

    #[test]
    fn every_accounts_mailbox_takes_only_the_changes_of_the_space_shown() {
        let mut pending = Pending::default();
        pending.add(View::Inbox, "a", &mail("t1", 10));
        pending.add(View::Inbox, "other", &mail("t2", 20));
        let whose = |m: &Mail| m.account.clone().unwrap_or_else(|| "a".into());
        let mut every = Vec::new();
        pending.apply(
            View::ALL_INBOXES,
            "a",
            &mut every,
            false,
            false,
            |_| false,
            whose,
            |account| account == "a",
        );
        assert_eq!(ids(&every), ["t1"]);
        // Kept for its own Space's, until a listing there agrees.
        let mut theirs = Vec::new();
        pending.apply(
            View::ALL_INBOXES,
            "other",
            &mut theirs,
            false,
            false,
            |_| false,
            whose,
            |account| account == "other",
        );
        assert_eq!(ids(&theirs), ["t2"]);
    }

    #[test]
    fn a_draft_moved_to_another_thread_is_pending_under_that_one() {
        let mut pending = Pending::default();
        pending.add(View::Drafts, "a", &mail("t1", 10));
        pending.add(View::Drafts, "b", &mail("t1", 10));
        pending.rename(View::Drafts, "a", "t1", "t2");
        pending.remove(View::Drafts, "a", "t1");
        // A list from before the save has it under its old thread: that one goes, the new
        // one shows; another account's same id is left alone.
        let mut theirs = mail("t1", 10);
        theirs.account = Some("b".into());
        let mut list = vec![mail("t1", 10), theirs];
        let whose = |m: &Mail| m.account.clone().unwrap_or_else(|| "a".into());
        pending.apply(
            View::every(View::Drafts),
            "a",
            &mut list,
            false,
            false,
            |_| false,
            whose,
            |_| true,
        );
        assert_eq!(ids(&list), ["t1", "t2"]);
        assert_eq!(list[0].account.as_deref(), Some("b"));
        assert_eq!(list[1].account.as_deref(), Some("a"));
        // Once a listing agrees, nothing is kept for it.
        let mut listed = vec![mail("t2", 10)];
        pending.apply(
            View::Drafts,
            "a",
            &mut listed,
            true,
            false,
            |_| false,
            whose,
            |_| true,
        );
        pending.apply(
            View::Drafts,
            "a",
            &mut listed,
            true,
            false,
            |_| false,
            whose,
            |_| true,
        );
        assert_eq!(ids(&listed), ["t2"]);
        assert!(pending.entries.keys().all(|(_, account, _)| account == "b"));
    }

    #[test]
    fn a_thread_trashed_leaves_every_kept_list_at_once_and_undo_puts_it_back() {
        let every = View::every(View::Drafts);
        let mut kept = Kept::new();
        kept.insert(View::Drafts, vec![mail("d2", 20), mail("d1", 10)]);
        let mut theirs = mail("d1", 10);
        theirs.account = Some("b".into());
        let mut mine = mail("d1", 10);
        mine.account = Some("a".into());
        kept.insert(every, vec![mail_of("d2", 20, "a"), mine, theirs]);
        kept.insert(View::Sent, vec![mail("d1", 10)]);
        let mut pruned = Pruned::new();
        let trashed = changed("a", "d1", &[View::Drafts]);
        reflect(&mut kept, &mut pruned, &[trashed], View::Inbox, "a");
        // Out of the account's Drafts and every account's, not another account's same id,
        // and not out of a mailbox it did not leave.
        assert_eq!(pruned[&("d1".to_string(), "a".to_string())].len(), 2);
        assert_eq!(ids(&kept[&View::Drafts]), ["d2"]);
        assert_eq!(ids(&kept[&every]), ["d2", "d1"]);
        assert_eq!(kept[&every][1].account.as_deref(), Some("b"));
        assert_eq!(ids(&kept[&View::Sent]), ["d1"]);
        // The list on screen is left as it is.
        let on_screen = changed("a", "d1", &[View::Sent]);
        reflect(&mut kept, &mut pruned, &[on_screen], View::Sent, "a");
        assert_eq!(ids(&kept[&View::Sent]), ["d1"]);
        let mut restored = changed("a", "d1", &[]);
        restored.back = true;
        reflect(&mut kept, &mut pruned, &[restored], View::Inbox, "a");
        assert!(pruned.is_empty());
        assert_eq!(ids(&kept[&View::Drafts]), ["d2", "d1"]);
        assert_eq!(ids(&kept[&every]), ["d2", "d1", "d1"]);
    }

    fn mail_of(id: &str, at: i64, account: &str) -> Mail {
        let mut m = mail(id, at);
        m.account = Some(account.into());
        m
    }

    /// A read thread, not starred, that left these mailboxes.
    fn changed(account: &str, thread: &str, left: &'static [View]) -> Changed {
        Changed {
            thread: (thread.into(), account.into()),
            starred: false,
            unread: false,
            left,
            back: false,
        }
    }

    /// What `reflect` does, said plainly: each change on its own, looking through each list
    /// for its thread. Whether there were too many rows to keep for Undo.
    fn reflect_each(
        kept: &mut Kept,
        pruned: &mut Pruned,
        changes: &[Changed],
        skip: View,
        shown: &str,
    ) -> bool {
        let mut cleared = false;
        for change in changes {
            let (thread, account) = &change.thread;
            let is = |m: &Mail| {
                m.id.as_ref() == Some(thread) && m.account.as_deref().unwrap_or(shown) == account
            };
            for row in kept.values_mut().flatten().filter(|m| is(m)) {
                row.starred = change.starred;
                row.unread = change.unread;
            }
            if change.back {
                for (view, mail) in pruned.remove(&change.thread).unwrap_or_default() {
                    let Some(list) = kept.get_mut(&view) else {
                        continue;
                    };
                    if list.iter().any(|m| row_key(m) == row_key(&mail)) {
                        continue;
                    }
                    let older = |m: &Mail| m.timestamp_ms < mail.timestamp_ms;
                    let at = list.iter().position(older).unwrap_or(list.len());
                    list.insert(at, mail);
                }
                continue;
            }
            let mut taken = Vec::new();
            for (view, list) in kept.iter_mut() {
                let whose = view.is_every() || account == shown;
                if *view == skip || !change.left.contains(&view.base()) || !whose {
                    continue;
                }
                while let Some(at) = list.iter().position(is) {
                    taken.push((*view, list.remove(at)));
                }
            }
            if !taken.is_empty() {
                if pruned.len() >= 256 {
                    pruned.clear();
                    cleared = true;
                }
                let rows = pruned.entry(change.thread.clone()).or_default();
                rows.extend(taken);
            }
        }
        cleared
    }

    /// Every list's rows, and those taken out for Undo, to compare.
    type Rows = Vec<(String, String, Option<String>, bool, bool, i64)>;
    fn rows<'a>(mails: impl IntoIterator<Item = (&'a View, &'a Mail)>) -> Rows {
        let row = |(view, m): (&View, &Mail)| {
            let id = m.id.clone().unwrap_or_default();
            let account = m.account.clone();
            let view = format!("{view:?}");
            (view, id, account, m.starred, m.unread, m.timestamp_ms)
        };
        mails.into_iter().map(row).collect()
    }

    #[test]
    fn changes_made_together_do_what_they_would_one_after_the_other() {
        const LEFT: [&[View]; 4] = [
            &[],
            &[View::Inbox],
            &[View::Starred],
            &[View::Inbox, View::Starred, View::Done, View::AllMail],
        ];
        let views = [
            View::Inbox,
            View::Starred,
            View::Done,
            View::AllMail,
            View::Trash,
            View::ALL_INBOXES,
            View::every(View::Starred),
            View::every(View::Done),
        ];
        let mut seed = 7u64;
        let mut below = |n: usize| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 33) as usize % n
        };
        let (mut cleared, mut mixed) = (false, false);
        for round in 0..16 {
            // Few threads, many times each, or more than are kept for Undo.
            let threads = if round % 4 == 0 { 300 } else { 12 };
            let mut kept = Kept::new();
            for view in views {
                // Newest first but for a few, many as old as others, some listed twice.
                let mut list = Vec::new();
                for n in 0..threads {
                    let at = (threads - n) as i64 / 3 + if below(9) == 0 { 5 } else { 0 };
                    let mut row = mail(&format!("t{}", below(threads)), at);
                    // One account's rows name none; every account's may, the shown one's too.
                    row.account = match below(if view.is_every() { 4 } else { 1 }) {
                        0 => None,
                        1 => Some("a".into()),
                        _ => Some("b".into()),
                    };
                    list.push(row);
                }
                kept.insert(view, list);
            }
            let (mut each, mut pruned) = (kept.clone(), Pruned::new());
            let mut pruned_each = Pruned::new();
            for _ in 0..6 {
                let kind = below(4);
                let changes: Vec<Changed> = (0..below(threads * 2))
                    .map(|n| {
                        let thread = match kind {
                            // Each once, as a selection's are, or any, some again.
                            0 | 1 => n % threads,
                            _ => below(threads),
                        };
                        let back = match kind {
                            0 => false,
                            1 => true,
                            _ => below(3) == 0,
                        };
                        Changed {
                            thread: (format!("t{thread}"), ["a", "b"][below(2)].into()),
                            starred: below(2) == 0,
                            unread: below(2) == 0,
                            left: if back { &[] } else { LEFT[below(4)] },
                            back,
                        }
                    })
                    .collect();
                mixed |= changes.windows(2).any(|two| two[0].back != two[1].back);
                let skip = views[below(views.len())];
                reflect(&mut kept, &mut pruned, &changes, skip, "a");
                cleared |= reflect_each(&mut each, &mut pruned_each, &changes, skip, "a");
                for view in views {
                    let list = |kept: &Kept| rows(kept[&view].iter().map(|m| (&view, m)));
                    assert_eq!(list(&kept), list(&each), "{view:?}, round {round}");
                }
                assert_eq!(pruned.len(), pruned_each.len());
                for (thread, taken) in &pruned {
                    // Each list's in their order; which list comes first says nothing.
                    let by_list = |taken: &[(View, Mail)]| {
                        let mut rows = rows(taken.iter().map(|(view, m)| (view, m)));
                        rows.sort_by(|a, b| a.0.cmp(&b.0));
                        rows
                    };
                    assert_eq!(by_list(taken), by_list(&pruned_each[thread]), "{thread:?}");
                }
            }
        }
        assert!(cleared && mixed, "the cases that need care came up");
    }

    #[test]
    fn a_change_shows_in_its_mailbox_until_the_listing_agrees() {
        let mut pending = Pending::default();
        pending.add(View::Starred, "a", &mail("t2", 20));
        pending.remove(View::Starred, "a", "t9");
        let account = |_: &Mail| "a".to_string();
        // A stale listing: the starred one goes in by its date, the other comes out.
        let mut shown = vec![mail("t9", 90), mail("t3", 30), mail("t1", 10)];
        pending.apply(
            View::Starred,
            "a",
            &mut shown,
            false,
            false,
            |_| false,
            account,
            |_| true,
        );
        assert_eq!(ids(&shown), ["t3", "t2", "t1"]);
        // Another mailbox, and another account's Starred, are left alone.
        let mut inbox = vec![mail("t9", 90)];
        pending.apply(
            View::Inbox,
            "a",
            &mut inbox,
            false,
            false,
            |_| false,
            account,
            |_| true,
        );
        assert_eq!(ids(&inbox), ["t9"]);
        let mut other = vec![mail("t9", 90)];
        pending.apply(
            View::Starred,
            "b",
            &mut other,
            false,
            false,
            |_| false,
            |_| "b".to_string(),
            |_| true,
        );
        assert_eq!(ids(&other), ["t9"]);
        // A fresh listing that shows both: nothing is kept any more.
        let mut listed = vec![mail("t2", 20)];
        pending.apply(
            View::Starred,
            "a",
            &mut listed,
            true,
            false,
            |_| false,
            account,
            |_| true,
        );
        assert!(pending.entries.is_empty());
        // The list on screen keeps its own leavers: a removal is only agreed with there.
        pending.remove(View::Inbox, "a", "t5");
        let mut on_screen = vec![mail("t5", 50)];
        pending.apply(
            View::Inbox,
            "a",
            &mut on_screen,
            true,
            false,
            |_| true,
            account,
            |_| true,
        );
        assert_eq!(ids(&on_screen), ["t5"]);
        // A thread that left elsewhere (trashed from one account's Drafts) is not in a
        // stale listing of every account's Drafts, nor in that account's own.
        pending.remove(View::Drafts, "a", "d1");
        pending.remove(View::Drafts, "a", "d2");
        let mut every = vec![mail("d2", 20), mail("d1", 10), mail("d3", 5)];
        every[2].account = Some("b".into());
        let whose = |m: &Mail| m.account.clone().unwrap_or_else(|| "a".to_string());
        pending.apply(
            View::every(View::Drafts),
            "a",
            &mut every,
            true,
            false,
            |_| false,
            whose,
            |_| true,
        );
        assert_eq!(ids(&every), ["d3"]);
        let mut own = vec![mail("d2", 20), mail("d1", 10)];
        pending.apply(
            View::Drafts,
            "a",
            &mut own,
            false,
            false,
            |_| false,
            account,
            |_| true,
        );
        assert!(own.is_empty());
        // Undone: forgotten, so they show again.
        pending.forget(View::Drafts, "a", "d1");
        pending.forget(View::Drafts, "a", "d2");
        let mut back = vec![mail("d2", 20), mail("d1", 10)];
        pending.apply(
            View::Drafts,
            "a",
            &mut back,
            false,
            false,
            |_| false,
            account,
            |_| true,
        );
        assert_eq!(ids(&back), ["d2", "d1"]);
        pending.clear();
        // Starred again after being unstarred: only the last change counts.
        pending.remove(View::Starred, "a", "t2");
        pending.add(View::Starred, "a", &mail("t2", 20));
        assert_eq!(pending.entries.len(), 1);
    }

    #[test]
    fn threads_coming_in_go_by_their_date_after_those_as_old() {
        let mut pending = Pending::default();
        pending.add(View::Trash, "a", &mail("n2", 20));
        pending.add(View::Trash, "a", &mail("n9", 90));
        pending.add(View::Trash, "a", &mail("n1", 5));
        pending.add(View::Trash, "a", &mail("m2", 20));
        let mut trash = vec![mail("t5", 50), mail("t2", 20), mail("t1", 10)];
        pending.apply(
            View::Trash,
            "a",
            &mut trash,
            false,
            false,
            |_| false,
            |_| "a".into(),
            |_| true,
        );
        assert_eq!(ids(&trash), ["n9", "t5", "t2", "n2", "m2", "t1", "n1"]);
    }
}
