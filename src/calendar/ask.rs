//! Moving a meeting out of the way of another: the free times to choose from, and the email
//! that asks its organizer for one of them. Nothing goes out before Send, and Undo takes it
//! back as it does a message.

use nimbra_core::calendar::{Answer, Draft, Guest, Times};

use super::book::Stretch;
use super::card::said_times;
use super::changes::Change;
use super::grid::{accent, title_of, whens};
use super::solve::{Gets, Shown};
use super::sync::Done;
use super::*;
use crate::ai::{
    self, Update,
    actions::Action as Help,
    model::AiError,
    prompt::{Job as ToImprove, tidy},
    settings as ai_settings,
};
use crate::input::{InputEvent, TextInput};
use crate::theme::mixed;
use crate::ui::sentence;
use crate::when;

/// An email about a meeting that moves: its organizer is asked, or the guests of the user's
/// own are told.
#[derive(Clone)]
struct Letter {
    event: Event,
    at: Stretch,
    /// Something else is on where it is: the request says so.
    conflict: bool,
    /// To the guests: the meeting moves whatever they say.
    tells: bool,
    /// Which of those on screen it is, for the ids of what it is drawn with.
    n: usize,
}

impl Letter {
    fn about(&self) -> EventKey {
        EventKey::of(&self.event)
    }

    fn to(&self) -> Vec<&Guest> {
        if self.tells {
            solve::who_is_told(&self.event)
        } else {
            self.event.to_ask().into_iter().collect()
        }
    }

    fn said(&self, now: DateTime<Local>) -> solve::Said<'_> {
        solve::Said {
            event: &self.event,
            to: self.at,
            conflict: self.conflict,
            tells: self.tells,
            now,
        }
    }

    fn addresses(&self) -> Vec<String> {
        self.to().iter().map(|who| who.email.clone()).collect()
    }
}

/// The message of a letter, being written in its place.
pub struct Message {
    about: EventKey,
    input: Entity<TextInput>,
    _typed: gpui::Subscription,
}

impl Message {
    pub fn about_mut(&mut self) -> &mut EventKey {
        &mut self.about
    }
}

impl Writing {
    pub fn about_mut(&mut self) -> &mut EventKey {
        &mut self.about
    }
}

/// Writing help at work on a letter.
pub struct Writing {
    about: EventKey,
    at: Stretch,
    /// Started by itself, to write like the user: the message made here can go meanwhile.
    by_itself: bool,
    _task: Task<()>,
}

/// How long the time of a meeting has to stay before the help writes about it: it may be
/// dragged again.
const SETTLED: std::time::Duration = std::time::Duration::from_millis(700);

/// What the help is asked for with "Write like me" on, of a letter that `tells` or asks. Which
/// of the two it is, is said here: models took one for the other. The draft that goes with it
/// is facts (`Said::facts`).
fn like_me(tells: bool) -> String {
    let what = if tells {
        "Tell them I moved our meeting, and to when. It is done: ask nothing, and do not ask \
whether it suits them."
    } else {
        "Ask them whether we can move our meeting to the new time. It is a question: nothing has \
moved yet."
    };
    format!(
        "{what} The draft so far is a list of facts, not text to keep. Start with my usual \
greeting and their first name, then one or two short sentences, as I would type them. Do not \
say what the meeting is called: it is in the subject. Say each day once. Keep the clock \
times exact; days can be shorter, but keep the number a day has. If there is a conflict, say so \
in a few words; never make up a reason, and add no detail, promise or other question. Write in {}.",
        crate::i18n::language().label()
    )
}

/// How wide the meetings being moved are, beside the page.
pub const PLAN: f32 = 340.;

/// The serials of the emails the calendar sends, clear of the composers' and the
/// assistants'.
const MAIL_SERIALS: u64 = 1 << 50;

/// How many letters there can be at once (`Letter::n`).
const LETTERS: u64 = 3;

impl Nimbra {
    /// Whether another time can be asked for, or given, for this meeting: a timed one still
    /// to come, that is the user's or has someone to ask.
    pub(super) fn can_move(&self, event: &Event) -> bool {
        !event.start.is_day()
            && event.start.moment() > self.calendar.now()
            && self.calendar.asked_of(event).is_none()
            && (self.is_editable(event) || self.can_ask(event))
    }

    /// Why nobody can be asked for another time of this meeting: a calendar organises it, and
    /// its provider does not say who made it. `None` for any other.
    pub(super) fn nobody_to_ask(&self, event: &Event) -> Option<SharedString> {
        let organizer = event.organizer.as_ref().filter(|_| !event.mine)?;
        let is_nobody = organizer.is_calendar() && event.to_ask().is_none();
        (is_nobody && !self.is_editable(event)).then(|| {
            t!(
                "calendar-nobody-to-ask",
                name = solve::first_name(organizer)
            )
        })
    }

    /// Whether its organizer can be written to: there is one, and an account to write from.
    fn can_ask(&self, event: &Event) -> bool {
        !event.mine
            && event.to_ask().is_some()
            && (self.is_demo() || self.asks_from(event).is_some())
    }

    /// Starts moving `moving`, out of the way of `keep` when there is one, which gets what is
    /// beside it.
    pub(super) fn solve(
        &mut self,
        keep: Option<solve::Kept>,
        moving: EventKey,
        cx: &mut Context<Self>,
    ) {
        let now = self.calendar.now();
        let on_top = keep
            .as_ref()
            .is_some_and(|(_, gets)| matches!(gets, Gets::Time(_)));
        if !on_top && self.is_plan_waiting(cx) {
            return;
        }
        let book = &self.calendar.book;
        let Some(event) = book.find(&moving) else {
            return;
        };
        let keep = keep
            .as_ref()
            .and_then(|(key, gets)| Some((book.find(key)?, *gets)));
        let known = self.knows_calendar_on(event.start.moment().date_naive());
        let closed = |day| !self.knows_calendar_on(day);
        let solving = Solving::new(book, keep, event, now, closed);
        // What was written to the organizer of the one put on top is kept.
        let solving = solving.map(|mut solving| {
            if let Some(before) = self.calendar.solving.as_ref().filter(|_| on_top) {
                solving.written = before.written.clone();
            }
            solving
        });
        // The meeting put on top of it stays there, to be moved alone.
        if solving.is_some() || !on_top {
            self.calendar.close_over();
        }
        if solving.is_none() {
            self.notice = Some(if known {
                t!("calendar-no-free-time")
            } else {
                t!("calendar-not-all-read")
            });
            cx.notify();
            return;
        }
        self.calendar.solving = solving;
        self.pending_focus = Some(self.focus.clone());
        if self.calendar.open {
            self.write_like_me(cx);
            self.show_picked_time(cx);
        } else {
            self.pick_beside_mail(cx);
        }
        cx.notify();
    }

    /// The day beside the mail, for the meeting that moves to be given a time there, or the
    /// calendar's page in a window too narrow for it.
    pub(super) fn pick_beside_mail(&mut self, cx: &mut Context<Self>) {
        let calendar = &self.calendar;
        let Some(solving) = &calendar.solving else {
            return;
        };
        // Where it is, first; where it was put, once it was.
        let time = if solving.placed {
            Some(solving.picked())
        } else {
            let moving = calendar.book.find(&solving.moving);
            moving.map(|moving| (moving.start.moment(), moving.end.moment()))
        };
        let Some((start, end)) = time else {
            return;
        };
        self.look_at_day(start.date_naive(), cx);
        if self.calendar.open {
            self.bring_plan_along();
            self.write_like_me(cx);
            return self.show_picked_time(cx);
        }
        self.show_plan(Shown::Hours);
        self.calendar.message = None;
        self.reveal_in_panel(start, end);
        cx.notify();
    }

    pub(super) fn show_plan(&mut self, shown: Shown) {
        if let Some(solving) = &mut self.calendar.solving {
            solving.shown = shown;
        }
        self.calendar.aimed = None;
    }

    /// The page on the day of the time picked.
    fn show_picked_time(&mut self, cx: &mut Context<Self>) {
        let Some((start, end)) = self.calendar.solving.as_ref().map(Solving::picked) else {
            return;
        };
        if self.calendar.prefs.span == Span::Month {
            self.set_calendar_span(Span::Week, cx);
        }
        let day = start.date_naive();
        if !self.calendar.days().contains(&day) {
            self.show_day(day, cx);
        }
        self.reveal_on_page(start, end);
    }

    /// 1, 2 and 3, or a click on a time.
    pub(super) fn pick_time(&mut self, pick: usize, cx: &mut Context<Self>) {
        let Some(solving) = &mut self.calendar.solving else {
            return;
        };
        let (moving, was) = (solving.moving.clone(), solving.picked());
        solving.choose(pick);
        let now = solving.picked();
        if solving.shown == Shown::Hours {
            self.show_plan(Shown::Panel);
        }
        self.say_new_time(&moving, was, now, cx);
        if self.calendar.open {
            self.show_picked_time(cx);
        }
        cx.notify();
    }

    /// An event was let go at another time: it moves there, or its organizer is asked to
    /// move it.
    pub(super) fn move_event(&mut self, event: Event, to: Stretch, cx: &mut Context<Self>) {
        if self
            .calendar
            .solving
            .as_ref()
            .is_some_and(|solving| solving.moving.is(&event))
        {
            if let Some(solving) = &mut self.calendar.solving {
                let was = solving.picked();
                solving.place(to);
                if solving.shown == Shown::Hours {
                    self.show_plan(Shown::Panel);
                }
                self.say_new_time(&EventKey::of(&event), was, to, cx);
            }
            cx.notify();
            return;
        }
        if self.put_in_plan(&event, to, cx) {
            return;
        }
        let mine = self.is_editable(&event);
        // Which of its times is asked in its form, as when it is changed there.
        if mine && event.series.is_some() {
            if self.is_plan_waiting(cx) {
                return;
            }
            self.edit_event_at(event, to, cx);
            self.ask_times(cx);
            return;
        }
        // Of whole days, that is said in its form, which has them.
        if mine && event.start.is_day() && !event.guests.is_empty() {
            if self.is_plan_waiting(cx) {
                return;
            }
            return self.edit_event_at(event, to, cx);
        }
        let shown = if self.calendar.open {
            Shown::Page
        } else {
            Shown::Panel
        };
        let placed = Solving::placed(&event, to, shown);
        // Its guests hear of it, its organizer is asked, or the meeting it falls on can move
        // too: that is said, and sent, by hand.
        if !mine || !event.guests.is_empty() || self.way_out_of_placed(&placed).is_some() {
            if self.is_plan_waiting(cx) {
                return;
            }
            self.calendar.close_over();
            self.calendar.solving = Some(placed);
            self.write_like_me(cx);
            // A month has no hours to say it beside.
            if self.calendar.open && self.calendar.prefs.span == Span::Month {
                self.show_picked_time(cx);
            }
            cx.notify();
            return;
        }
        self.calendar.close_over();
        let title = title_of(&event);
        let done = Done {
            label: t!("calendar-moved", title = title.as_ref()),
            changes: vec![moved(&event, to)],
            ..Done::default()
        };
        self.change_calendar(done, cx);
    }

