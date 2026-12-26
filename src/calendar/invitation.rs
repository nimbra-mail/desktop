//! An invitation in the email it came with: whether the user is free, their answer, and the
//! way out of a clash, without leaving the message. What it says of the time is the
//! calendar's copy, which has every later change.

use nimbra_core::calendar::{Answer, Times, When, last_day};

use super::card::said_times;
use super::grid::Where;
use super::solve::Shown;
use super::*;
use crate::invite;

/// The narrowest reading pane where Yes, Maybe and No fit on one line with their keys, in
/// the languages with the longest words.
const ROOM_FOR_KEYS: f32 = 540.;

impl Nimbra {
    /// The copies of an invitation in the calendars, the next time of it first: its own, and
    /// what the user added from it.
    fn calendar_copies_of(&self, invitation: &invite::Event) -> Vec<&Event> {
        let mut copies: Vec<&Event> = self
            .calendar
            .book
            .invited_to(&invitation.uid, named(invitation))
            .collect();
        for added in self.added_from(invitation) {
            if !copies.iter().any(|copy| std::ptr::eq(*copy, added)) {
                copies.push(added);
            }
        }
        let now = self.calendar.now();
        copies.sort_by_key(|copy| {
            let over = copy.end.moment() <= now;
            (copy.answer.is_none(), over, copy.start.moment())
        });
        copies
    }

    /// The user's own copy of an invitation in the open email, and which times of it the
    /// email is about, in the calendar of whoever it was sent to: an answer to another would
    /// go out in another name. `None` when it does not say which times clearly, or when it
    /// could be on the calendar of one account or of another.
    fn invited_event(&self, invitation: &invite::Event) -> Option<(&Event, Times)> {
        let open = self.open_mail()?;
        let sent_to = self.own_addresses(self.account_of(&open));
        // The sample's mailbox has no address: its invitation is to whoever has it.
        let is_to_anyone = self.is_demo() && !sent_to.iter().any(|to| mail::is_address(to));
        let accounts = &self.calendar.prefs.accounts;
        let place = |copy: &&Event| {
            if is_to_anyone {
                return Some(0);
            }
            let account = accounts.iter().find(|account| account.id == copy.account)?;
            let mut addresses = sent_to.iter();
            addresses.position(|to| account.email.eq_ignore_ascii_case(to))
        };
        let copies = self.calendar_copies_of(invitation);
        let first = copies.iter().filter_map(place).min()?;
        let mut copies = copies.into_iter().filter(|copy| place(copy) == Some(first));
        let event = copies.next()?;
        let is_alone = copies.all(|other| other.account == event.account);
        let times = times_of(invitation, event).filter(|_| is_alone)?;
        Some((event, times))
    }

    /// Whether the calendar has this invitation already: there is nothing to add.
    pub(in crate::app) fn has_invitation(&self, event: &invite::Event) -> bool {
        !self.calendar_copies_of(event).is_empty()
    }

    /// An invitation as the calendar has it now: moved since the email, its time is the new
    /// one. One to every time of a repeating meeting keeps the email's own.
    pub(in crate::app) fn as_in_calendar(&self, event: &invite::Event) -> invite::Event {
        let is_one = |known: &&Event| known.series.is_none() || named(event).is_some();
        let known = self.invited_event(event).map(|(event, _)| event);
        let known = known.or_else(|| self.calendar_copies_of(event).first().copied());
        let Some(known) = known.filter(is_one) else {
            return event.clone();
        };
        let (start, end) = match (known.start, known.end) {
            (When::Day(first), When::Day(after)) => {
                let last = last_day(after);
                (
                    invite::When::Day(first),
                    (last > first).then_some(invite::When::Day(last)),
                )
            }
            (start, end) => (
                invite::When::At(start.moment()),
                Some(invite::When::At(end.moment())),
            ),
        };
        invite::Event {
            start,
            end,
            ..event.clone()
        }
    }

    /// The invitations of the email open, as its cards show them.
    fn mail_invitations(&self) -> Vec<&invite::Event> {
        let Some(mail) = self.open_mail() else {
            return Vec::new();
        };
        let found = self.invitations_in(&mail);
        found.into_iter().map(|(event, _)| event).collect()
    }

    /// The day the open email's invitation is for.
    pub(super) fn mail_day(&self) -> Option<NaiveDate> {
        self.mail_days().into_iter().next()
    }

    /// The day of each invitation in the open email.
    pub(super) fn mail_days(&self) -> Vec<NaiveDate> {
        let events = self.mail_invitations().into_iter();
        let days = events.map(|event| self.as_in_calendar(event).start.date());
        days.collect()
    }

    /// The invitation Y, M and N answer in the open email: the first that can be, of those
    /// not called off. With the times of it the email is about.
    fn mail_answerable(&self) -> Option<(&Event, Times)> {
        self.mail_invitations()
            .into_iter()
            .filter(|invitation| !invitation.cancelled)
            .find_map(|invitation| {
                self.invited_event(invitation)
                    .filter(|(event, _)| self.is_answerable(event))
            })
    }

