//! Whether the meeting of an invitation was cancelled since, by a later email. Looked for in
//! the kept mail once the invitation is shown: the calendar files its sender sent after it are
//! read, the newest first. What cannot be told for sure leaves the invitation as it is.

use std::sync::{Mutex, PoisonError};

use nimbra_core::mailstore::MailStore;
use nimbra_core::query::{Group, Query, Term, What, When as Day};

use super::super::reading::{MOST_INVITE, attachment_key, download_attachment, is_calendar};
use super::*;
use crate::checking::{Asked, within};
use crate::invite::{self, Occurrence};

/// The most conversations looked at, and files read, for one invitation.
const MOST_ROWS: usize = 200;
const MOST_FILES: usize = 12;

/// A file of an email: its message and attachment ids (`attachment_key`).
type Key = (String, String);
/// The files read this session, by account: none is fetched twice.
type Files = Arc<Mutex<HashMap<(String, Key), Arc<Vec<invite::Event>>>>>;

#[derive(Default)]
pub(super) struct CalledOff {
    /// When each invitation was last looked for.
    looked: HashMap<Key, Asked>,
    looking: HashSet<Key>,
    read: Files,
}

#[cfg(test)]
impl CalledOff {
    /// As when the last look no longer stands.
    pub(super) fn forget(&mut self) {
        self.looked.clear();
    }
}

impl Nimbra {
    /// Looks for what called off the invitations `mail` shows, unless that was just done.
    pub(in crate::app) fn look_for_cancellations(&self, mail: &Mail, cx: &mut Context<Self>) {
        let changes = self.changes_seen();
        let state = &self.calendar.called_off;
        let mut due: HashMap<Key, Search> = HashMap::new();
        for (_, file) in self.invitations_in(mail) {
            let key = attachment_key(file);
            let is_known = state.looked.get(&key).is_some_and(|at| at.stands(changes));
            if is_known || state.looking.contains(&key) || due.contains_key(&key) {
                continue;
            }
            if let Some(search) = self.cancellation_search(mail, file) {
                due.insert(key, search);
            }
        }
        if due.is_empty() {
            return;
        }
        let this = cx.entity();
        cx.defer(move |cx| {
            this.update(cx, |this, cx| {
                for (key, search) in due {
                    this.look_for_cancellation(key, search, cx);
                }
            });
        });
    }