    /// Meetings are being moved already, which is said: others have to wait for them.
    fn is_plan_waiting(&mut self, cx: &mut Context<Self>) -> bool {
        let waits = self.calendar.is_planning();
        if waits {
            self.notice = Some(t!("calendar-plan-first"));
            let in_panel = |solving: &Solving| solving.shown != Shown::Page;
            if self.calendar.solving.as_ref().is_some_and(in_panel) && !self.calendar.open {
                self.open_day_panel(cx);
            }
            cx.notify();
        }
        waits
    }

    /// The cross and "Cancel": nothing moves, and nobody hears of it.
    pub(super) fn drop_plan(&mut self, cx: &mut Context<Self>) {
        self.calendar.drop_plan();
        self.pending_focus = Some(self.focus.clone());
        cx.notify();
    }

    /// `event` was let go at another time, being the other meeting of those that move: the one
    /// put on top, or the one it was put on. Whether it is.
    fn put_in_plan(&mut self, event: &Event, to: Stretch, cx: &mut Context<Self>) -> bool {
        let Some(solving) = &self.calendar.solving else {
            return false;
        };
        let is_kept = solving.keep.as_ref().is_some_and(|(key, _)| key.is(event));
        if let Some(was) = solving.kept_at().filter(|_| is_kept) {
            if let Some(solving) = &mut self.calendar.solving {
                solving.keep = Some((EventKey::of(event), Gets::Time(to)));
            }
            self.say_new_time(&EventKey::of(event), was, to, cx);
            cx.notify();
            return true;
        }
        let way = self.way_out_of_placed(solving);
        let Some((keep, moving, _)) = way.filter(|(_, moving, _)| moving.is(event)) else {
            return false;
        };
        self.solve(keep, moving, cx);
        if let Some(solving) = &mut self.calendar.solving {
            let (moving, was) = (solving.moving.clone(), solving.picked());
            solving.place(to);
            if solving.shown == Shown::Hours {
                self.show_plan(Shown::Panel);
            }
            self.say_new_time(&moving, was, to, cx);
        }
        if self.calendar.open {
            self.show_picked_time(cx);
        }
        cx.notify();
        true
    }

    /// A click on the hours while a meeting is being moved: it goes there. Beside the mail,
    /// it opens there into what is sent.
    pub(super) fn place_at(&mut self, start: DateTime<Local>, cx: &mut Context<Self>) {
        if let Some(solving) = &mut self.calendar.solving {
            let (moving, was) = (solving.moving.clone(), solving.picked());
            let now = (start, start + (was.1 - was.0));
            solving.place(now);
            if solving.shown == Shown::Hours {
                self.open_from_hours(now, cx);
                self.show_plan(Shown::Panel);
            }
            self.say_new_time(&moving, was, now, cx);
        }
        self.calendar.aimed = None;
        cx.notify();
    }

    /// The way out for a meeting put on top of another: that one moves too. The organizer of
    /// the one that is not the user's is asked.
    pub(super) fn way_out_of_placed(
        &self,
        solving: &Solving,
    ) -> Option<(Option<solve::Kept>, EventKey, SharedString)> {
        let book = &self.calendar.book;
        let placed = book.find(&solving.moving)?;
        if !solving.placed || solving.keep.is_some() || placed.start.is_day() {
            return None;
        }
        let met = solving.in_the_way(book)?;
        // One organizer is asked at a time.
        let can_both = self.is_editable(placed) || self.is_editable(met);
        if !can_both || !self.calendar_shows(met) || !self.can_move(met) {
            return None;
        }
        let title = title_of(met);
        let label = match met.to_ask().filter(|_| !self.is_editable(met)) {
            Some(organizer) => t!(
                "calendar-ask-title",
                name = solve::first_name(organizer),
                title = title.as_ref()
            ),
            None => t!("calendar-move-title", title = title.as_ref()),
        };
        let keep = (EventKey::of(placed), Gets::Time(solving.picked()));
        Some((Some(keep), EventKey::of(met), label))
    }

    /// The user's first name, to sign with, as the account it goes from has it.
    fn signs_as(&self, event: &Event) -> String {
        if self.is_demo() {
            return sample::ME.into();
        }
        let name = match self.asks_from(event) {
            Some((_, Some(from))) if !from.name.is_empty() => from.name,
            Some((account, _)) => account.name.clone(),
            None => String::new(),
        };
        name.split_whitespace().next().unwrap_or_default().into()
    }

    /// The mail account a request goes from, and its alias when it is not from its own
    /// address: the address the organizer invited, the calendar's, whichever account has it.
    /// Else an account of the calendar's Space: what is work never goes from home.
    fn asks_from(
        &self,
        event: &Event,
    ) -> Option<(&crate::settings::AccountRef, Option<mail::Person>)> {
        let accounts = &self.calendar.prefs.accounts;
        let calendar = accounts
            .iter()
            .find(|account| account.id == event.account)?;
        let mut on = self.settings.on_accounts();
        if let Some(account) = on.find(|account| account.owns(&calendar.email)) {
            return Some((account, self.alias_from(&account.id, &calendar.email)));
        }
        let space = self.calendar_spaces().remove(&event.account);
        let of_its_space: Vec<_> = self
            .settings
            .on_accounts()
            .filter(|account| {
                space
                    .as_ref()
                    .is_none_or(|space| self.settings.space_of(&account.id) == space)
            })
            .collect();
        let account = of_its_space
            .iter()
            .find(|account| account.id == self.account_id)
            .or(of_its_space.first())?;
        Some((account, account.default_from()))
    }

    /// The address the request goes from, as its box says.
    fn asks_as(&self, event: &Event) -> Option<String> {
        if self.is_demo() {
            let accounts = &self.calendar.prefs.accounts;
            let account = accounts.iter().find(|a| a.id == event.account)?;
            return Some(account.email.clone());
        }
        let (account, from) = self.asks_from(event)?;
        Some(from.map_or_else(|| account.email.clone(), |from| from.address))
    }

    /// The signature the request goes with, under its words, as text.
    fn asking_signature(&self, event: &Event) -> Option<String> {
        let (account, from) = self.asks_from(event)?;
        let (_, html) = self.default_signature_for(&account.id, from.as_ref())?;
        let text = nimbra_core::signature::to_text(&html);
        (!text.trim().is_empty()).then_some(text)
    }

    /// The email as it is now: the user's words, the help's, or those made here.
    fn words_of(&self, solving: &Solving, letter: &Letter) -> String {
        let written = solving.written(&letter.about());
        written
            .and_then(|written| written.words.clone())
            .unwrap_or_else(|| self.made_words(letter))
    }

    fn made_words(&self, letter: &Letter) -> String {
        let me = self.signs_as(&letter.event);
        letter.said(self.calendar.now()).words(&me)
    }

    /// The meeting whose organizer is written to, and the time asked for: the one that moves,
    /// or the one put on top of it. `None` when both are the user's own.
    fn request_of(&self, solving: &Solving) -> Option<Letter> {
        let book = &self.calendar.book;
        let moving = book.find(&solving.moving)?;
        if !self.is_editable(moving) {
            return Some(Letter {
                event: moving.clone(),
                at: solving.picked(),
                conflict: solving.keep.is_some() || self.clash_with(moving).is_some(),
                tells: false,
                n: 0,
            });
        }
        let (kept, at) = solving.kept(book).zip(solving.kept_at())?;
        (!self.is_editable(kept)).then(|| Letter {
            event: kept.clone(),
            at,
            conflict: self.clash_with(kept).is_some(),
            tells: false,
            n: 0,
        })
    }

    /// The emails there can be about what moves: the request, and word to the guests of the
    /// user's own meetings.
    fn letters(&self, solving: &Solving) -> Vec<Letter> {
        let book = &self.calendar.book;
        let moves = [
            book.find(&solving.moving).zip(Some(solving.picked())),
            solving.kept(book).zip(solving.kept_at()),
        ];
        let notes = moves.into_iter().enumerate().filter_map(|(i, moves)| {
            let (event, at) = moves?;
            let tells = self.is_editable(event)
                && !solve::who_is_told(event).is_empty()
                && (self.is_demo() || self.asks_from(event).is_some());
            tells.then(|| Letter {
                event: event.clone(),
                at,
                conflict: false,
                tells: true,
                n: i + 1,
            })
        });
        let notes: Vec<_> = notes.collect();
        self.request_of(solving).into_iter().chain(notes).collect()
    }

    fn letter_about(&self, solving: &Solving, about: &EventKey) -> Option<Letter> {
        let mut letters = self.letters(solving).into_iter();
        letters.find(|letter| about.is(&letter.event))
    }

    /// Whether the email is sent: the user may tell an organizer themselves, and guests have
    /// their calendar's own update.
    fn goes(&self, solving: &Solving, letter: &Letter) -> bool {
        let said = solving.written(&letter.about());
        said.and_then(|written| written.goes)
            .unwrap_or(!letter.tells)
    }

    /// "Don't send", "Write to" and "Add a message": whether the email about a meeting goes.
    /// One that does is there to be written in, whatever the help makes of it meanwhile.
    fn send_letter(&mut self, about: &EventKey, goes: bool, cx: &mut Context<Self>) {
        self.calendar.writing.retain(|w| w.about != *about);
        if self.is_written_in(about) {
            self.calendar.message = None;
        }
        if let Some(solving) = &mut self.calendar.solving {
            solving.writing(about).goes = Some(goes);
        }
        self.pending_focus = Some(self.focus.clone());
        self.write_like_me(cx);
        if goes {
            self.open_letter(about, cx);
        }
        cx.notify();
    }

    /// Its field is open.
    fn is_written_in(&self, about: &EventKey) -> bool {
        let message = self.calendar.message.as_ref();
        message.is_some_and(|message| message.about == *about)
    }

    /// The meeting that made room goes back where it is, and the one put on top of it stays
    /// where it was put.
    fn keep_the_other(&mut self, cx: &mut Context<Self>) {
        let Some(solving) = &self.calendar.solving else {
            return;
        };
        let Some((kept, at)) = solving.kept(&self.calendar.book).zip(solving.kept_at()) else {
            return;
        };
        let mut placed = Solving::placed(kept, at, solving.shown);
        // What was written about that one is kept.
        placed.written = solving.written.clone();
        placed.written.retain(|written| written.about.is(kept));
        self.calendar.solving = Some(placed);
        self.calendar.message = None;
        self.calendar.aimed = None;
        self.pending_focus = Some(self.focus.clone());
        self.write_like_me(cx);
        cx.notify();
    }