    /// Y, M and N on the open email's invitation. Whether there was one to answer.
    pub(super) fn answer_mail_invitation(
        &mut self,
        answer: Answer,
        cx: &mut Context<Self>,
    ) -> bool {
        let found = self
            .mail_answerable()
            .map(|(event, times)| (event.clone(), times));
        if let Some((event, times)) = &found {
            self.answer_event(event, answer, *times, cx);
        }
        found.is_some()
    }

    /// The months of the open email's invitations are read once they are looked at.
    fn read_calendars_for_mail(&self, cx: &mut Context<Self>) {
        if self.is_calendar_unread() {
            let this = cx.entity();
            cx.defer(move |cx| this.update(cx, |this, cx| this.read_calendars(cx)));
        }
    }

    /// What the calendar adds to an invitation's card: `None` without calendars, for one
    /// called off, and for one that is over.
    pub(in crate::app) fn invitation_rows(
        &self,
        t: &Theme,
        invitation: &invite::Event,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        if !self.calendar.is_connected() || invitation.cancelled {
            return None;
        }
        self.read_calendars_for_mail(cx);
        let rows = || div().flex().flex_col().gap(dp(10.)).pt(dp(4.));
        let Some((event, times)) = self.invited_event(invitation) else {
            if let Some(copy) = self.calendar_copies_of(invitation).first() {
                let there = self.not_answered_here(t, invitation, copy, cx)?;
                return Some(rows().child(there));
            }
            let event = as_event(invitation)?;
            let over = event.end.moment() <= self.calendar.now();
            let words = (!over).then(|| self.availability(t, &event)).flatten()?;
            return Some(rows().child(words));
        };
        if event.end.moment() <= self.calendar.now() {
            return None;
        }
        // It is answered with what is beside it.
        if self.is_plan_on_screen() && self.is_plan_for(event) {
            return self.availability(t, event).map(|said| rows().child(said));
        }
        let waiting = event.answer == Some(Answer::Waiting);
        let show = self.show_day_button(t, event, cx);
        let answerable = self.is_answerable(event);
        let elsewhere = self.answer_elsewhere(t, event, cx);
        let which = said_times(event, times).filter(|_| answerable);
        let has_keys = self.calendar.card.is_none()
            && self
                .mail_answerable()
                .is_some_and(|(first, _)| first.id == event.id);
        let tight = self.reading_pane_w() < ROOM_FOR_KEYS;
        Some(
            rows()
                .children(waiting.then(|| self.availability(t, event)).flatten())
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(dp(6.))
                        .when(answerable, |d| {
                            d.child(self.answer_buttons(t, event, times, has_keys, tight, cx))
                        })
                        .when(!answerable && elsewhere.is_none(), |d| {
                            d.child(meta(t!("calendar-on-your-calendar"), t.text2))
                        })
                        .children(elsewhere)
                        .children(which.map(|which| meta(which, t.text2)))
                        .children(show),
                )
                .children(
                    self.way_out(t, event, times, cx)
                        .map(|button| div().flex().child(button)),
                ),
        )
    }

    /// `None` while the day beside the mail is that one already.
    pub(super) fn show_day_button(
        &self,
        t: &Theme,
        event: &Event,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        let day = event.start.moment().date_naive();
        if self.is_day_panel_shown() && self.calendar.panel.day() == day {
            return None;
        }
        let key = EventKey::of(event);
        let label = t!("calendar-show-the-day");
        Some(
            button(t, ButtonKind::Ghost, &label, None)
                .id("invitation-show-day")
                .reader_stop(self.key_stop("invitation-show-day", cx), 9., t.violet)
                .a11y_button(label)
                .px(dp(10.))
                .press_soft()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.look_at_day(day, cx);
                    this.reveal_event(&key);
                })),
        )
    }

    /// An invitation the calendar has, and that is not answered from this email: it is on
    /// the calendar of another address than the email's, or the email does not say which time
    /// of the meeting it is about. `None` once it is over.
    fn not_answered_here(
        &self,
        t: &Theme,
        invitation: &invite::Event,
        copy: &Event,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        if copy.end.moment() <= self.calendar.now() {
            return None;
        }
        let accounts = &self.calendar.prefs.accounts;
        let account = accounts.iter().find(|a| a.id == copy.account)?;
        let name = self.calendar.prefs.account_name(account);
        let unknown = times_of(invitation, copy).is_none();
        let words = if unknown {
            t!("calendar-which-time-unknown")
        } else {
            t!("calendar-on-the-calendar-of", address = name)
        };
        Some(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(dp(6.))
                .when(!unknown, |d| {
                    d.child(names::service_logo(t, account.service, 14.))
                })
                .child(meta(words, t.text2))
                .children(self.show_day_button(t, copy, cx)),
        )
    }

    /// The meetings being moved are for `event`, an invitation: they make room for it, or it
    /// is the one that moves.
    fn is_plan_for(&self, event: &Event) -> bool {
        let solving = self.calendar.solving.as_ref();
        solving.is_some_and(|solving| match &solving.keep {
            Some((keep, _)) => keep.is(event),
            None => solving.moving.is(event),
        })
    }

    /// The meetings being moved are in front of the user: beside the page, or in the day
    /// panel.
    pub(in crate::app) fn is_plan_on_screen(&self) -> bool {
        let calendar = &self.calendar;
        calendar.solving.as_ref().is_some_and(|solving| {
            if solving.shown == Shown::Page {
                calendar.open
            } else {
                self.is_day_panel_shown() && calendar.form.is_none()
            }
        })
    }

    /// Whether what is about to be sent is where the user can read it: nothing goes out
    /// otherwise.
    pub(in crate::app) fn is_ask_on_screen(&self) -> bool {
        let solving = self.calendar.solving.as_ref();
        self.is_plan_on_screen() && solving.is_some_and(|solving| solving.shown != Shown::Hours)
    }

    /// The calendar's page takes over what was being moved beside the mail.
    pub(in crate::app) fn bring_plan_along(&mut self) {
        if self.calendar.open
            && let Some(solving) = &mut self.calendar.solving
        {
            solving.shown = Shown::Page;
        }
    }

    /// An email is open and on screen: what is under the cursor of a list alone in the window
    /// is not.
    pub(super) fn reads_mail(&self) -> bool {
        !self.calendar.open && !self.list_fills() && !self.reader_waits()
    }

    /// The hours of an event in view, where its day shows.
    fn reveal_event(&self, key: &EventKey) {
        let Some(event) = self.calendar.book.find(key) else {
            return;
        };
        let (start, end) = (event.start.moment(), event.end.moment());
        if self.calendar.open {
            self.reveal_on_page(start, end);
        } else {
            self.reveal_in_panel(start, end);
        }
    }

    pub(super) fn reveal_in_panel(&self, start: DateTime<Local>, end: DateTime<Local>) {
        if let Some((from, to)) = layout::minutes_in(start.date_naive(), start, end) {
            self.calendar.panel.hours.reveal(from, to, panel::HOUR);
        }
    }

    /// Which grid is on screen: the page's, else the panel's.
    pub(super) fn shown_place(&self) -> Where {
        if self.calendar.open {
            Where::Page
        } else {
            Where::Panel
        }
    }
}

