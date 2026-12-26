//! An event of a calendar file (`invite`) put on the user's own calendar, from its card or
//! its attachment: the form opens with what the file says. Nothing is made before Save, and
//! nobody hears of it: whoever the file names is not invited, and its organizer gets no
//! answer.
//!
//! No provider keeps the file's `UID` for an event made that way. Which event was made for
//! which file is remembered here (`CalendarPrefs::added`), and it is there as long as that
//! event is.

use nimbra_core::calendar::repeat::{On, Repeat};
use nimbra_core::calendar::{Draft, Service, When};
use sha2::{Digest as _, Sha256};

use super::changes::{Change, id_until_made};
use super::form::Form;
use super::repeat::Rule;
use super::*;
use crate::invite::{self, Comes};

/// The times compared between how the file repeats and how a provider would have it.
const COMPARED: usize = 24;

/// What the form of an event from a file has to say of it.
#[derive(Debug, Default)]
pub struct FromFile {
    /// Its other times could not be kept: only its first is written.
    is_alone: bool,
    is_zone_unknown: bool,
    /// How it repeats as the form opened, and who would have it on other dates.
    repeat: Option<Repeat>,
    otherwise_at: Vec<Service>,
}

/// What an event of a file is known by once it is added: hashed, as it comes from an email
/// and is kept in a plain file. With its times: moved in a later email, it is another one to
/// add, as nobody moves the first.
pub fn key_of(event: &invite::Event) -> String {
    let time = |when: invite::When| match when {
        invite::When::Day(day) => day.to_string(),
        invite::When::At(at) => at.to_utc().to_rfc3339(),
    };
    let name = match event.uid.as_str() {
        "" => event.title.as_deref().unwrap_or_default(),
        uid => uid,
    };
    let end = event.end.map(time).unwrap_or_default();
    let mut hash = Sha256::new();
    for part in [name, &time(event.start), &end] {
        hash.update(part.as_bytes());
        hash.update([0]);
    }
    hash.finalize()[..16]
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn whens(event: &invite::Event) -> (When, When) {
    match (event.start, event.end) {
        (invite::When::Day(first), last) => {
            let last = last.map_or(first, invite::When::date).max(first);
            (When::Day(first), When::Day(days_away(last, 1)))
        }
        (invite::When::At(start), Some(invite::When::At(end))) => {
            (When::At(start.to_utc()), When::At(end.to_utc()))
        }
        // It does not say: what a new event lasts.
        (invite::When::At(start), _) => {
            let end = start + chrono::Duration::minutes(form::HOUR);
            (When::At(start.to_utc()), When::At(end.to_utc()))
        }
    }
}

/// The notes, with the link where nothing else has it.
fn notes(event: &invite::Event) -> String {
    let notes = event.notes.clone().unwrap_or_default();
    let place = event.location.as_deref().unwrap_or_default();
    match &event.link {
        Some(link) if !notes.contains(link.as_str()) && !place.contains(link.as_str()) => {
            format!("{notes}\n\n{link}").trim().to_string()
        }
        _ => notes,
    }
}

/// Weeks start here as the user has them, where that changes nothing.
fn as_here(repeat: &Repeat) -> Repeat {
    let mut repeat = repeat.clone();
    if repeat.every == 1 || !matches!(repeat.on, On::Weeks(_)) {
        repeat.week_start = crate::when::week_start();
    }
    repeat
}

/// Who would have `kept`, as the form has it, on other days than the file's: a month without
/// a 31st at Outlook, weeks that start another day at Zoho.
fn otherwise_at(file: &Repeat, kept: &Repeat, first: NaiveDate) -> Vec<Service> {
    let days = |repeat: &Repeat, service| {
        let days = repeat.days(first, service);
        days.take(COMPARED).collect::<Vec<_>>()
    };
    // As the standard has it, and Google and every CalDAV server.
    let of_file = days(file, Service::Google);
    [Service::Google, Service::Microsoft, Service::Zoho]
        .into_iter()
        // What a provider refuses, the form says already.
        .filter(|service| kept.fits(*service) && days(kept, *service) != of_file)
        .collect()
}

impl FromFile {
    fn of(event: &invite::Event) -> Self {
        let mut said = FromFile {
            is_alone: event.comes == Comes::Otherwise,
            is_zone_unknown: event.zone_unknown,
            ..FromFile::default()
        };
        if let Comes::Again(file) = &event.comes {
            let first = event.start.date();
            let kept = Rule::of(Some(&as_here(file)), first).repeat();
            if let Some(kept) = &kept {
                said.otherwise_at = otherwise_at(file, kept, first);
            }
            said.repeat = kept;
        }
        said
    }

    /// What is not as in the file, in the form as it is now: what the user chose since is
    /// theirs.
    fn said(&self, form: &Form) -> Vec<SharedString> {
        let now = form.repeat.repeat();
        let is_otherwise = self.repeat.is_some()
            && now == self.repeat
            && self.otherwise_at.contains(&form.service);
        let name = super::repeat::service_name(form.service);
        [
            self.is_zone_unknown
                .then(|| t!("calendar-file-zone-unknown")),
            (self.is_alone && now.is_none()).then(|| t!("calendar-file-other-times")),
            is_otherwise.then(|| t!("calendar-file-other-days", service = name)),
        ]
        .into_iter()
        .flatten()
        .collect()
    }
}

impl Nimbra {
    /// Whether an event of a file goes on a calendar of Nimbra's, and not in the system's
    /// calendar app.
    pub(in crate::app) fn adds_to_calendar(&self) -> bool {
        let mut calendars = self.calendar.book.calendars.iter();
        self.calendar.is_connected() && calendars.any(|calendar| calendar.writable)
    }

    /// The events of `file` that can be added, of those the cards of `mail` show: the others
    /// are called off, on a calendar already, or in a newer file. `None` for a file that is
    /// not read.
    pub(in crate::app) fn addable_in(
        &self,
        mail: &Mail,
        file: &mail::Attachment,
    ) -> Option<Vec<&invite::Event>> {
        let key = super::super::reading::attachment_key(file);
        let read = self.invites.get(&key)?.as_ref()?;
        if read.is_empty() {
            return None;
        }
        let shown = self.invitations_in(mail).into_iter();
        let of_file = shown.filter(|(_, from)| super::super::reading::attachment_key(from) == key);
        let events = of_file.map(|(event, _)| event);
        let events = events.filter(|event| {
            !event.cancelled && !self.has_invitation(event) && !self.is_invitation_awaited(event)
        });
        Some(events.collect())
    }

    /// The events made for an event of a file.
    pub(super) fn added_from(&self, event: &invite::Event) -> impl Iterator<Item = &Event> {
        let made = self.calendar.prefs.added.get(&key_of(event));
        let (start, _) = whens(event);
        let title = event.title.clone().unwrap_or_default();
        let events = made.map(|made| (made, self.calendar.book.events.iter()));
        events.into_iter().flat_map(move |(made, events)| {
            let title = title.clone();
            // Nimbra quit before its provider named it: Google has it by its key.
            let key = made.strip_prefix(changes::NOT_YET);
            events.filter(move |known| {
                known.uid == *made
                    || known.id == *made
                    || key.is_some_and(|key| {
                        known.id == key
                            || known.series.as_deref() == Some(key)
                            || (!title.is_empty() && known.title == title && known.start == start)
                    })
            })
        })
    }

    /// Add to calendar, on the card of an event in `mail` or on its file: the form, with what
    /// the file says. It opens beside the email where there is room, as `B` does.
    pub(in crate::app) fn add_from_file(
        &mut self,
        event: invite::Event,
        mail: Option<&Mail>,
        cx: &mut Context<Self>,
    ) {
        if event.cancelled || self.has_invitation(&event) {
            return;
        }
        let key = key_of(&event);
        let form = self.calendar.form.as_ref();
        if form.is_some_and(|form| self.calendar.prefs.added.get(&key) == Some(&form.id())) {
            return self.focus_form_title(cx);
        }
        let account = mail
            .map(|mail| self.account_of(mail).to_string())
            .and_then(|id| self.account_ref(&id).map(|account| account.email.clone()));
        // The Space shown may have none that takes an event, and another one does.
        if self.usual_calendar(None).is_none() {
            self.calendar.together = true;
        }
        let Some(calendar) = self.usual_calendar(account.as_deref()) else {
            self.notice = Some(self.no_calendar_words());
            cx.notify();
            return;
        };
        self.put_away_form(cx);
        let said = FromFile::of(&event);
        let (start, end) = whens(&event);
        let draft = Draft {
            key: Draft::new_key(),
            title: event.title.clone().unwrap_or_default(),
            start,
            end,
            place: event.location.clone().unwrap_or_default(),
            notes: notes(&event),
            guests: Vec::new(),
            repeat: said.repeat.clone(),
            reminder: None,
            free: false,
            marked_private: false,
            was: None,
            color: None,
            video: false,
            agreed: 0,
        };
        if !self.calendar.open {
            self.look_at_day(start.moment().date_naive(), cx);
        }
        if self.calendar.open && self.calendar.prefs.span == Span::Month {
            self.set_calendar_span(Span::Week, cx);
        }
        let place = self.shown_place();
        self.write_event(place, None, &draft, (calendar.account, calendar.id), cx);
        if let Some(form) = &mut self.calendar.form {
            form.remind_as_usual();
            form.from_file = Some(said);
        }
        self.calendar.prefs.added.insert(key, id_until_made(&draft));
        self.follow_form(cx);
        if !self.calendar.open {
            self.reveal_in_panel(start.moment(), end.moment());
        }
    }

    /// `change` is asked for: what it makes for a file is remembered from now on, should
    /// Nimbra quit before its provider has it.
    pub(super) fn keep_added(&self, change: &Change) {
        let mut added = self.calendar.prefs.added.values();
        if let Change::Create { draft, .. } = change
            && added.any(|made| *made == id_until_made(draft))
        {
            self.save_calendar_prefs();
        }
    }

    /// `change` is done, and its event is `made`: that one is what was made for its file.
    pub(super) fn follow_added(&mut self, change: &Change, made: &Event) {
        let was = match change {
            Change::Create { draft, .. } => [Some(id_until_made(draft)), None],
            // Another account's calendar names it anew.
            Change::Move { event, draft, .. } => {
                [Some(id_until_made(draft)), Some(event.uid.clone())]
            }
            _ => return,
        };
        let now = match made.uid.as_str() {
            "" => &made.id,
            uid => uid,
        };
        let is_it = |known: &String| {
            was.iter()
                .flatten()
                .any(|was| !was.is_empty() && was == known)
        };
        let mut is_kept = false;
        for known in self.calendar.prefs.added.values_mut() {
            if is_it(known) {
                *known = now.to_string();
                is_kept = true;
            }
        }
        if is_kept {
            self.save_calendar_prefs();
        }
    }

    /// Under its times: what of the file the form could not have.
    pub(super) fn notes_of_file(&self, t: &Theme, form: &Form) -> Vec<Stateful<Div>> {
        let ink = crate::theme::readable_text_on(t.amber, t.raised, t.dark);
        let said = form.from_file.iter().flat_map(|file| file.said(form));
        said.enumerate()
            .map(|(i, words)| {
                meta(words.clone(), ink)
                    .whitespace_normal()
                    .pl(dp(34.))
                    .pb(dp(4.))
                    .id(("calendar-file-note", i))
                    .role(gpui::Role::Status)
                    .aria_label(words)
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "from_file_tests.rs"]
mod tests;