    /// ⌘↩ and the button: the meeting moves, or its organizer is asked to move it, and the
    /// one it made room for gets its yes, or the time it was put at.
    pub(super) fn send_ask(&mut self, cx: &mut Context<Self>) {
        if !self.is_ask_on_screen() {
            return;
        }
        let Some(solving) = self.calendar.solving.clone() else {
            return;
        };
        let book = &self.calendar.book;
        let Some(moving) = book.find(&solving.moving).cloned() else {
            return;
        };
        if self.is_send_blocked(&solving) {
            return;
        }
        let kept = solving.keep.as_ref();
        let kept = kept.and_then(|(key, gets)| Some((book.find(key)?, *gets)));
        let with_it = kept.and_then(|(kept, gets)| match gets {
            Gets::Yes(times) => {
                let waits = self.is_answerable(kept) && kept.answer == Some(Answer::Waiting);
                waits.then(|| Change::Answer {
                    event: Box::new(kept.clone()),
                    answer: Answer::Yes,
                    times,
                })
            }
            Gets::Time(at) => self.is_editable(kept).then(|| moved(kept, at)),
        });
        let to = solving.picked();
        let title = title_of(&moving);
        let request = self.request_of(&solving);
        let with_it = if request.is_some() && self.is_editable(&moving) {
            Some(moved(&moving, to))
        } else {
            with_it
        };
        let mut mail = None;
        let mut notes = Vec::new();
        for letter in self.letters(&solving) {
            if !self.goes(&solving, &letter) {
                continue;
            }
            let words = self.words_of(&solving, &letter);
            match self.mail_of(&letter, &words) {
                Ok(Some(job)) if letter.tells => notes.push(sync::Note {
                    about: letter.about(),
                    mail: job,
                }),
                Ok(job) if !letter.tells => mail = job,
                Ok(_) => {}
                Err(why) => {
                    self.notice = Some(why);
                    cx.notify();
                    return;
                }
            }
        }
        for job in mail.iter().chain(notes.iter().map(|note| &note.mail)) {
            self.sends.push(job.clone());
            let keeping = job.clone();
            cx.background_executor()
                .spawn(async move { keeping.keep_asking() })
                .detach();
        }
        let untold = request.as_ref().is_some_and(|r| !self.goes(&solving, r));
        self.calendar.drop_plan();
        self.calendar.close_over();
        let done = match request {
            None => Done {
                label: t!("calendar-moved", title = title.as_ref()),
                changes: std::iter::once(moved(&moving, to)).chain(with_it).collect(),
                notes,
                ..Done::default()
            },
            Some(request) => {
                let name = request.event.to_ask().map(solve::first_name);
                let name = name.unwrap_or_default();
                Done {
                    label: match with_it.as_ref().filter(|_| untold) {
                        Some(Change::Update { event, .. }) => {
                            let title = title_of(event);
                            t!("calendar-moved", title = title.as_ref())
                        }
                        _ if untold => t!("calendar-gets-nothing", name = name),
                        _ => t!("calendar-asked", name = name),
                    },
                    changes: with_it.into_iter().collect(),
                    asked: Some(asked(&request.event, request.at)),
                    mail,
                    notes,
                }
            }
        };
        self.change_calendar(done, cx);
    }

    /// The help the user asked for is still writing, the time is no better than the one it
    /// has, or there is nothing to read.
    fn is_send_blocked(&self, solving: &Solving) -> bool {
        let is_blank =
            |letter: &Letter| self.goes(solving, letter) && solving.is_blank(&letter.about());
        solving.is_stuck(&self.calendar.book)
            || self.calendar.writing.iter().any(|w| !w.by_itself)
            || self.letters(solving).iter().any(is_blank)
    }

    /// The email, ready for the outbox. `None` with the sample: nothing is sent.
    fn mail_of(&mut self, letter: &Letter, words: &str) -> Result<Option<Arc<Job>>, SharedString> {
        if self.is_demo() {
            return Ok(None);
        }
        let failed = || t!("calendar-ask-failed");
        let to = letter.addresses().join(", ");
        let (account, from) = self.asks_from(&letter.event).ok_or_else(failed)?;
        let account_id = account.id.clone();
        let title = title_of(&letter.event);
        let subject = if letter.tells {
            t!("calendar-moved", title = title.as_ref())
        } else {
            t!("calendar-ask-subject", title = title.as_ref())
        };
        let mut outgoing =
            crate::mcp::drafts::new_message(&self.settings, account, from, (&to, &subject, words));
        outgoing.protection = self.new_protection(&account_id);
        crate::outbox::ready(&outgoing).map_err(|_| failed())?;
        if let Some(problem) = self.protection_problem(&account_id, &outgoing) {
            return Err(problem);
        }
        let client = self.client_for(Some(&account_id)).ok_or_else(failed)?;
        let store = self.store_of(&account_id);
        let mail = QueuedMail {
            draft_id: None,
            outgoing,
        };
        // Those of one plan go together, each with a serial of its own.
        let serial = self.calendar.sync.next_serial() * LETTERS + letter.n as u64;
        let serial = MAIL_SERIALS + serial;
        Job::new(account_id, serial, client, store, mail)
            .map(Some)
            .map_err(|_| failed())
    }

    /// The message about `event` names `now` in place of `was`, whatever else the user wrote
    /// in it.
    fn say_new_time(
        &mut self,
        event: &EventKey,
        was: Stretch,
        now: Stretch,
        cx: &mut Context<Self>,
    ) {
        self.calendar.writing.retain(|w| w.about != *event);
        let now_is = self.calendar.now();
        let solving = self.calendar.solving.as_ref();
        let letter = solving.and_then(|solving| self.letter_about(solving, event));
        if let (Some(solving), Some(letter)) = (&mut self.calendar.solving, letter) {
            let said = |to| solve::Said {
                to,
                ..letter.said(now_is)
            };
            solving.say_new_time(said(was), said(now));
        }
        self.show_message(cx);
        self.write_like_me(cx);
    }

    /// The field has the message as it is now, and can be typed in unless the help is at
    /// work on it.
    fn show_message(&mut self, cx: &mut Context<Self>) {
        let calendar = &self.calendar;
        let (Some(message), Some(solving)) = (&calendar.message, &calendar.solving) else {
            return;
        };
        let Some(letter) = self.letter_about(solving, &message.about) else {
            return;
        };
        let words = self.words_of(solving, &letter);
        let mut writing = calendar.writing.iter();
        let busy = writing.any(|w| w.about == message.about && !w.by_itself);
        message.input.update(cx, |input, cx| {
            if input.text() != words {
                let end = words.len();
                input.set(words, end, cx);
            }
            input.set_disabled(busy, cx);
        });
    }

    /// Writes the message where it is: a click on its words.
    pub(super) fn edit_letter(&mut self, about: &EventKey, cx: &mut Context<Self>) {
        let writing = &mut self.calendar.writing;
        // From here on the words are the user's: the help does not change them by itself.
        writing.retain(|w| w.about != *about || !w.by_itself);
        if writing.iter().any(|w| w.about == *about) {
            return;
        }
        self.open_letter(about, cx);
    }

    /// Opens the field of a message, with the keys in it.
    fn open_letter(&mut self, about: &EventKey, cx: &mut Context<Self>) {
        use gpui::Focusable as _;
        if !self.is_written_in(about) {
            let t = self.theme();
            let solving = self.calendar.solving.as_ref();
            let Some(letter) = solving.and_then(|solving| self.letter_about(solving, about)) else {
                return;
            };
            let to = letter.addresses().join(", ");
            let input = cx.new(|cx| {
                let mut input = TextInput::new(cx, "", t.text3, t.violet);
                input.multiline();
                input.tab_moves_focus();
                input.set_label(t!("calendar-ask-to", address = to));
                input
            });
            let key = about.clone();
            let typed = cx.subscribe(&input, move |this, input, event, cx| match event {
                InputEvent::Changed => {
                    let text = input.read(cx).text();
                    // The help does not write over what the user types.
                    this.calendar.writing.retain(|w| w.about != key);
                    if let Some(solving) = &mut this.calendar.solving {
                        solving.write(&key, text);
                    }
                    cx.notify();
                }
                InputEvent::Enter => this.send_ask(cx),
                _ => {}
            });
            self.calendar.message = Some(Message {
                about: about.clone(),
                input,
                _typed: typed,
            });
            self.show_message(cx);
        }
        if let Some(message) = &self.calendar.message {
            self.pending_focus = Some(message.input.read(cx).focus_handle(cx));
        }
        cx.notify();
    }

    /// The message is written: it stays as it is, and the calendar has the keys again.
    /// Whether it was being written.
    pub(super) fn stop_editing_ask(&mut self, cx: &mut Context<Self>) -> bool {
        let was_editing = self.calendar.message.take().is_some();
        if was_editing {
            self.pending_focus = Some(self.focus.clone());
            cx.notify();
        }
        was_editing
    }

    /// With "Write like me" on, the emails that go are written the way the user writes, once
    /// their times are settled: never over the user's own words, and once for each time.
    /// Until then, and when that fails, there are the words made here.
    fn write_like_me(&mut self, cx: &mut Context<Self>) {
        let solving = self.calendar.solving.clone();
        // A time is picked first.
        let Some(solving) = solving.filter(|solving| solving.shown != Shown::Hours) else {
            self.calendar.writing.clear();
            return;
        };
        let letters = self.letters(&solving);
        self.calendar.writing.retain(|writing| {
            let letter = letters
                .iter()
                .find(|letter| letter.about() == writing.about);
            letter.is_some_and(|letter| letter.at == writing.at)
        });
        let settings = ai_settings::load();
        let action = |tells| Help::Write {
            instruction: like_me(tells),
        };
        if !settings.voice || !settings.ready() || settings.needs_notice_for(&action(false)) {
            return;
        }
        for letter in letters {
            let about = letter.about();
            let written = solving.written(&about);
            let is_done = written.is_some_and(|written| {
                written.words.is_some() || written.helped == Some(letter.at)
            });
            let is_on = self.calendar.writing.iter().any(|w| w.about == about);
            if self.goes(&solving, &letter) && !is_done && !is_on && !self.is_written_in(&about) {
                self.help_with(&letter, action(letter.tells), true, cx);
            }
        }
    }

    /// "Improve": has writing help say it better. Its answer takes the message's place.
    fn help_ask(&mut self, about: &EventKey, cx: &mut Context<Self>) {
        let solving = self.calendar.solving.as_ref();
        if let Some(letter) = solving.and_then(|solving| self.letter_about(solving, about)) {
            self.calendar.writing.retain(|w| w.about != *about);
            self.help_with(&letter, Help::Improve, false, cx);
            self.show_message(cx);
            cx.notify();
        }
    }