/// Which times of a meeting an invitation is to: the one it names, or all of one that repeats.
/// `None` when it does not say.
fn times_of(invitation: &invite::Event, event: &Event) -> Option<Times> {
    match invitation.occurrence {
        invite::Occurrence::Unread => None,
        invite::Occurrence::At(_) => Some(Times::This),
        _ if event.series.is_none() => Some(Times::This),
        invite::Occurrence::Every => Some(Times::All),
        invite::Occurrence::Only => None,
    }
}

/// The time of a repeating meeting an invitation names.
fn named(invitation: &invite::Event) -> Option<When> {
    match invitation.occurrence {
        invite::Occurrence::At(when) => Some(as_when(when)),
        _ => None,
    }
}

fn as_when(when: invite::When) -> When {
    match when {
        invite::When::Day(day) => When::Day(day),
        invite::When::At(at) => When::At(at.to_utc()),
    }
}

/// An invitation that is in no calendar, for whether the user is free then.
fn as_event(invitation: &invite::Event) -> Option<Event> {
    let (start, end) = match (invitation.start, invitation.end) {
        (invite::When::At(start), end) => {
            let end = match end {
                Some(invite::When::At(end)) => end,
                _ => start + chrono::Duration::minutes(30),
            };
            (When::At(start.to_utc()), When::At(end.to_utc()))
        }
        // A whole day overlaps nearly everything: nothing useful is said of it.
        (invite::When::Day(_), _) => return None,
    };
    Some(Event {
        id: String::new(),
        account: String::new(),
        calendar: String::new(),
        uid: invitation.uid.clone(),
        series: None,
        original: None,
        changed_alone: false,
        title: invitation.title.clone().unwrap_or_default(),
        start,
        end,
        place: String::new(),
        notes: String::new(),
        join: None,
        page: None,
        organizer: None,
        guests: Vec::new(),
        mine: false,
        can_change: false,
        answer: None,
        free: false,
        private: false,
        marked_private: false,
        can_set_free: false,
        can_set_private: false,
        reminder: None,
        color: None,
    })
}

#[cfg(test)]
mod tests {
    use super::super::book::tests::{at, event};
    use super::*;

    #[test]
    fn an_invitation_is_to_every_time_only_when_it_says_that_it_repeats() {
        use invite::Occurrence::{At, Every, Only, Unread};
        let mut standup = event(("work", "team"), "one", at(22, 9, 30), at(22, 10, 0));
        let mut invitation = invite::events(crate::data::SAMPLE_INVITE).remove(0);
        let (this, all) = (Some(Times::This), Some(Times::All));
        let named = At(invitation.start);
        for (occurrence, alone, one_of_many) in [
            (Only, this, None),
            (Every, this, all),
            (named, this, this),
            (Unread, None, None),
        ] {
            invitation.occurrence = occurrence;
            standup.series = None;
            assert_eq!(times_of(&invitation, &standup), alone, "{occurrence:?}");
            standup.series = Some("standup".into());
            assert_eq!(
                times_of(&invitation, &standup),
                one_of_many,
                "{occurrence:?}"
            );
        }
    }
}
