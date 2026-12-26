//! An event put on another calendar from its form: which ones it can go to without losing
//! anything or disturbing anyone, why it stays when there is none, and what is said when only
//! a part of it was done. How it goes there is `nimbra_core::calendar::moving`'s.

use nimbra_core::calendar::moving::{self, Halfway, Stays, Way, Ways};
use nimbra_core::calendar::{Draft, Times, Unsure};

use super::changes::Change;
use super::form::{Choosing, Form};
use super::*;

/// What is known of the calendars the event of the form can go to.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Elsewhere {
    /// It is a new event: to any.
    #[default]
    Any,
    /// Its provider is asked whether something of it would be lost.
    Asking,
    Known(Ways),
    /// It stays, and why when there is another calendar at all.
    Stays(Option<Why>),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Why {
    Event(Stays),
    /// It has a change its provider has not heard of yet.
    Saving,
    /// Its provider could not say.
    Unknown,
}

impl Why {
    fn words(self) -> SharedString {
        match self {
            Why::Event(Stays::Guests) => t!("calendar-stays-guests"),
            Why::Event(Stays::Repeats) => t!("calendar-stays-repeats"),
            Why::Event(Stays::Kind) => t!("calendar-stays-kind"),
            Why::Event(Stays::Files) => t!("calendar-stays-files"),
            Why::Event(Stays::Color) => t!("calendar-stays-color"),
            Why::Event(Stays::Video) => t!("calendar-stays-video"),
            Why::Event(Stays::Notes) => t!("calendar-stays-description"),
            Why::Event(Stays::Details) => t!("calendar-stays-details"),
            Why::Saving => t!("calendar-stays-saving"),
            Why::Unknown => t!("calendar-stays-unknown"),
        }
    }
}

impl Nimbra {
    /// How `event` goes to `to`, and what stands in the way of it.
    fn way_elsewhere(&self, event: &Event, to: &Calendar) -> Option<Way> {
        let from = self.calendar.book.calendar_of(event)?;
        Some(moving::way(self.service_of(event)?, from, to))
    }

    /// What keeps `event` out of `to`, of what its provider said. `None` when there is no way.
    fn stays_out_of(&self, event: &Event, ways: Ways, to: &Calendar) -> Option<Option<Stays>> {
        let way = self.way_elsewhere(event, to)?;
        Some(ways.stays(way).or_else(|| moving::left_out(event, to)))
    }

    /// The calendars the event being written can be in, its own among them.
    pub(super) fn form_calendars(&self) -> Vec<Calendar> {
        let mut calendars = self.writable_calendars();
        let Some(form) = &self.calendar.form else {
            return calendars;
        };
        let Some(event) = form.event() else {
            return calendars;
        };
        calendars.retain(|to| {
            let stays = match form.elsewhere {
                Elsewhere::Any => return true,
                Elsewhere::Known(ways) => self.stays_out_of(event, ways, to),
                Elsewhere::Asking | Elsewhere::Stays(_) => None,
            };
            is_its_own(event, to) || stays == Some(None)
        });
        calendars
    }

    /// Whether there is another calendar to choose.
    pub(super) fn can_choose_calendar(&self, form: &Form) -> bool {
        form.event().is_none() || self.form_calendars().len() > 1
    }