    fn help_with(
        &mut self,
        letter: &Letter,
        action: Help,
        by_itself: bool,
        cx: &mut Context<Self>,
    ) {
        let settings = ai_settings::load();
        let Some(solving) = &self.calendar.solving else {
            return;
        };
        let account = self
            .asks_from(&letter.event)
            .map(|(account, _)| &account.id);
        let account = account.unwrap_or(&self.account_id);
        let voice = self.voice_of(&settings, account, letter.addresses());
        let me = self.signs_as(&letter.event);
        // Nimbra adds the signature: without one, the email ends with the user's name.
        let signs = self.asking_signature(&letter.event).is_none();
        let sign = Some(me.clone()).filter(|me| by_itself && signs && !me.is_empty());
        let job = ToImprove {
            subject: letter.event.title.clone(),
            text: if by_itself {
                letter.said(self.calendar.now()).facts()
            } else {
                self.words_of(solving, letter)
            },
            me,
            budget: settings.budget(),
            ..Default::default()
        };
        let (about, at) = (letter.about(), letter.at);
        let was = letter.event.start.moment();
        let new_day = was.date_naive() != at.0.date_naive();
        let day = solve::day_said(at.0.date_naive(), self.calendar.now());
        let key = about.clone();
        let task = cx.spawn(async move |this, cx| {
            use futures::StreamExt as _;
            if by_itself {
                cx.background_executor().timer(SETTLED).await;
            }
            let mut running = ai::start_like(action, job, voice, settings);
            let _stop = ai::StopOnDrop(running.cancel.clone());
            let mut text = String::new();
            let mut failed = None;
            while let Some(update) = running.updates.next().await {
                match update {
                    Update::Voice(_) => {}
                    Update::Text(more) => text.push_str(&more),
                    Update::Done => break,
                    Update::Cut => {
                        failed = Some(Some(t!("calendar-help-cut")));
                        break;
                    }
                    Update::Failed(error) => {
                        let told = !matches!(error, AiError::Cancelled);
                        failed = Some(told.then(|| crate::i18n::lookup(error.message_key(), None)));
                        break;
                    }
                }
            }
            this.update(cx, |this, cx| {
                this.calendar.writing.retain(|w| w.about != key);
                let text = tidy(&text);
                match (failed, &mut this.calendar.solving) {
                    (failed, Some(solving)) if by_itself => {
                        let written = solving.writing(&key);
                        written.helped = Some(at);
                        // It has to say when: the words made here do.
                        if failed.is_none() && names_time(&text, at, new_day.then_some(&*day)) {
                            written.words = Some(signed(text, sign.as_deref()));
                            written.by_help = true;
                        }
                    }
                    (Some(why), _) => this.notice = why.or(this.notice.take()),
                    (None, Some(solving)) if !text.is_empty() => solving.write(&key, text),
                    _ => {}
                }
                this.show_message(cx);
                cx.notify();
            })
            .ok();
        });
        self.calendar.writing.push(Writing {
            about,
            at,
            by_itself,
            _task: task,
        });
        cx.notify();
    }

    /// What is said of a time picked that nothing known is in the way of.
    fn over_times(&self, t: &Theme, solving: &Solving) -> (SharedString, Hsla) {
        let (words, ink) = if self.knows_calendar_between(solving.picked()) {
            (t!("calendar-next-free-times"), t.text2)
        } else {
            (t!("calendar-not-all-read"), t.amber)
        };
        (words, crate::theme::readable_text_on(ink, t.raised, t.dark))
    }

    /// The button that does it all, and what it does in words.
    fn send_button(
        &self,
        t: &Theme,
        solving: &Solving,
        moving: &Event,
        cx: &mut Context<Self>,
    ) -> (Stateful<Div>, String) {
        let book = &self.calendar.book;
        let stuck = solving.is_stuck(book);
        let kept = solving.kept(book);
        let yes =
            kept.filter(|kept| solving.kept_at().is_none() && kept.answer == Some(Answer::Waiting));
        let request = self.request_of(solving);
        let moves = [
            self.is_editable(moving).then_some(moving),
            kept.filter(|kept| solving.kept_at().is_some() && self.is_editable(kept)),
        ];
        let told = solve::told_by_moving(moves.map(|e| e.filter(|e| book.tells_guests(e))));
        let promise = if stuck {
            t!("calendar-pick-room-for-both").to_string()
        } else {
            self.promised(solving, moving, &told, yes)
        };
        let untold = request.as_ref().is_some_and(|r| !self.goes(solving, r));
        let mut letters = self.letters(solving).into_iter();
        let writes = letters.any(|letter| self.goes(solving, &letter));
        // The user's own meeting that moves with the one nobody is written about.
        let own = [Some(moving), kept.filter(|_| solving.kept_at().is_some())];
        let own = own
            .into_iter()
            .flatten()
            .find(|event| self.is_editable(event));
        let action = match (request.is_none(), told.is_empty(), yes.is_some()) {
            (false, ..) if !writes && yes.is_none() => match own {
                Some(own) => {
                    let title = title_of(own);
                    t!("calendar-move-title", title = title.as_ref())
                }
                None => t!("calendar-finish-untold"),
            },
            (false, ..) if !writes => t!("calendar-yes-untold"),
            (false, ..) => t!("calendar-send"),
            (true, false, _) => t!("calendar-send-update"),
            (true, true, true) => t!("calendar-yes-and-move"),
            (true, true, false) => t!("calendar-move"),
        };
        let blocked = self.is_send_blocked(solving);
        // Nothing goes to anyone: it is not lit as what sends is.
        let sends = !untold || own.is_some();
        let kind = if sends {
            ButtonKind::Primary
        } else {
            ButtonKind::Secondary
        };
        let send = button(t, kind, &action, None)
            .id("calendar-send")
            .reader_stop(self.key_stop("calendar-send", cx), 9., t.violet)
            .a11y_button(format!("{action}. {promise}"))
            .map(|d| {
                if blocked {
                    d.opacity(0.45).cursor_default()
                } else {
                    let d = if sends {
                        crate::ui::glow(d, "calendar-send", true)
                    } else {
                        d
                    };
                    d.press_soft().on_click(cx.listener(|this, _, _, cx| {
                        cx.stop_propagation();
                        this.send_ask(cx)
                    }))
                }
            });
        (send, promise)
    }

