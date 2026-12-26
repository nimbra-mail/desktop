//! A repeating event changed or deleted: which of its times is meant is asked the same way
//! for both, with what comes of each, before anyone hears of anything. And how a change to
//! several of them shows until their provider has it.

use chrono::TimeZone as _;
use gpui::FocusHandle;
use nimbra_core::calendar::{
    Draft, Repeats, Times, When, anew,
    series::{self, HalfDone, Loses, Refused},
};

use super::changes::{Change, is_one_of, rewritten, written_over};
use super::*;

/// The key context of the question in the form, where no field has the keys.
pub const CONTEXT: &str = "CalendarWhich";

/// Which times of the event in the form what was written is for, being asked.
pub struct Which {
    /// What was written when it was asked: written over since, it is asked again.
    draft: Draft,
    offered: &'static [Times],
    alone: Alone,
    focus: FocusHandle,
}

/// The times of the series that were changed or cancelled one by one.
enum Alone {
    Reading,
    /// `None` when its provider does not say, or could not be asked.
    Known(Option<Vec<When>>),
}

impl Which {
    fn lost(&self, event: &Event, times: Times) -> Option<usize> {
        let alone = match &self.alone {
            Alone::Known(alone) => alone.as_deref(),
            Alone::Reading => None,
        };
        series::lost(alone, event, &self.draft, times)
    }

    /// What this would lose is still being asked: it cannot be said yes to.
    fn is_checking(&self, event: &Event, times: Times) -> bool {
        matches!(self.alone, Alone::Reading) && self.lost(event, times).is_none()
    }
}

/// One of the answers, with what comes of it for a screen reader: on screen it is said once,
/// under all of them.
struct Choice {
    times: Times,
    details: Vec<SharedString>,
    /// What it tells the guests.
    told: Option<SharedString>,
    is_ready: bool,
}

impl Choice {
    fn id(&self) -> &'static str {
        match self.times {
            Times::This => "times-this",
            Times::Following => "times-following",
            Times::All => "times-all",
        }
    }

    fn label(&self) -> SharedString {
        match self.times {
            Times::This => t!("calendar-delete-this"),
            Times::Following => t!("calendar-times-following"),
            Times::All => t!("calendar-delete-all"),
        }
    }
}

impl Nimbra {
    /// The question the form asks, unless what is written changed since.
    fn asked_in_form(&self, cx: &App) -> Option<(&Which, &Event)> {
        let form = self.calendar.form.as_ref()?;
        let which = form.which.as_ref()?;
        (which.draft == form.draft(cx) && !form.is_elsewhere()).then_some((which, form.event()?))
    }

    /// Whether guests can hear of what `draft` changes in `event`, for one of the answers to
    /// which times it is for.
    pub(super) fn is_heard(&self, event: &Event, draft: &Draft) -> bool {
        let Some(service) = self.service_of(event) else {
            return !series::is_own(event, draft);
        };
        let mut offered = series::choices(service, event, Some(draft)).iter();
        offered.any(|times| series::is_heard(service, event, draft, *times))
    }