    fn look_for_cancellation(&mut self, key: Key, search: Search, cx: &mut Context<Self>) {
        if !self.calendar.called_off.looking.insert(key.clone()) {
            return;
        }
        let asked = Asked::now(self.changes_seen());
        cx.spawn(async move |this, cx| {
            let found = within(cx.background_executor(), move || search.run()).await;
            this.update(cx, |this, cx| {
                let state = &mut this.calendar.called_off;
                state.looking.remove(&key);
                state.looked.insert(key.clone(), asked);
                let events = this.invites.get_mut(&key).and_then(Option::as_mut);
                // Not found out, offline say: as it was.
                for (event, is_off) in events.into_iter().flatten().zip(found.unwrap_or_default()) {
                    event.cancelled = event.edition.cancels || is_off;
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Whether an invitation of the open email was cancelled is not known yet: nothing is
    /// offered to be added meanwhile.
    pub(super) fn may_be_called_off(&self, invitation: &invite::Event) -> bool {
        let Some(open) = self.open_mail() else {
            return false;
        };
        let mut found = self.invitations_in(&open).into_iter();
        let file = found.find(|(event, _)| *event == invitation);
        file.is_some_and(|(_, file)| {
            let looked = &self.calendar.called_off.looked;
            !looked.contains_key(&attachment_key(file))
                && self.cancellation_search(&open, file).is_some()
        })
    }

    /// `None` when there is nothing to look for, or no kept mail to look in.
    fn cancellation_search(&self, mail: &Mail, file: &mail::Attachment) -> Option<Search> {
        if self.is_demo() || crate::eml_files::is_file(&file.message_id) {
            return None;
        }
        let events = self.invites.get(&attachment_key(file))?.as_ref()?;
        if !events.iter().any(can_be_called_off) {
            return None;
        }
        let headers = std::iter::once(&mail.header).chain(mail.earlier.iter().map(|e| &e.header));
        let mut headers = headers.filter(|header| header.attachments.contains(file));
        let header = headers.next()?;
        let account = mail.account.clone();
        let account = account.unwrap_or_else(|| self.account_id.clone());
        Some(Search {
            db: self.db_of(&account)?,
            client: self.client_for(Some(&account))?,
            account,
            message: file.message_id.clone(),
            from: header.from.address.clone(),
            authenticity: header.authenticity,
            came: header.date_ms,
            events: events.clone(),
            read: self.calendar.called_off.read.clone(),
        })
    }
}

fn can_be_called_off(event: &invite::Event) -> bool {
    !event.uid.is_empty() && !event.edition.cancels
}

/// What is needed to look, away from the main thread.
struct Search {
    db: Arc<MailStore>,
    client: Arc<mail::Client>,
    account: String,
    /// The invitation's own email: its id, who it is from and when it came.
    message: String,
    from: String,
    authenticity: mail::Authenticity,
    came: i64,
    events: Vec<invite::Event>,
    read: Files,
}

/// A later email with calendar files.
struct Later {
    came: i64,
    /// It is as sure to be from its sender as the invitation is: it can cancel.
    is_believed: bool,
    files: Vec<mail::Attachment>,
}

impl Search {
    /// Whether each event of the invitation was called off. Blocking (disk, then network for
    /// the files).
    fn run(&self) -> anyhow::Result<Vec<bool>> {
        let mut verdicts: Vec<Verdict> = self.events.iter().map(Verdict::new).collect();
        let later = self.later_emails()?;
        let files = later
            .iter()
            .flat_map(|email| email.files.iter().map(|file| (file, email.is_believed)));
        for (file, is_believed) in files.take(MOST_FILES) {
            // Past one too big to be read, nothing is sure.
            if verdicts.iter().all(Verdict::is_settled) || file.size > MOST_INVITE {
                break;
            }
            let copies = self.read(file)?;
            for verdict in &mut verdicts {
                verdict.hear(&copies, is_believed);
            }
        }
        Ok(verdicts.iter().map(|verdict| verdict.is_off).collect())
    }

    fn read(&self, file: &mail::Attachment) -> anyhow::Result<Arc<Vec<invite::Event>>> {
        let key = (self.account.clone(), attachment_key(file));
        let known = || self.read.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(events) = known().get(&key) {
            return Ok(events.clone());
        }
        let bytes = download_attachment(&*self.client, file)?;
        let events = Arc::new(invite::events(&String::from_utf8_lossy(&bytes)));
        known().insert(key, events.clone());
        Ok(events)
    }

    /// The emails with calendar files sent since by the invitation's sender or organizer, the
    /// newest first, down to the first conversation whose files are not known.
    fn later_emails(&self) -> anyhow::Result<Vec<Later>> {
        let organizers = self
            .events
            .iter()
            .filter_map(|e| e.edition.organizer.as_ref());
        let mut people: Vec<&String> = std::iter::once(&self.from).chain(organizers).collect();
        people.retain(|address| mail::is_address(address));
        let day = DateTime::from_timestamp_millis(self.came);
        let Some(day) = day.filter(|_| !people.is_empty()) else {
            return Ok(Vec::new());
        };
        let term = |what| Term { not: false, what };
        let with = people.iter().map(|who| term(What::With(who.to_string())));
        let since = What::Since(Day::Day(day.with_timezone(&Local).date_naive()));
        let query = Query {
            groups: vec![Group(with.collect()), Group(vec![term(since)])],
        };
        let rows = self.db.search(&query, MOST_ROWS, |_| None)?;
        // A newer invitation could be in what is not known: a cancellation before it is not
        // believed to be the last word.
        let unknown = rows
            .iter()
            .filter(|row| !row.loaded && row.has_invite != Some(false));
        let cut = rows.last().filter(|_| rows.len() == MOST_ROWS);
        let known_from = unknown.chain(cut).map(|row| row.timestamp_ms).max();
        let mut later: Vec<Later> = Vec::new();
        for row in &rows {
            let older = row.earlier.iter().chain(row.aside.iter());
            for header in std::iter::once(&row.header).chain(older.map(|e| &e.header)) {
                let files = header.attachments.iter();
                let files: Vec<_> = files
                    .filter(|file| is_calendar(&file.name, &file.mime))
                    .filter(|file| file.message_id != self.message)
                    .cloned()
                    .collect();
                let is_theirs = people
                    .iter()
                    .any(|who| header.from.address.eq_ignore_ascii_case(who));
                if files.is_empty()
                    || !is_theirs
                    || header.draft
                    || header.date_ms < self.came
                    || known_from.is_some_and(|from| header.date_ms <= from)
                {
                    continue;
                }
                later.push(Later {
                    came: header.date_ms,
                    is_believed: header.bin != Some(mail::Bin::Spam)
                        && match header.authenticity {
                            mail::Authenticity::Pass => true,
                            mail::Authenticity::Fail => false,
                            mail::Authenticity::Unknown => {
                                self.authenticity != mail::Authenticity::Pass
                            }
                        },
                    files,
                });
            }
        }
        later.sort_by_key(|email| std::cmp::Reverse(email.came));
        Ok(later)
    }
}

/// What the later copies of an event say of it, heard from the newest.
struct Verdict<'a> {
    event: &'a invite::Event,
    /// The copies heard that do not cancel it: a cancellation must come after them.
    standing: Vec<invite::Edition>,
    is_off: bool,
}

impl<'a> Verdict<'a> {
    fn new(event: &'a invite::Event) -> Self {
        Self {
            event,
            standing: vec![event.edition.clone()],
            is_off: false,
        }
    }

    fn is_settled(&self) -> bool {
        self.is_off || !can_be_called_off(self.event)
    }

    fn hear(&mut self, copies: &[invite::Event], is_believed: bool) {
        if self.is_settled() {
            return;
        }
        let event = self.event;
        let is_same = |copy: &&invite::Event| copy.uid.eq_ignore_ascii_case(&event.uid);
        let copies: Vec<_> = copies.iter().filter(is_same).collect();
        let standing = copies.iter().filter(|copy| keeps(copy, event));
        self.standing
            .extend(standing.map(|copy| copy.edition.clone()));
        self.is_off = is_believed
            && copies.iter().any(|copy| {
                let mut standing = self.standing.iter();
                cancels(copy, event)
                    && copy.edition.organizer == event.edition.organizer
                    && standing.all(|other| copy.edition.is_after(other))
            });
    }
}

/// About the event, or about every time of it.
fn is_whole(copy: &invite::Event) -> bool {
    matches!(copy.occurrence, Occurrence::Only | Occurrence::Every)
}

/// `copy` cancels what `event` invites to: all of it, or the one time it is about.
fn cancels(copy: &invite::Event, event: &invite::Event) -> bool {
    let is_same_time =
        matches!(copy.occurrence, Occurrence::At(_)) && copy.occurrence == event.occurrence;
    copy.edition.cancels && (is_whole(copy) || is_same_time)
}

/// `copy` may invite to what `event` does. One that does not say which times it is about
/// always may.
fn keeps(copy: &invite::Event, event: &invite::Event) -> bool {
    match copy.occurrence {
        Occurrence::Unread => true,
        _ if copy.edition.cancels => false,
        Occurrence::At(_) => {
            copy.occurrence == event.occurrence || event.occurrence == Occurrence::Unread
        }
        Occurrence::Only | Occurrence::Every => true,
    }
}

/// Whether `event` is called off by the copies in `later`, the newest first.
#[cfg(test)]
pub(super) fn is_called_off(event: &invite::Event, later: &[Vec<invite::Event>]) -> bool {
    let mut verdict = Verdict::new(event);
    for copies in later {
        verdict.hear(copies, true);
    }
    verdict.is_off
}