    /// The meetings being moved, beside the page: where each goes, and what its people get.
    /// It stays until it is sent or dropped.
    pub(super) fn plan_side(
        &self,
        t: &Theme,
        over: bool,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        let solving = self.calendar.solving.as_ref()?;
        let book = &self.calendar.book;
        let moving = book.find(&solving.moving)?;
        let (send, promise) = self.send_button(t, solving, moving, cx);
        let (over_times, ink) = self.over_times(t, solving);
        let met = solving.in_the_way(book);
        let conflict = met.map(|met| self.conflict_line(t, solving, met, cx));
        // Beside the mail, the hours of the day are what it is picked from.
        let in_panel = solving.shown != Shown::Page;
        let offers = solving.times.len() > 1 && !in_panel;
        let unsure = !self.knows_calendar_between(solving.picked());
        // What there is to choose or to settle about the one that moves.
        let choices = div()
            .flex()
            .flex_col()
            .gap(dp(8.))
            .when(met.is_none() && (offers || unsure), |d| {
                d.child(meta(over_times, ink))
            })
            .when(offers, |d| d.child(self.time_chips(t, solving, cx)))
            .children(conflict);
        let kept = solving.kept(book);
        // The meeting put on top of another comes first: it is the one the user moved.
        let first = kept.zip(solving.kept_at());
        let head = first.map_or(moving, |(kept, _)| kept);
        let block = || {
            div()
                .flex()
                .flex_col()
                .flex_none()
                .gap(dp(14.))
                .mt(dp(18.))
                .pt(dp(18.))
                .border_t_1()
                .border_color(t.border)
        };
        let mut blocks = Vec::new();
        match first {
            Some((kept, at)) => {
                // Making room for it settles one conflict: there may be another.
                let still = solving.kept_meets(book);
                blocks.push(
                    div()
                        .flex()
                        .flex_col()
                        .flex_none()
                        .gap(dp(12.))
                        .child(self.plan_title(t, kept, at, false, cx))
                        .children(still.map(|met| {
                            self.conflict_words(t, met)
                                .debug_selector(|| "calendar-still-meets".into())
                        })),
                );
                blocks.extend(
                    self.who_hears(t, solving, kept, cx)
                        .map(|d| block().child(d)),
                );
                let undo = self.quiet_button(
                    t,
                    ("calendar-keep-other", 0),
                    t!("calendar-cancel"),
                    t.text,
                    cx.listener(|this, _, _, cx| {
                        cx.stop_propagation();
                        this.keep_the_other(cx)
                    }),
                    cx,
                );
                let title = self.plan_second_title(t, moving, solving.picked());
                blocks.push(
                    block()
                        .child(
                            div()
                                .flex()
                                .items_start()
                                .justify_between()
                                .gap(dp(10.))
                                .child(title)
                                .child(undo),
                        )
                        .child(choices)
                        .children(self.who_hears(t, solving, moving, cx)),
                );
            }
            None => {
                blocks.push(
                    div()
                        .flex()
                        .flex_col()
                        .flex_none()
                        .gap(dp(12.))
                        .child(self.plan_title(t, moving, solving.picked(), in_panel, cx))
                        .child(choices),
                );
                blocks.extend(
                    self.who_hears(t, solving, moving, cx)
                        .map(|d| block().child(d)),
                );
            }
        }
        let close = icon_button(t, "x")
            .id("calendar-ask-close")
            .debug_selector(|| "calendar-plan-cancel".into())
            .reader_stop(self.key_stop("calendar-ask-close", cx), 7., t.violet)
            .role(gpui::Role::Button)
            .labelled_tip(t.dark, t!("calendar-plan-drop"), "")
            .press(t)
            .on_click(cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.drop_plan(cx)
            }));
        // Over the button: what stops it, or the yes that goes with it.
        let over_send = if solving.is_stuck(book) {
            let amber = crate::theme::readable_text_on(t.amber, t.raised, t.dark);
            Some(meta(promise, amber))
        } else {
            self.yes_with_it(solving).map(|yes| meta(yes, t.text2))
        };
        Some(
            div()
                .id("calendar-plan")
                .debug_selector(|| "calendar-plan".into())
                .role(gpui::Role::Group)
                .aria_label(t!("calendar-plan"))
                .occlude()
                .flex()
                .flex_col()
                .flex_none()
                .map(|d| if in_panel { d.w_full() } else { d.w(dp(PLAN)) })
                .h_full()
                .bg(t.raised)
                .border_l_1()
                .border_color(t.border)
                .text_size(dp(13.))
                .line_height(dp(18.))
                .when(over, |d| d.absolute().top_0().right_0())
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap(dp(8.))
                        .h(dp(48.))
                        .pl(dp(20.))
                        .pr(dp(12.))
                        .child(
                            div()
                                .flex_1()
                                .min_w(dp(0.))
                                .truncate()
                                .text_color(t.text2)
                                .child(title_of(head)),
                        )
                        .child(close),
                )
                .child(
                    div()
                        .id("calendar-plan-cards")
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_h(dp(0.))
                        .overflow_y_scroll()
                        .px(dp(20.))
                        .pt(dp(6.))
                        .pb(dp(20.))
                        .children(blocks),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_none()
                        .gap(dp(10.))
                        .px(dp(20.))
                        .pt(dp(14.))
                        .pb(dp(18.))
                        .children(over_send)
                        .child(send.w_full().justify_center().py(dp(9.))),
                ),
        )
    }

    /// "Elena gets your yes.": the answer that goes when the meeting in its way is moved.
    fn yes_with_it(&self, solving: &Solving) -> Option<String> {
        let Some((_, Gets::Yes(times))) = solving.keep else {
            return None;
        };
        let kept = solving.kept(&self.calendar.book)?;
        let organizer = kept.organizer.as_ref();
        let organizer = organizer.filter(|_| kept.answer == Some(Answer::Waiting))?;
        let yes = t!(
            "calendar-gets-your-yes",
            name = solve::first_name(organizer)
        );
        let which = said_times(kept, times);
        Some(which.map_or_else(|| yes.to_string(), |which| format!("{yes} {which}.")))
    }

    /// Words that are a button, in a line of the panel: they end where the line does.
    fn quiet_button(
        &self,
        t: &Theme,
        (name, n): (&'static str, usize),
        label: SharedString,
        ink: Hsla,
        on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let (hover, lit) = (t.hover, t.text);
        div()
            .id((name, n))
            .debug_selector(move || numbered(name, n))
            .reader_stop(self.key_stop((name, n), cx), 6., t.violet)
            .a11y_button(label.clone())
            .flex_none()
            .px(dp(8.))
            .py(dp(4.))
            .my(dp(-4.))
            .mr(dp(-8.))
            .rounded(dp(6.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(ink)
            .cursor_pointer()
            .hover(move |s| s.bg(hover).text_color(lit))
            .press_soft()
            .child(label)
            .on_click(on_click)
    }

    /// "Conflicts with Standup", on one line.
    fn conflict_words(&self, t: &Theme, met: &Event) -> Div {
        let words = if self.calendar_shows(met) {
            let title = title_of(met);
            t!("calendar-conflict", title = title.as_ref())
        } else {
            t!("calendar-busy-then")
        };
        div()
            .min_w(dp(0.))
            .truncate()
            .text_color(crate::theme::readable_text_on(t.amber, t.raised, t.dark))
            .child(words)
    }

    /// What the time picked runs into, and the way out of it, in one line.
    fn conflict_line(
        &self,
        t: &Theme,
        solving: &Solving,
        met: &Event,
        cx: &mut Context<Self>,
    ) -> Div {
        let way = self.way_out_of_placed(solving);
        let button = way.map(|(keep, moving, said)| {
            self.quiet_button(
                t,
                ("calendar-solve", 0),
                t!("calendar-move-other"),
                t.text,
                cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.solve(keep.clone(), moving.clone(), cx)
                }),
                cx,
            )
            .a11y_button(said.clone())
            .tooltip(tip(t.dark, said, "↵"))
        });
        div()
            .flex()
            .items_center()
            .gap(dp(10.))
            .child(self.conflict_words(t, met).flex_1())
            .children(button)
    }

    /// Where the meeting goes, in large, over where it is. `changes`: with a way back to the
    /// hours it was picked from.
    fn plan_title(
        &self,
        t: &Theme,
        event: &Event,
        (start, _): Stretch,
        changes: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let change = changes.then(|| {
            self.quiet_button(
                t,
                ("calendar-change-time", 0),
                t!("calendar-change-time"),
                t.text2,
                cx.listener(|this, _, _, cx| {
                    cx.stop_propagation();
                    this.pick_beside_mail(cx)
                }),
                cx,
            )
            .mt(dp(1.))
        });
        div()
            .flex()
            .flex_col()
            .flex_none()
            .gap(dp(4.))
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(dp(10.))
                    .child(
                        div()
                            .flex_1()
                            .min_w(dp(0.))
                            .text_size(dp(22.))
                            .line_height(dp(27.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(sentence(day_then_time(start).into())),
                    )
                    .children(change),
            )
            .child(instead_of(t, day_then_time(event.start.moment())))
    }

    /// The same of the meeting that makes room, with its name: the panel is titled with the
    /// other's.
    fn plan_second_title(&self, t: &Theme, event: &Event, (start, _): Stretch) -> Div {
        let was = event.start.moment();
        let said = |at: DateTime<Local>| {
            if start.date_naive() == was.date_naive() {
                when::local(at, when::TIME)
            } else {
                day_then_time(at)
            }
        };
        let title = title_of(event);
        let goes = t!(
            "calendar-goes-to",
            title = title.as_ref(),
            time = said(start)
        );
        let goes = goes.trim_end_matches(['.', '。']).to_string();
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(dp(0.))
            .gap(dp(2.))
            .child(
                div()
                    .text_size(dp(15.))
                    .line_height(dp(20.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(goes),
            )
            .child(instead_of(t, said(was)))
    }

    /// Who hears of what happens to `event`, and what they get: the email to its organizer,
    /// or its calendar's own update. `None` when nobody does.
    fn who_hears(
        &self,
        t: &Theme,
        solving: &Solving,
        event: &Event,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let letter = self.letter_about(solving, &EventKey::of(event));
        if let Some(letter) = &letter
            && (self.goes(solving, letter) || !letter.tells)
        {
            let message = self.asking_message(t, solving, letter, cx);
            return Some(message.into_any_element());
        }
        let told = solve::who_is_told(event);
        let (first, others) = told.split_first()?;
        let others = (!others.is_empty()).then_some(others.len());
        let line = match self.calendar.book.tells_guests(event) {
            true => self.person(t, first, others, t!("calendar-gets-new-time")),
            false => meta(t!("calendar-guests-not-told"), t.text2),
        };
        let write = letter.map(|letter| {
            let about = letter.about();
            let button = self.quiet_button(
                t,
                ("calendar-tell", letter.n),
                t!("calendar-add-message"),
                t.text,
                cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.send_letter(&about, true, cx)
                }),
                cx,
            );
            div().flex().ml(dp(-8.)).py(dp(4.)).child(button)
        });
        let column = div().flex().flex_col().gap(dp(10.));
        Some(column.child(line).children(write).into_any_element())
    }

    /// Someone, as over a message: their face, their name, and a line under it.
    fn person(&self, t: &Theme, guest: &Guest, others: Option<usize>, under: SharedString) -> Div {
        let name = if guest.name.trim().is_empty() {
            guest.email.clone()
        } else {
            guest.name.clone()
        };
        let name = match others {
            Some(others) => format!("{name} +{others}"),
            None => name,
        };
        div()
            .flex()
            .items_center()
            .gap(dp(10.))
            .child(div().flex_none().child(self.guest_face(guest, 28.)))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(dp(0.))
                    .child(
                        div()
                            .truncate()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(name),
                    )
                    .child(div().truncate().text_color(t.text2).child(under)),
            )
    }

    /// A meeting of the user's that moves has guests its server does not write to.
    fn has_untold_guests(&self, solving: &Solving, moving: &Event) -> bool {
        let book = &self.calendar.book;
        let kept = solving.kept(book).filter(|_| solving.kept_at().is_some());
        let mut moves = [Some(moving), kept].into_iter().flatten();
        moves.any(|event| {
            self.is_editable(event) && !event.guests.is_empty() && !book.tells_guests(event)
        })
    }

    /// What sending does, in words: who is asked or told of what, and who gets a `yes`.
    fn promised(
        &self,
        solving: &Solving,
        moving: &Event,
        told: &[String],
        yes: Option<&Event>,
    ) -> String {
        let at = |(start, _): Stretch| when::local(start, when::WEEKDAY_DAY_TIME);
        let mut said = Vec::new();
        let request = self.request_of(solving);
        if let Some(request) = &request {
            let name = request.event.to_ask().map(solve::first_name);
            let (name, time) = (name.unwrap_or_default(), at(request.at));
            said.push(if !self.goes(solving, request) {
                t!("calendar-untold", name = name)
            } else {
                t!("calendar-will-be-asked", name = name, time = time)
            });
        }
        // With one that moves alone, its time is over the button already.
        let kept = solving.kept(&self.calendar.book).zip(solving.kept_at());
        let both = kept.map(|kept| [Some(kept), Some((moving, solving.picked()))]);
        for (event, to) in both.into_iter().flatten().flatten() {
            if self.is_editable(event) {
                let title = title_of(event);
                let (title, time) = (title.as_ref(), at(to));
                said.push(t!("calendar-goes-to", title = title, time = time));
            }
        }
        match told {
            [] if self.has_untold_guests(solving, moving) => {
                said.push(t!("calendar-guests-not-told"));
            }
            [] if request.is_none() => said.push(t!("calendar-nobody-told")),
            [] => {}
            [name] => said.push(t!("calendar-gets-update", name = name.as_str())),
            _ => said.push(t!("calendar-guests-told", n = told.len())),
        }
        if let Some(organizer) = yes.and_then(|kept| kept.organizer.as_ref()) {
            let name = solve::first_name(organizer);
            said.push(t!("calendar-gets-your-yes", name = name));
        }
        if let (Some(kept), Some((_, Gets::Yes(times)))) = (yes, &solving.keep)
            && let Some(which) = said_times(kept, *times)
        {
            said.push(format!("{which}.").into());
        }
        said.join(" ")
    }

    /// The times to choose from, as buttons.
    fn time_chips(&self, t: &Theme, solving: &Solving, cx: &mut Context<Self>) -> Div {
        let choices = solving.times.iter().enumerate();
        div()
            .flex()
            .flex_wrap()
            .gap(dp(6.))
            .children(choices.map(|(i, (start, _))| {
                let on = i == solving.pick;
                let label = grid::day_and_time(*start);
                let (hover, edge) = (t.hover, if on { accent() } else { t.border_strong });
                div()
                    .id(("calendar-time", i))
                    .reader_stop(self.key_stop(("calendar-time", i), cx), 9., t.violet)
                    .role(gpui::Role::RadioButton)
                    .aria_label(label.clone())
                    .aria_toggled(if on {
                        gpui::Toggled::True
                    } else {
                        gpui::Toggled::False
                    })
                    .h(dp(30.))
                    .px(dp(11.))
                    .flex()
                    .items_center()
                    .rounded(dp(9.))
                    .bg(t.surface)
                    .border_1()
                    .border_color(edge)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(if on { t.accent_text } else { t.text })
                    .when(on, |d| d.bg(mixed(t.surface, t.violet, 0.08)))
                    .when(!on, |d| d.hover(move |s| s.bg(hover)))
                    .cursor_pointer()
                    .press_soft()
                    .child(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.pick_time(i, cx)
                    }))
            }))
    }

    /// The email as it will go, laid out as a message that is read: to whom, and what it
    /// says. A click on its words writes in it. Or that none goes.
    fn asking_message(
        &self,
        t: &Theme,
        solving: &Solving,
        letter: &Letter,
        cx: &mut Context<Self>,
    ) -> Div {
        let column = div().flex().flex_col().gap(dp(10.));
        let people = letter.to();
        let Some((first, others)) = people.split_first() else {
            return column;
        };
        let (about, n) = (letter.about(), letter.n);
        let name = solve::first_name(first);
        if !self.goes(solving, letter) {
            let back = self.quiet_button(
                t,
                ("calendar-tell", n),
                t!("calendar-write-to", name = name.clone()),
                t.text,
                cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.send_letter(&about, true, cx)
                }),
                cx,
            );
            return column
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(dp(10.))
                        .child(
                            div()
                                .flex_none()
                                .opacity(0.45)
                                .child(self.guest_face(first, 28.)),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(dp(0.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(t!("calendar-gets-nothing", name = name.clone())),
                        ),
                )
                .child(
                    div()
                        .text_color(t.text2)
                        .child(t!("calendar-untold", name = name)),
                )
                .child(div().flex().ml(dp(-8.)).py(dp(4.)).child(back));
        }
        let settings = ai_settings::load();
        let helps = settings.ready() && !settings.needs_notice_for(&Help::Improve);
        let writing = self.calendar.writing.iter().find(|w| w.about == about);
        let by_itself = writing.is_some_and(|writing| writing.by_itself);
        let (is_on, writing) = (writing.is_some(), writing.is_some() && !by_itself);
        let words = self.words_of(solving, letter);
        let signature = self.asking_signature(&letter.event);
        let time = when::local(letter.at.0, when::TIME);
        let outdated = solving.written(&about).is_some_and(|w| w.outdated);
        let silent = outdated || !names_hour(&words, letter.at.0);
        let time = if outdated {
            when::local(letter.at.0, when::WEEKDAY_DAY_TIME)
        } else {
            time
        };
        let editing = self.calendar.message.as_ref();
        let editing = editing.filter(|message| message.about == about);
        let from = self
            .asks_as(&letter.event)
            .filter(|from| !self.is_usual(from));
        let silence = self.quiet_button(
            t,
            ("calendar-tell-nobody", n),
            t!("calendar-dont-send"),
            t.text2,
            cx.listener({
                let about = about.clone();
                move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.send_letter(&about, false, cx)
                }
            }),
            cx,
        );
        let hover = t.hover;
        let label = t!("calendar-improve");
        let improves = about.clone();
        let help = (helps && !is_on).then(|| {
            div()
                .id(("calendar-help", n))
                .reader_stop(self.key_stop(("calendar-help", n), cx), 6., t.violet)
                .a11y_button(label.clone())
                .flex()
                .items_center()
                .gap(dp(5.))
                .h(dp(24.))
                .px(dp(8.))
                .rounded(dp(6.))
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .press(t)
                .child(icon("sparkles", 13., t.text2))
                .child(meta(label, t.text2))
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.help_ask(&improves, cx)
                }))
        });
        let working = is_on.then(|| {
            let doing = if by_itself {
                t!("calendar-writing-like-me")
            } else {
                t!("calendar-improving")
            };
            crate::ui::ai_working(t, meta(doing, t.text2)).px(dp(8.))
        });
        column
            .child(
                self.person(
                    t,
                    first,
                    (!others.is_empty()).then_some(others.len()),
                    first.email.clone().into(),
                )
                .child(silence),
            )
            .children(from.map(|address| {
                meta(t!("calendar-ask-from", address = address), t.text2).truncate()
            }))
            .child(
                div()
                    .id(("calendar-ask-words", n))
                    .debug_selector(move || numbered("calendar-ask-words", n))
                    .reader_stop(self.key_stop(("calendar-ask-words", n), cx), 8., t.violet)
                    .when(editing.is_none(), |d| d.a11y_button(t!("calendar-edit")))
                    .cursor_text()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.edit_letter(&about, cx)
                    }))
                    .mx(dp(-10.))
                    .px(dp(10.))
                    .py(dp(6.))
                    .rounded(dp(8.))
                    .text_size(dp(14.))
                    .line_height(dp(22.))
                    .text_color(t.text)
                    .map(|d| match editing {
                        Some(_) => d.bg(hover),
                        None => d.hover(move |s| s.bg(hover)),
                    })
                    .when(writing, |d| d.opacity(0.5))
                    .map(|d| match editing {
                        Some(message) => d.child(message.input.clone()),
                        None => d.child(words),
                    })
                    .children(
                        signature.map(|signature| {
                            div().pt(dp(10.)).text_color(t.text2).child(signature)
                        }),
                    ),
            )
            .when(help.is_some() || is_on, |d| {
                let line = div().flex().ml(dp(-8.));
                d.child(line.children(help).children(working))
            })
            .when(silent, |d| {
                let amber = crate::theme::readable_text_on(t.amber, t.raised, t.dark);
                d.child(meta(t!("calendar-ask-silent", time = time), amber))
            })
    }

    /// Whether `address` is the one the user writes from as a rule, which is not worth saying.
    fn is_usual(&self, address: &str) -> bool {
        if self.is_demo() {
            let first = self.calendar.prefs.accounts.first();
            return first.is_some_and(|account| account.email.eq_ignore_ascii_case(address));
        }
        let first = self.settings.on_accounts().next();
        first.is_some_and(|account| {
            let from = account.default_from();
            let usual = from.as_ref().map_or(&account.email, |from| &from.address);
            usual.eq_ignore_ascii_case(address)
        })
    }
}