    /// The answers the form offers, while it asks.
    #[cfg(test)]
    pub(super) fn offered_in_form(&self, cx: &App) -> &'static [Times] {
        self.asked_in_form(cx)
            .map_or(&[], |(which, _)| which.offered)
    }

    /// The times of the open event that can be deleted, while it is asked which.
    fn offered_to_delete(&self) -> &'static [Times] {
        let event = self.open_event().filter(|_| self.calendar.deleting);
        let of = event.and_then(|event| Some((event, self.service_of(event)?)));
        of.map_or(&[], |(event, service)| {
            series::choices(service, event, None)
        })
    }

    /// The open card asks which times of its event to delete.
    pub(super) fn is_choosing_times(&self) -> bool {
        self.offered_to_delete().len() > 1
    }

    /// Asks which times of the event in the form what was written is for. Whether there is
    /// something to ask: nothing is told to anyone until it is answered.
    pub(super) fn ask_times(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(form) = &self.calendar.form else {
            return false;
        };
        // To another calendar it goes whole, and the rest is for this time of it: the form
        // says so.
        let Some(event) = form.event().filter(|_| !form.is_elsewhere()).cloned() else {
            return false;
        };
        let draft = form.draft(cx);
        let service = self
            .service_of(&event)
            .filter(|_| draft != Draft::of(&event));
        let offered = service.map_or(&[][..], |service| {
            series::choices(service, &event, Some(&draft))
        });
        // Another way to repeat is never for this time alone: even with one answer, what comes
        // of it is said first.
        let is_anew = matches!(draft.was, Some(Repeats::Series(_)));
        // So are all of them, when they are the only answer.
        if offered.is_empty() || (offered == [Times::This] && !is_anew) {
            return false;
        }
        if self.asked_in_form(cx).is_some() {
            return true;
        }
        let mut times = offered.iter();
        let has_to_read = times.any(|times| series::lost(None, &event, &draft, *times).is_none());
        let provider = self.calendar.sync.provider(&event.account).cloned();
        let reader = provider.filter(|_| has_to_read);
        let focus = cx.focus_handle();
        self.pending_focus = Some(focus.clone());
        if let Some(form) = &mut self.calendar.form {
            form.which = Some(Which {
                draft: draft.clone(),
                offered,
                alone: match reader {
                    Some(_) => Alone::Reading,
                    None => Alone::Known(None),
                },
                focus,
            });
        }
        cx.notify();
        let Some(provider) = reader else {
            return true;
        };
        cx.spawn(async move |this, cx| {
            let read = {
                let event = event.clone();
                cx.background_spawn(async move { provider.changed_alone(&event) })
            };
            let alone = read.await.unwrap_or_else(|error| {
                eprintln!("nimbra: calendar: {error:#}");
                None
            });
            this.update(cx, |this, cx| {
                let alone = alone.map(|alone| this.with_those_waiting(alone, &event));
                let form = this.calendar.form.as_mut();
                let which = form.and_then(|form| form.which.as_mut());
                if let Some(which) = which.filter(|which| which.draft == draft) {
                    which.alone = Alone::Known(alone);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
        true
    }

    /// `alone`, and the times of the series changed here that its provider is not told of yet.
    pub(super) fn with_those_waiting(&self, mut alone: Vec<When>, event: &Event) -> Vec<When> {
        for change in self.calendar.sync.outbox.changes() {
            let Some((other, Times::This)) = change.about() else {
                continue;
            };
            let at = other.original.unwrap_or(other.start);
            if is_one_of(other, event, Times::All) && !alone.contains(&at) {
                alone.push(at);
            }
        }
        alone
    }

    /// The question in the form is taken back, what was written stays. Whether there was one.
    pub(super) fn take_back_times(&mut self, cx: &mut Context<Self>) -> bool {
        let was_asked = self.asked_in_form(cx).is_some();
        if let Some(form) = &mut self.calendar.form {
            form.which = None;
        }
        if was_asked {
            self.focus_form_title(cx);
            cx.notify();
        }
        was_asked
    }

    /// The answer: the event in the form is saved for these times, or the open one deleted.
    fn take_times(&mut self, times: Times, cx: &mut Context<Self>) {
        if let Some((which, event)) = self.asked_in_form(cx) {
            if which.offered.contains(&times) && !which.is_checking(event, times) {
                let agreed = which.lost(event, times).unwrap_or(usize::MAX);
                self.save_form_for(times, agreed, cx);
            }
        } else if self.offered_to_delete().contains(&times) {
            self.delete_open_event(Some(times), cx);
        }
    }

    /// 1, 2 and 3, for the answers as they are listed.
    pub(super) fn take_times_at(&mut self, at: usize, cx: &mut Context<Self>) {
        let offered = match self.asked_in_form(cx) {
            Some((which, _)) => which.offered,
            None => self.offered_to_delete(),
        };
        if let Some(times) = offered.get(at) {
            self.take_times(*times, cx);
        }
    }

    /// The question in the form, in the place of its buttons. `gone`: what is said to the
    /// guests taken out of it.
    pub(super) fn times_to_save(
        &self,
        t: &Theme,
        gone: Option<SharedString>,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        let (which, event) = self.asked_in_form(cx)?;
        let told = match which.draft.guests.as_slice() {
            [] => None,
            _ if !self.calendar.book.tells_guests(event) => None,
            [one] => Some(t!(
                "calendar-guest-gets-change",
                name = solve::first_name(one)
            )),
            _ => Some(t!("calendar-guests-get-change")),
        };
        let lost_by = |times| match which.lost(event, times) {
            _ if which.is_checking(event, times) => Some(t!("calendar-times-checking")),
            Some(0) => None,
            Some(n) => Some(t!("calendar-times-lost", n = n)),
            None => Some(t!("calendar-times-lost-some")),
        };
        // The reminder is the user's own: nobody hears of it, or of one time alone.
        let service = self.service_of(event);
        let told_by = |times| {
            let is_heard = match service {
                Some(service) => series::is_heard(service, event, &which.draft, times),
                None => !series::is_own(event, &which.draft),
            };
            told.clone().filter(|_| is_heard)
        };
        let choices = which.offered.iter().map(|&times| {
            let told = told_by(times);
            let is_split = which.draft.was.is_none() || anew::is_split(event, &which.draft);
            let splits = told.is_some() && times == Times::Following && is_split;
            let split = splits.then(|| t!("calendar-guests-get-split"));
            Choice {
                times,
                details: split.into_iter().chain(lost_by(times)).collect(),
                told,
                is_ready: !which.is_checking(event, times),
            }
        });
        let choices: Vec<Choice> = choices.collect();
        // Said once for all of them, or with the name of the one it is true of.
        let mut heard = choices.iter().filter(|choice| choice.told.is_some());
        let told = match (heard.next(), heard.count() + 1 == choices.len()) {
            (None, _) => None,
            (Some(_), true) => told,
            (Some(one), false) => told.map(|told| format!("{} · {told}", one.label()).into()),
        };
        // The last one takes in the most times.
        let lost = which.offered.last().and_then(|times| lost_by(*times));
        let said = gone.into_iter().chain(told).chain(lost).collect();
        let asked = self.which_times(t, t!("calendar-change-which"), said, choices, cx);
        Some(
            asked
                .track_focus(&which.focus)
                .key_context(CONTEXT)
                .on_action(cx.listener(|this, _: &PickFirst, _, cx| this.take_times_at(0, cx)))
                .on_action(cx.listener(|this, _: &PickSecond, _, cx| this.take_times_at(1, cx)))
                .on_action(cx.listener(|this, _: &PickThird, _, cx| this.take_times_at(2, cx))),
        )
    }

    /// The question on the card of the open event, before it is deleted.
    pub(super) fn times_to_delete(
        &self,
        t: &Theme,
        event: &Event,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let are_told = self.calendar.book.tells_guests(event);
        let told = (!event.guests.is_empty()).then(|| match are_told {
            true => t!("calendar-all-get-cancellation"),
            false => t!("calendar-guests-not-told"),
        });
        let choices = self.offered_to_delete().iter().map(|&times| Choice {
            times,
            details: Vec::new(),
            // The other times can have more guests than this one.
            told: match (times, event.guests.as_slice()) {
                _ if !are_told => told.clone(),
                (Times::This, [one]) => {
                    let name = solve::first_name(one);
                    Some(t!("calendar-gets-cancellation", name = name))
                }
                (Times::This, many) if !many.is_empty() => {
                    Some(t!("calendar-get-cancellations", n = many.len()))
                }
                _ => told.clone(),
            },
            is_ready: true,
        });
        let question = t!("calendar-delete-which");
        let said = told.clone().into_iter().collect();
        self.which_times(t, question, said, choices.collect(), cx)
    }

    /// Which times of a repeating event are meant: a row for each, and under them what comes
    /// of it, `said` once.
    fn which_times(
        &self,
        t: &Theme,
        question: SharedString,
        said: Vec<SharedString>,
        choices: Vec<Choice>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let has_keys = self.calendar.open || self.calendar.form.is_some();
        let rows = choices.into_iter().enumerate().map(|(i, choice)| {
            let label = choice.label();
            let mut spoken = vec![label.clone()];
            spoken.extend(choice.told.iter().chain(&choice.details).cloned());
            let key = (i + 1).to_string();
            let hint = if has_keys { key.clone() } else { String::new() };
            let (times, is_ready) = (choice.times, choice.is_ready);
            button(t, ButtonKind::Ghost, &label, None)
                .id(choice.id())
                .h(dp(34.))
                .px(dp(8.))
                .font_weight(FontWeight::NORMAL)
                .a11y_button(spoken.join(". ").replace("..", "."))
                .when(has_keys, |d| d.aria_keyshortcuts(key))
                .tab_index(0)
                .when(!is_ready, |d| {
                    d.aria_disabled(true).opacity(0.6).cursor_default()
                })
                .when(is_ready, |d| {
                    d.press_soft()
                        .tooltip(tip(t.dark, label, hint))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.take_times(times, cx)
                        }))
                })
        });
        let cancel = button(t, ButtonKind::Ghost, &t!("calendar-cancel"), None)
            .id("calendar-times-cancel")
            .mr(dp(-8.))
            .px(dp(8.))
            .a11y_button(t!("calendar-cancel"))
            .tab_index(0)
            .press_soft()
            .on_click(cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                if !this.take_back_times(cx) {
                    this.calendar.deleting = false;
                    cx.notify();
                }
            }));
        let rows: Vec<_> = rows.collect();
        div()
            .id("calendar-which")
            .role(gpui::Role::Group)
            .aria_label(question.clone())
            .flex()
            .flex_col()
            .child(div().font_weight(FontWeight::SEMIBOLD).child(question))
            // Their words in line with the question's, and the pointer's light around them.
            .child(
                div()
                    .flex()
                    .flex_col()
                    .mx(dp(-8.))
                    .py(dp(6.))
                    .children(rows),
            )
            .child(
                div()
                    .flex()
                    .items_end()
                    .gap(dp(14.))
                    .pt(dp(10.))
                    .border_t_1()
                    .border_color(t.border)
                    .child(
                        div()
                            .flex_1()
                            .min_w(dp(0.))
                            // Its last line in line with the button's word.
                            .pb(dp(6.))
                            .children((!said.is_empty()).then(|| meta(said.join(" "), t.text2))),
                    )
                    .child(cancel),
            )
    }
}