    /// Finds out where the event of the form can go. Its provider is only asked about one
    /// that nothing known here keeps in its calendar.
    pub(super) fn look_elsewhere(&mut self, cx: &mut Context<Self>) {
        let calendars = self.writable_calendars();
        let event = self.calendar.form.as_ref().and_then(|form| form.event());
        let Some(event) = event.cloned() else {
            return;
        };
        let key = EventKey::of(&event);
        let service = self.service_of(&event);
        let is_saving = changes::is_not_made_yet(&event)
            || self.calendar.sync.outbox.changes().any(|c| c.is_of(&key));
        let provider = self.calendar.sync.provider(&event.account).cloned();
        let elsewhere = if calendars.iter().all(|to| is_its_own(&event, to)) {
            Elsewhere::Stays(None)
        } else if is_saving {
            Elsewhere::Stays(Some(Why::Saving))
        } else if let Some(stays) = service.and_then(|service| moving::stays(service, &event)) {
            Elsewhere::Stays(Some(Why::Event(stays)))
        } else if provider.is_none() {
            Elsewhere::Stays(Some(Why::Unknown))
        } else {
            Elsewhere::Asking
        };
        self.set_elsewhere(elsewhere, cx);
        let Some(provider) = provider.filter(|_| elsewhere == Elsewhere::Asking) else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let asked = event.clone();
            let ways = cx
                .background_spawn(async move { provider.ways(&asked) })
                .await;
            this.update(cx, |this, cx| {
                let form = this.calendar.form.as_ref();
                // Another one is written by now.
                if form.is_none_or(|form| {
                    form.elsewhere != Elsewhere::Asking || form.event() != Some(&event)
                }) {
                    return;
                }
                let elsewhere = match ways {
                    Ok(ways) => Elsewhere::Known(ways),
                    Err(_) => Elsewhere::Stays(Some(Why::Unknown)),
                };
                this.set_elsewhere(elsewhere, cx);
            })
            .ok();
        })
        .detach();
    }

    /// The calendar chosen before, in a form that opens again, stays only when it can.
    fn set_elsewhere(&mut self, elsewhere: Elsewhere, cx: &mut Context<Self>) {
        if let Some(form) = &mut self.calendar.form {
            form.elsewhere = elsewhere;
        }
        let calendars = self.form_calendars();
        if let Some(form) = &mut self.calendar.form {
            let chosen = calendars.iter().position(|calendar| form.is_on(calendar));
            if chosen.is_none() && elsewhere != Elsewhere::Asking {
                form.keep_calendar(&calendars);
            }
            if form.choosing == Some(Choosing::Calendar) {
                let at = calendars.iter().position(|calendar| form.is_on(calendar));
                form.at = at.unwrap_or(0);
            }
        }
        cx.notify();
    }

    /// Why the event stays in its calendar, or does not go to those its list leaves out.
    fn stays_said(&self, form: &Form) -> Option<SharedString> {
        let event = form.event()?;
        match form.elsewhere {
            Elsewhere::Any | Elsewhere::Asking => None,
            Elsewhere::Stays(why) => why.map(Why::words),
            Elsewhere::Known(ways) => {
                let calendars = self.writable_calendars();
                let mut others = calendars.iter().filter(|to| !is_its_own(event, to));
                others
                    .find_map(|to| self.stays_out_of(event, ways, to)?)
                    .map(|stays| Why::Event(stays).words())
            }
        }
    }

    /// Under the calendar of the form: why it cannot be another, or that every time of a
    /// repeating event goes to the one chosen.
    pub(super) fn form_calendar_note(&self, t: &Theme, form: &Form) -> Option<Stateful<Div>> {
        let is_whole = form.is_elsewhere() && form.event()?.series.is_some();
        let words = match self.can_choose_calendar(form) {
            true if is_whole => t!("calendar-move-every-time"),
            true => return None,
            false => self.stays_said(form)?,
        };
        Some(
            meta(words.clone(), t.text2)
                .pl(dp(34.))
                .pb(dp(4.))
                .id("calendar-note")
                .role(gpui::Role::Status)
                .aria_label(words),
        )
    }

    /// Under the list of calendars: why the others are not in it.
    pub(super) fn left_out_note(&self, t: &Theme, form: &Form) -> Option<Div> {
        let words = self.stays_said(form)?;
        let line = div().border_t_1().border_color(t.border);
        Some(line.px(dp(12.)).py(dp(8.)).child(meta(words, t.text2)))
    }

    /// What is said of an event that did not get to another calendar whole. `None` when
    /// nothing at all was done, which is said as for any change.
    pub(super) fn half_moved(
        &self,
        change: &Change,
        error: &anyhow::Error,
    ) -> Option<SharedString> {
        let Change::Move { event, to, way, .. } = change else {
            return None;
        };
        let name = |account: &str, id: &str| {
            let calendars = &mut self.calendar.book.calendars.iter();
            let calendar = calendars.find(|c| c.account == account && c.id == id);
            let name = |c| self.calendar.prefs.calendar_name(c).to_string();
            calendar.map(name).unwrap_or_default()
        };
        let title = grid::title_of(event);
        let title = title.as_ref();
        let (from, to) = (name(&event.account, &event.calendar), name(&to.0, &to.1));
        Some(match error.downcast_ref::<Halfway>() {
            Some(Halfway::NotWritten(_)) => t!("calendar-move-not-written", title = title, to = to),
            Some(Halfway::Both(_)) => {
                t!("calendar-move-both", title = title, from = from, to = to)
            }
            Some(Halfway::MaybeBoth(_)) => {
                t!(
                    "calendar-move-maybe-both",
                    title = title,
                    from = from,
                    to = to
                )
            }
            None if *way == Way::Copied && error.is::<Unsure>() => {
                t!("calendar-move-unsure", title = title, from = from, to = to)
            }
            None => return None,
        })
    }
}

fn is_its_own(event: &Event, calendar: &Calendar) -> bool {
    event.account == calendar.account && event.calendar == calendar.id
}

/// What the form's Save does to `event`: changes it where it is, or puts it on `calendar`.
pub(super) fn saved(event: Event, calendar: &Calendar, way: Option<Way>, draft: Draft) -> Change {
    match way.filter(|_| !is_its_own(&event, calendar)) {
        None => Change::Update {
            event: Box::new(event),
            draft,
            times: Times::This,
        },
        Some(way) => Change::Move {
            to: (calendar.account.clone(), calendar.id.clone()),
            way,
            draft: Draft {
                key: Draft::new_key(),
                ..draft
            },
            event: Box::new(event),
        },
    }
}

impl Nimbra {
    /// `saved`, by the way the event goes there.
    pub(super) fn save_event(&self, event: Event, calendar: &Calendar, draft: Draft) -> Change {
        let way = self.way_elsewhere(&event, calendar);
        saved(event, calendar, way, draft)
    }
}

#[cfg(test)]
pub(super) mod tests;