/// What its organizer was asked: `moving` at another time.
fn asked(moving: &Event, to: Stretch) -> Asked {
    Asked {
        account: moving.account.clone(),
        uid: moving.uid.clone(),
        was: moving.start.moment().to_utc(),
        to: to.0.to_utc(),
    }
}

/// "Saturday, Dec 26, 3:30 PM".
fn day_then_time(at: DateTime<Local>) -> String {
    let day = when::local(at, when::FULL_WEEKDAY_DAY_MONTH);
    format!("{day}, {}", when::local(at, when::TIME))
}

/// The name of what is drawn once for each letter, for tests.
fn numbered(name: &str, n: usize) -> String {
    if n == 0 {
        name.into()
    } else {
        format!("{name}-{n}")
    }
}

/// Whether `words` say what time `at` is: as Nimbra writes it, or with the same hour and
/// minutes the way people type them ("15h30", "15.30", "15h").
fn names_hour(words: &str, at: DateTime<Local>) -> bool {
    use chrono::Timelike as _;
    if words.contains(&when::local(at, when::TIME)) {
        return true;
    }
    let is_digit = |c: char| c.is_ascii_digit();
    let hour = at.hour().to_string();
    words.match_indices(&hour).any(|(i, _)| {
        let before = words[..i].strip_suffix('0').unwrap_or(&words[..i]);
        let after = &words[i + hour.len()..];
        if before.ends_with(is_digit) || after.starts_with(is_digit) {
            return false;
        }
        let after = after.trim_start();
        let Some(mark) = after.chars().next().filter(|c| "hH:.".contains(*c)) else {
            return false;
        };
        let rest = after[mark.len_utf8()..].trim_start();
        let minutes = &rest[..rest.find(|c| !is_digit(c)).unwrap_or(rest.len())];
        match minutes.parse::<u32>() {
            Ok(minutes) => minutes == at.minute(),
            // "15h", with no minutes.
            Err(_) => at.minute() == 0 && "hH".contains(mark),
        }
    })
}

/// Whether `words` name the time of `at`, and its day when that changes too (`new_day`, as it
/// is said): by its number, or by its name alone when that is how it is said.
fn names_time(words: &str, at: Stretch, new_day: Option<&str>) -> bool {
    use chrono::Datelike as _;
    let number = at.0.day().to_string();
    let mut numbers = words.split(|c: char| !c.is_ascii_digit());
    names_hour(words, at.0)
        && new_day.is_none_or(|day| {
            numbers.any(|said| said == number) || words.to_lowercase().contains(&day.to_lowercase())
        })
}

/// `words` with the user's name under them, unless they end with it.
fn signed(words: String, name: Option<&str>) -> String {
    match name {
        Some(name) if !words.trim_end().ends_with(name) => format!("{words}\n{name}"),
        _ => words,
    }
}

/// Where a meeting is until it moves.
fn instead_of(t: &Theme, was: String) -> Div {
    div()
        .text_color(t.text2)
        .child(t!("calendar-instead-of", time = was))
}

/// The event at another time, everything else about it kept.
fn moved(event: &Event, to: Stretch) -> Change {
    let (start, end) = whens(event, to);
    Change::Update {
        draft: Draft {
            start,
            end,
            ..Draft::of(event)
        },
        event: Box::new(event.clone()),
        times: Times::This,
    }
}

#[cfg(test)]
pub(super) mod tests {
    use nimbra_core::calendar::Times;
    use nimbra_core::testing::Fake;

    use super::super::super::app_tests::{account, signed_in, undo_time, wait};
    use super::super::tests::Cx;
    use super::*;

    pub fn find(n: &Nimbra, id: &str) -> Event {
        let mut events = n.calendar.book.events.iter();
        events.find(|event| event.id == id).unwrap().clone()
    }

    /// A mailbox signed in, whose calendars are the sample's, with the request to move
    /// Pricing review out of the way of Design crit open on the page.
    pub fn asking(nimbra: &Entity<Nimbra>, cx: &mut Cx, calendar_email: &str) {
        nimbra.update(cx, |n, cx| {
            let mut accounts = sample::accounts();
            for account in &mut accounts {
                account.email = calendar_email.into();
            }
            n.connect_sample_calendars(accounts, cx);
        });
        cx.run_until_parked();
        nimbra.update(cx, |n, cx| {
            n.open_calendar(cx);
            let keys = ["crit", "pricing-review"].map(|id| EventKey::of(&find(n, id)));
            let [keep, moving] = keys;
            n.solve(Some((keep, Gets::Yes(Times::This))), moving, cx);
            assert!(n.calendar.solving.is_some());
        });
        cx.run_until_parked();
    }

    #[test]
    fn a_time_is_known_however_people_type_it() {
        use super::super::book::tests::at;
        let half = at(24, 15, 30);
        for said in ["à 15h30 ?", "um 15.30", "15 h 30", "15:30"] {
            assert!(names_hour(said, half), "{said}");
        }
        for not in ["à 15h ?", "14h30", "115h30", "le 15, 30 min", "15h3", "15"] {
            assert!(!names_hour(not, half), "{not}");
        }
        assert!(names_hour("jeudi à 9h", at(24, 9, 0)) && names_hour("09h00", at(24, 9, 0)));
        assert!(!names_hour("le 9.", at(24, 9, 0)));
        let stretch = (half, half + chrono::Duration::minutes(30));
        assert!(names_time("vendredi à 15h30", stretch, Some("Vendredi")));
        assert!(names_time("le 24 à 15h30", stretch, Some("Thursday")));
        assert!(!names_time("à 15h30", stretch, Some("Thursday")));
    }

    /// The answer to Design crit that this provider has.
    pub fn answer_at(provider: &Arc<dyn Provider>) -> Option<Answer> {
        let around = |days| Utc::now() + chrono::Duration::days(days);
        let events = provider.events("studio", around(-4000), around(4000));
        let events = events.unwrap();
        events.iter().find(|event| event.id == "crit")?.answer
    }