/// `event` with what was written, given to `times` of it: moved with the others, it is no
/// longer a time moved by itself. What becomes of a change to it alone is its provider's to say.
pub fn given(event: &Event, draft: &Draft, times: Times) -> Event {
    let is_moved = (event.start, event.end) != (draft.start, draft.end);
    let given = rewritten(event, draft);
    let is_alone = times == Times::This;
    Event {
        original: match is_moved && !is_alone {
            true => event.original.map(|_| given.start),
            false => given.original,
        },
        changed_alone: given.changed_alone && is_alone,
        ..given
    }
}

/// `other`, another time of the series, once what was written in `event` is given to it too:
/// what changed there changes here, by as many days and hours.
pub fn along(other: &Event, event: &Event, draft: &Draft) -> Event {
    let written = written_over(draft, event, other);
    let is_moved = (event.start, event.end) != (draft.start, draft.end);
    let from = other.original.unwrap_or(other.start);
    let moved = is_moved
        .then(|| shifted(from, event.start, draft))
        .flatten();
    let (start, end) = moved.unwrap_or((other.start, other.end));
    let along = rewritten(
        other,
        &Draft {
            start,
            end,
            ..written
        },
    );
    Event {
        original: match moved {
            Some(_) => other.original.map(|_| start),
            None => along.original,
        },
        changed_alone: false,
        ..along
    }
}