    fn told(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> Option<Answer> {
        nimbra.read_with(cx, |n, _| {
            answer_at(n.calendar.sync.provider(sample::HELLO).unwrap())
        })
    }

    #[test]
    fn the_yes_is_given_once_the_request_has_gone_and_not_before() {
        let fake = Fake::new("me@example.com");
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        asking(&nimbra, cx, "me@example.com");
        cx.simulate_keystrokes("cmd-enter");
        cx.run_until_parked();
        nimbra.read_with(cx, |n, _| {
            assert_eq!(find(n, "crit").answer, Some(Answer::Yes), "at once here");
        });
        assert!(fake.sent.lock().unwrap().is_empty());
        assert_eq!(told(&nimbra, cx), Some(Answer::Waiting));
        let undo = undo_time(&nimbra, cx);
        wait(cx, undo);
        wait(cx, Duration::from_secs(5));
        {
            let sent = fake.sent.lock().unwrap();
            let [mail] = sent.as_slice() else {
                panic!("{} messages", sent.len());
            };
            assert!(mail.to.contains("jonah@northwind.studio"), "{}", mail.to);
            assert!(mail.subject.contains("Pricing review"));
        }
        assert_eq!(told(&nimbra, cx), Some(Answer::Yes));
        nimbra.read_with(cx, |n, _| {
            assert!(n.calendar.asked_of(&find(n, "pricing-review")).is_some());
        });
    }

    /// Pricing review as a calendar shared at Google organises it.
    fn of_a_calendar(n: &mut Nimbra, made_by: Option<Guest>) {
        n.with_sample_events(|event| {
            if event.id == "pricing-review" {
                event.organizer = Some(Guest {
                    email: "c_12@group.calendar.google.com".into(),
                    name: "Sales Team".into(),
                    ..Guest::default()
                });
                event.made_by = made_by.clone();
            }
        });
    }

    #[test]
    fn the_person_who_made_it_is_asked_when_a_calendar_organises_it() {
        let fake = Fake::new("me@example.com");
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        asking(&nimbra, cx, "me@example.com");
        nimbra.update(cx, |n, cx| {
            let zoe = Guest {
                email: "zoe@example.com".into(),
                name: "Zoe Martin".into(),
                ..Guest::default()
            };
            of_a_calendar(n, Some(zoe));
            assert!(n.can_move(&find(n, "pricing-review")));
            let solving = n.calendar.solving.clone().unwrap();
            let letter = n.request_of(&solving).unwrap();
            assert_eq!(letter.addresses(), ["zoe@example.com"]);
            let facts = letter.said(n.calendar.now()).facts();
            assert!(facts.contains("Zoe") && !facts.contains("Sales"), "{facts}");
            cx.notify();
        });
        cx.run_until_parked();
        cx.simulate_keystrokes("cmd-enter");
        let undo = undo_time(&nimbra, cx);
        wait(cx, undo);
        wait(cx, Duration::from_secs(5));
        let sent = fake.sent.lock().unwrap();
        let [mail] = sent.as_slice() else {
            panic!("{} messages", sent.len());
        };
        assert!(mail.to.contains("zoe@example.com"), "{}", mail.to);
        assert!(!mail.to.contains("calendar.google.com"), "{}", mail.to);
    }

    #[test]
    fn nobody_is_asked_when_only_a_calendar_organises_it_and_that_is_said() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
        asking(&nimbra, cx, "me@example.com");
        nimbra.update(cx, |n, cx| {
            n.calendar.drop_plan();
            of_a_calendar(n, None);
            let (pricing, crit) = (find(n, "pricing-review"), find(n, "crit"));
            assert!(!n.can_move(&pricing));
            let why = n.nobody_to_ask(&pricing).expect("why");
            assert!(why.contains("Sales Team"), "{why}");
            assert_eq!(n.nobody_to_ask(&crit), None);
            assert!(solve::who_is_told(&pricing).is_empty());
            // An answer is still given, and goes by the calendar's whole name.
            assert_eq!(
                solve::first_name(pricing.organizer.as_ref().unwrap()),
                "Sales Team"
            );
            // The other way round: it is the invitation in the way of the user's own.
            n.with_sample_events(|event| match event.id.as_str() {
                "pricing-review" => event.answer = Some(Answer::Waiting),
                "crit" => event.answer = Some(Answer::Yes),
                _ => {}
            });
            let pricing = find(n, "pricing-review");
            n.with_sample_events(|event| {
                if event.id == "crit" {
                    event.organizer = None;
                }
            });
            n.calendar.card = Some(EventKey::of(&pricing));
            cx.notify();
        });
        cx.run_until_parked();
        assert!(cx.debug_bounds("calendar-nobody-to-ask").is_some());
        assert!(cx.debug_bounds("calendar-solve").is_none());
    }

    #[test]
    fn a_request_that_may_not_have_gone_gives_no_yes_and_says_so() {
        let fake = Fake::new("me@example.com");
        fake.send_answer_lost
            .store(true, std::sync::atomic::Ordering::SeqCst);
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        asking(&nimbra, cx, "me@example.com");
        cx.simulate_keystrokes("cmd-enter");
        let undo = undo_time(&nimbra, cx);
        wait(cx, undo);
        wait(cx, Duration::from_secs(5));
        assert_eq!(told(&nimbra, cx), Some(Answer::Waiting));
        nimbra.read_with(cx, |n, _| {
            assert_eq!(find(n, "crit").answer, Some(Answer::Waiting));
            assert!(n.calendar.asked_of(&find(n, "pricing-review")).is_none());
            let said = n.notice.clone().unwrap_or_default();
            assert!(
                said.contains(t!("calendar-yes-not-given").as_ref()),
                "{said}"
            );
        });
    }

    #[test]
    fn a_request_that_waits_for_the_connection_gives_no_yes_and_says_so() {
        let fake = Fake::new("me@example.com");
        let offline = &fake.sending_unreachable;
        offline.store(true, std::sync::atomic::Ordering::SeqCst);
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        asking(&nimbra, cx, "me@example.com");
        cx.simulate_keystrokes("cmd-enter");
        let undo = undo_time(&nimbra, cx);
        wait(cx, undo);
        wait(cx, Duration::from_secs(5));
        assert!(fake.sent.lock().unwrap().is_empty());
        assert_eq!(told(&nimbra, cx), Some(Answer::Waiting));
        nimbra.read_with(cx, |n, _| {
            assert_eq!(n.queue.len(), 1, "it goes by itself later");
            assert_eq!(find(n, "crit").answer, Some(Answer::Waiting));
            assert!(n.calendar.asked_of(&find(n, "pricing-review")).is_some());
            let said = n.notice.clone().unwrap_or_default();
            assert!(said.contains(t!("calendar-yes-waits").as_ref()), "{said}");
        });
    }