/// The time at `from`, moved as the one at `was` is by `draft`: the same hour on the clock
/// before and after it changes.
pub fn shifted(from: When, was: When, draft: &Draft) -> Option<(When, When)> {
    match (from, was, draft.start, draft.end) {
        (When::Day(from), When::Day(was), When::Day(is), When::Day(end)) => {
            let start = from + (is - was);
            Some((When::Day(start), When::Day(start + (end - is))))
        }
        (When::At(from), When::At(was), When::At(is), When::At(end)) => {
            let clock = |at: DateTime<Utc>| at.with_timezone(&Local).naive_local();
            let start = clock(from) + (clock(is) - clock(was));
            let start = Local.from_local_datetime(&start).earliest()?.to_utc();
            Some((When::At(start), When::At(start + (end - is))))
        }
        _ => None,
    }
}

/// The other times that `change` rewrites, as they are after it.
pub fn others(change: &Change, agenda: &Agenda) -> Vec<Event> {
    let Change::Update {
        event,
        draft,
        times,
    } = change
    else {
        return Vec::new();
    };
    let mut others: Vec<Event> = Vec::new();
    for other in agenda.months.values().flatten() {
        let is_known = other.id == event.id || others.iter().any(|known| known.id == other.id);
        if !is_known && is_one_of(other, event, *times) {
            others.push(along(other, event, draft));
        }
    }
    others
}

/// What is said of a series that was not changed, or only half.
pub fn failed(error: &anyhow::Error) -> Option<SharedString> {
    if let Some(refused) = error.downcast_ref::<Refused>() {
        return Some(match refused {
            Refused::Rule => t!("calendar-change-rule"),
            Refused::Moved => t!("calendar-change-moved"),
            Refused::Guests => t!("calendar-change-guests"),
            Refused::Extras => t!("calendar-change-extras"),
        });
    }
    if let Some(half) = error.downcast_ref::<HalfDone>() {
        return Some(match half {
            HalfDone::Both => t!("calendar-change-twice"),
            HalfDone::TakenBack => t!("calendar-change-taken-back"),
        });
    }
    error.is::<Loses>().then(|| t!("calendar-change-loses"))
}

#[cfg(test)]
#[path = "series_tests.rs"]
mod tests;