    #[test]
    fn a_move_refused_gives_no_yes_and_says_so() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
        asking(&nimbra, cx, "me@example.com");
        nimbra.update(cx, |n, cx| {
            // The user's own meeting, deleted at its provider since it was read.
            n.with_sample_events(|event| {
                if event.id == "pricing-review" {
                    (event.mine, event.can_change) = (true, true);
                    event.organizer = None;
                }
            });
            let pricing = find(n, "pricing-review");
            let provider = n.calendar.sync.provider(sample::WORK).unwrap();
            provider.delete(&pricing, Times::This).unwrap();
            n.send_ask(cx);
        });
        let undo = undo_time(&nimbra, cx);
        wait(cx, undo);
        wait(cx, Duration::from_secs(5));
        assert_eq!(told(&nimbra, cx), Some(Answer::Waiting));
        nimbra.read_with(cx, |n, _| {
            let said = n.notice.clone().unwrap_or_default();
            assert!(
                said.contains(t!("calendar-yes-not-given").as_ref()),
                "{said}"
            );
        });
    }

    /// Lunch with Ana put where Pricing review is, which its organizer is asked to move.
    /// Whether its provider was told of the new time, once the request went or did not.
    fn lunch_in_its_place(fake: Arc<Fake>) -> (bool, String) {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake);
        asking(&nimbra, cx, "me@example.com");
        let to = nimbra.update(cx, |n, cx| {
            n.calendar.drop_plan();
            let pricing = find(n, "pricing-review");
            let start = pricing.start.moment();
            let to = (start, start + chrono::Duration::hours(1));
            n.move_event(find(n, "lunch"), to, cx);
            let placed = n.calendar.solving.clone().expect("said first");
            let (keep, moving, _) = n.way_out_of_placed(&placed).expect("a way out");
            assert!(moving.is(&pricing));
            n.solve(keep, moving, cx);
            n.send_ask(cx);
            to
        });
        let undo = undo_time(&nimbra, cx);
        wait(cx, undo);
        wait(cx, Duration::from_secs(5));
        nimbra.read_with(cx, |n, _| {
            let provider = n.calendar.sync.provider(sample::HELLO).unwrap();
            let around = |days| Utc::now() + chrono::Duration::days(days);
            let events = provider.events("studio", around(-4000), around(4000));
            let events = events.unwrap();
            let theirs = events.iter().find(|event| event.id == "lunch").unwrap();
            let moved = theirs.start.moment() == to.0;
            assert_eq!(find(n, "lunch").start.moment() == to.0, moved);
            (moved, n.notice.clone().unwrap_or_default().to_string())
        })
    }

    #[test]
    fn a_meeting_put_on_top_of_another_moves_with_the_request_or_says_it_did_not() {
        let fake = Fake::new("me@example.com");
        assert!(lunch_in_its_place(fake.clone()).0);
        let sent = fake.sent.lock().unwrap().len();
        assert_eq!(sent, 1);
        let lost = Fake::new("me@example.com");
        lost.send_answer_lost
            .store(true, std::sync::atomic::Ordering::SeqCst);
        let (moved, said) = lunch_in_its_place(lost);
        assert!(!moved);
        let unsaid = t!("calendar-not-moved", title = "Lunch with Ana");
        assert!(said.contains(unsaid.as_ref()), "{said}");
    }

    /// The user's own lunch with Ana put two hours later, in the panel.
    fn lunch_later(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> EventKey {
        asking(nimbra, cx, "me@example.com");
        nimbra.update(cx, |n, cx| {
            n.calendar.drop_plan();
            let lunch = find(n, "lunch");
            let (start, end) = (lunch.start.moment(), lunch.end.moment());
            let later = chrono::Duration::days(30);
            let key = EventKey::of(&lunch);
            n.move_event(lunch, (start + later, end + later), cx);
            assert!(n.calendar.solving.is_some());
            key
        })
    }

    #[test]
    fn guests_are_written_to_only_when_asked_and_once_their_meeting_has_moved() {
        // Sent as it is, with a message, undone, and refused by its provider.
        for (writes, undoes, refused) in [
            (false, false, false),
            (true, false, false),
            (true, true, false),
            (true, false, true),
        ] {
            let fake = Fake::new("me@example.com");
            let mut app = gpui::TestAppContext::single();
            let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
            let lunch = lunch_later(&nimbra, cx);
            nimbra.update(cx, |n, cx| {
                if writes {
                    n.send_letter(&lunch, true, cx);
                }
                if refused {
                    let provider = n.calendar.sync.provider(sample::HELLO).unwrap();
                    provider.delete(&find(n, "lunch"), Times::This).unwrap();
                }
                n.send_ask(cx);
                assert_eq!(n.sends.len(), usize::from(writes));
                if undoes {
                    assert!(n.undo_calendar(cx));
                    assert!(n.sends.is_empty());
                }
            });
            cx.run_until_parked();
            assert!(fake.sent.lock().unwrap().is_empty(), "not before Undo");
            let undo = undo_time(&nimbra, cx);
            wait(cx, undo);
            wait(cx, Duration::from_secs(5));
            let sent = fake.sent.lock().unwrap();
            assert_eq!(sent.len(), usize::from(writes && !undoes && !refused));
            for mail in sent.iter() {
                assert!(mail.subject.contains("Lunch with Ana"), "{}", mail.subject);
                assert!(mail.body.contains("I moved"), "{}", mail.body);
            }
            nimbra.read_with(cx, |n, _| {
                assert!(n.sends.is_empty() && n.calendar.sync.is_without_notes());
            });
        }
    }

    /// The words about Pricing review, once the help has written them or been given up on.
    fn words_once_helped(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> String {
        helped(nimbra, cx);
        nimbra.read_with(cx, |n, _| {
            let solving = n.calendar.solving.as_ref().unwrap();
            n.words_of(solving, &n.request_of(solving).unwrap())
        })
    }

    /// Waits for the help to be done, or not to have been asked.
    fn helped(nimbra: &Entity<Nimbra>, cx: &mut Cx) {
        wait(cx, SETTLED);
        for _ in 0..500 {
            cx.run_until_parked();
            if nimbra.read_with(cx, |n, _| n.calendar.writing.is_empty()) {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        let is_done = nimbra.read_with(cx, |n, _| n.calendar.writing.is_empty());
        assert!(is_done, "still writing");
    }

    #[test]
    fn a_request_is_written_like_the_user_when_that_is_on_and_never_over_their_words() {
        use crate::ai::loopback::{Answer as Reply, LocalAi, Loopback};
        let answer = Arc::new(std::sync::Mutex::new(String::new()));
        let says = answer.clone();
        let server = Loopback::start(move |_| Reply::Stream(vec![says.lock().unwrap().clone()]));
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
        let _ai = LocalAi::on(&server);
        // Off, nothing is asked of the model.
        asking(&nimbra, cx, "me@example.com");
        let made = words_once_helped(&nimbra, cx);
        assert!(made.starts_with("Hi Jonah,") && server.asked().is_empty());
        let times = nimbra.read_with(cx, |n, _| {
            let times = &n.calendar.solving.as_ref().unwrap().times;
            let said = times
                .iter()
                .map(|(start, _)| when::local(*start, when::TIME));
            said.collect::<Vec<_>>()
        });
        let answers = |words: &str| *answer.lock().unwrap() = format!("hey jonah, {words}?");
        ai_settings::change(|s| s.voice = true);
        answers(&times[0]);
        nimbra.update(cx, |n, _| n.calendar.drop_plan());
        asking(&nimbra, cx, "me@example.com");
        let said = words_once_helped(&nimbra, cx);
        assert!(
            said.starts_with(&format!("hey jonah, {}?", times[0])),
            "{said}"
        );
        assert_eq!(server.asked().len(), 1);
        // Another time is written about again, and an answer that leaves it out is not taken.
        answers(&times[1]);
        nimbra.update(cx, |n, cx| n.pick_time(1, cx));
        let said = words_once_helped(&nimbra, cx);
        assert!(
            said.starts_with(&format!("hey jonah, {}?", times[1])),
            "{said}"
        );
        nimbra.update(cx, |n, cx| n.pick_time(2, cx));
        let said = words_once_helped(&nimbra, cx);
        assert!(said.starts_with("Hi Jonah,") && said.contains(&times[2]));
        assert_eq!(server.asked().len(), 3);
        // The user's own words stay.
        nimbra.update(cx, |n, cx| {
            let solving = n.calendar.solving.as_mut().unwrap();
            let key = solving.moving.clone();
            solving.write(&key, "Mine".into());
            n.pick_time(0, cx);
        });
        assert_eq!(words_once_helped(&nimbra, cx), "Mine");
        assert_eq!(server.asked().len(), 3);
    }

    /// The words about the lunch, and whether they are being written in.
    fn lunch_words(nimbra: &Entity<Nimbra>, cx: &mut Cx, lunch: &EventKey) -> (String, bool) {
        nimbra.read_with(cx, |n, _| {
            let solving = n.calendar.solving.as_ref().expect("still open");
            let letter = n.letter_about(solving, lunch).unwrap();
            (n.words_of(solving, &letter), n.is_written_in(lunch))
        })
    }

    #[test]
    fn a_message_that_is_added_takes_the_keys() {
        // With the pointer, and with a screen reader.
        for is_read in [false, true] {
            let mut app = gpui::TestAppContext::single();
            let (_one, nimbra, cx) = crate::app::calendar::tests::on_the_calendar(&mut app);
            let lunch = nimbra.update(cx, |n, cx| {
                let lunch = find(n, "lunch");
                let later = chrono::Duration::hours(2);
                let to = (lunch.start.moment() + later, lunch.end.moment() + later);
                let key = EventKey::of(&lunch);
                n.move_event(lunch, to, cx);
                key
            });
            cx.run_until_parked();
            if is_read {
                use crate::app::a11y_tests::{A11yTree, press, redraw, screen_reader_on};
                screen_reader_on(cx);
                redraw(cx);
                let button = A11yTree::of(cx).expect("Button", &t!("calendar-add-message"));
                press(cx, &button);
            } else {
                let button = cx.debug_bounds("calendar-tell-1").expect("the button");
                cx.simulate_click(button.center(), Default::default());
            }
            cx.run_until_parked();
            let (made, is_open) = lunch_words(&nimbra, cx, &lunch);
            assert!(is_open && made.contains("I moved"), "{is_read}: {made}");
            // Keys of the page, which go in the message.
            let span = nimbra.read_with(cx, |n, _| n.calendar.prefs.span);
            cx.simulate_input("dqp 2");
            cx.run_until_parked();
            let typed = format!("{made}dqp 2");
            assert_eq!(lunch_words(&nimbra, cx, &lunch), (typed.clone(), true));
            assert_eq!(nimbra.read_with(cx, |n, _| n.calendar.prefs.span), span);
            cx.simulate_keystrokes("escape");
            cx.run_until_parked();
            assert_eq!(lunch_words(&nimbra, cx, &lunch), (typed, false));
        }
    }

    #[test]
    fn the_help_writes_an_added_message_until_the_user_types_in_it() {
        use crate::ai::loopback::{Answer as Reply, LocalAi, Loopback};
        for types in [false, true] {
            let says = Arc::new(std::sync::Mutex::new(String::new()));
            let said = says.clone();
            let server =
                Loopback::start(move |_| Reply::Stream(vec![said.lock().unwrap().clone()]));
            let mut app = gpui::TestAppContext::single();
            let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
            let _ai = LocalAi::on(&server);
            ai_settings::change(|s| s.voice = true);
            let lunch = lunch_later(&nimbra, cx);
            cx.run_until_parked();
            nimbra.read_with(cx, |n, _| {
                let at = n.calendar.solving.as_ref().unwrap().picked().0;
                *says.lock().unwrap() = format!("hey ana, {}", day_then_time(at));
            });
            nimbra.update(cx, |n, cx| n.send_letter(&lunch, true, cx));
            cx.run_until_parked();
            let (made, _) = lunch_words(&nimbra, cx, &lunch);
            if types {
                cx.simulate_input("!");
            }
            helped(&nimbra, cx);
            let (words, is_open) = lunch_words(&nimbra, cx, &lunch);
            assert!(is_open);
            if types {
                assert_eq!(words, format!("{made}!"));
                assert!(server.asked().is_empty());
            } else {
                assert!(words.starts_with("hey ana"), "{words}");
                // What is typed next goes after them.
                cx.simulate_input("!");
                cx.run_until_parked();
                assert_eq!(lunch_words(&nimbra, cx, &lunch).0, format!("{words}!"));
            }
        }
    }

    #[test]
    fn the_message_made_here_can_go_while_the_help_writes() {
        use crate::ai::loopback::{Answer as Reply, LocalAi, Loopback};
        let server = Loopback::start(|_| Reply::Stream(vec!["never read".into()]));
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
        let _ai = LocalAi::on(&server);
        ai_settings::change(|s| s.voice = true);
        asking(&nimbra, cx, "me@example.com");
        nimbra.update(cx, |n, cx| {
            assert_eq!(n.calendar.writing.len(), 1);
            n.send_ask(cx);
            assert!(n.calendar.solving.is_none() && n.calendar.writing.is_empty());
        });
        wait(cx, SETTLED);
        assert!(server.asked().is_empty(), "sent before it was asked");
    }

    #[test]
    fn the_signature_it_goes_with_shows_under_its_words() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
        asking(&nimbra, cx, "me@example.com");
        nimbra.update(cx, |n, _| {
            let pricing = find(n, "pricing-review");
            assert_eq!(n.asking_signature(&pricing), None);
            let account = n.account_id.clone();
            n.settings.signatures.push(crate::settings::Signature {
                id: "one".into(),
                account,
                name: "One".into(),
                html: "<p>Mira, <b>Northwind</b></p>".into(),
                shared: false,
                picture: None,
            });
            let signature = n.asking_signature(&pricing);
            assert_eq!(signature.as_deref(), Some("Mira, Northwind"));
        });
    }

    #[test]
    fn a_request_goes_from_the_address_that_was_invited() {
        let fake = Fake::new("me@example.com");
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        nimbra.update(cx, |n, _| {
            let mut other = account("other", "other@example.com", None);
            other.aliases = vec![crate::settings::Alias {
                address: "press@example.com".into(),
                name: "Mira, press".into(),
                ..Default::default()
            }];
            n.settings.accounts.push(other);
        });
        for (calendar, account, from) in [
            ("ME@example.com", "me@example.com", None),
            (
                "press@example.com",
                "other@example.com",
                Some("press@example.com"),
            ),
            // In no mailbox: the one on screen writes, being of the same Space.
            ("elsewhere@example.com", "me@example.com", None),
        ] {
            asking(&nimbra, cx, calendar);
            nimbra.read_with(cx, |n, _| {
                let pricing = find(n, "pricing-review");
                let (by, alias) = n.asks_from(&pricing).expect("someone to write");
                assert_eq!(by.email, account, "{calendar}");
                assert_eq!(alias.map(|alias| alias.address).as_deref(), from);
                let shown = n.asks_as(&pricing);
                assert_eq!(shown.as_deref(), Some(from.unwrap_or(account)));
            });
        }
    }
}
