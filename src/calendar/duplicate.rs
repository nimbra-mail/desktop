//! An event written again as a new one: the form opens with all it has but its guests, who
//! hear of nothing until they are put back, and how it repeats. Nothing is made before Save.

use nimbra_core::calendar::{Answer, Draft, Guest, When};

use super::form::Form;
use super::*;

/// What the form of a copy knows of the event it is made from.
pub struct Copied {
    /// It is not in the way of its own copy (`form_availability`).
    pub event: Event,
    /// Who was in it, to put back at once.
    guests: Vec<Guest>,
}

/// How many days it moves by not to be over already: to today at its hours, else tomorrow.
fn days_to_come(event: &Event, now: DateTime<Local>) -> i64 {
    let first = event.start.moment().date_naive();
    let away = (now.date_naive() - first).num_days();
    if event.end.moment() > now {
        return 0;
    }
    let is_over = |days| match event.end {
        When::At(_) => later(event.end, days).moment() <= now,
        When::Day(_) => false,
    };
    match is_over(away) {
        true => away + 1,
        false => away,
    }
}

/// The same hours `days` later, also over a change of the clocks.
fn later(at: When, days: i64) -> When {
    match at {
        When::Day(day) => When::Day(days_away(day, days)),
        When::At(_) => When::At(grid::days_later(at.moment(), days).to_utc()),
    }
}

/// Who was in `event`, its organizer too when it is a meeting: alone in it, they are whose
/// calendar it is in.
fn people(event: &Event) -> impl Iterator<Item = &Guest> {
    let is_meeting = !event.guests.is_empty() || event.answer.is_some();
    let organizer = event.organizer.iter().filter(move |_| is_meeting);
    let all = organizer.chain(&event.guests);
    all.filter(|guest| !guest.is_calendar())
}

/// Its provider made its video link: one written in its place or its notes is copied there.
fn has_made_link(event: &Event) -> bool {
    let is_written = |link: &String| event.place.contains(link) || event.notes.contains(link);
    event.join.as_ref().is_some_and(|link| !is_written(link))
}

impl Nimbra {
    /// ⇧D, or the button of the open card.
    pub(super) fn duplicate_open_event(&mut self, cx: &mut Context<Self>) {
        let Some(event) = self.open_event().cloned() else {
            return;
        };
        let own = self.calendar.book.calendar_of(&event);
        let own = own.filter(|calendar| calendar.writable).cloned();
        let Some(calendar) = own.or_else(|| self.usual_calendar(None)) else {
            self.notice = Some(self.no_calendar_words());
            cx.notify();
            return;
        };
        let days = days_to_come(&event, self.calendar.now());
        let mine = self.my_addresses();
        let mut others: Vec<Guest> = Vec::new();
        for guest in people(&event).filter(|guest| !mine.contains(&guest.email.to_lowercase())) {
            let is_there = |other: &Guest| other.email.eq_ignore_ascii_case(&guest.email);
            if !others.iter().any(is_there) {
                others.push(Guest {
                    answer: Answer::Waiting,
                    ..guest.clone()
                });
            }
        }
        let draft = Draft {
            key: Draft::new_key(),
            start: later(event.start, days),
            end: later(event.end, days),
            guests: Vec::new(),
            repeat: None,
            video: calendar.video && has_made_link(&event),
            ..Draft::of(&event)
        };
        let place = self.shown_place();
        self.write_event(place, None, &draft, (calendar.account, calendar.id), cx);
        if let Some(form) = &mut self.calendar.form {
            form.copied = Some(Copied {
                event,
                guests: others,
            });
        }
        self.follow_form(cx);
    }

    /// Under the guests of a copy: those of the event it is made from, put back at once.
    pub(super) fn put_back_row(
        &self,
        t: &Theme,
        form: &Form,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let gone = form.left_out();
        let name = |i: usize| solve::first_name(&gone[i]);
        let words = match gone.len() {
            0 => return None,
            1 => t!("calendar-put-back-one", a = name(0)),
            2 => t!("calendar-put-back-two", a = name(0), b = name(1)),
            3 => t!(
                "calendar-put-back-three",
                a = name(0),
                b = name(1),
                c = name(2)
            ),
            n => t!("calendar-put-back-many", n = n),
        };
        let (hover, focus) = (t.hover, t.focus);
        let line = div()
            .id("calendar-put-back")
            .debug_selector(|| "calendar-put-back".into())
            .a11y_button(words.clone())
            .tab_index(0)
            .min_w(dp(0.))
            .flex()
            .items_center()
            .h(dp(28.))
            .px(dp(7.))
            .rounded(dp(7.))
            .border_1()
            .border_color(gpui::transparent_black())
            .focus_visible(move |s| s.border_color(focus))
            .cursor_pointer()
            .own_press()
            .hover(move |s| s.bg(hover))
            .text_color(t.violet)
            .font_weight(FontWeight::MEDIUM)
            .child(div().min_w(dp(0.)).truncate().child(words))
            .on_click(cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                if let Some(form) = &mut this.calendar.form {
                    form.put_back();
                }
                // The line goes, and the keys with it: to the field over it.
                this.focus_form_guests(cx);
                cx.notify();
            }));
        Some(div().flex().pl(dp(23.)).child(line))
    }
}

impl Form {
    /// The guests of the event it is a copy of that are not in it.
    fn left_out(&self) -> Vec<Guest> {
        let all = self.copied.iter().flat_map(|copied| &copied.guests);
        let is_in = |guest: &Guest| self.has_guest(&guest.email);
        all.filter(|guest| !is_in(guest)).cloned().collect()
    }

    fn put_back(&mut self) {
        for guest in self.left_out() {
            self.invite(guest);
        }
    }
}

#[cfg(test)]
#[path = "duplicate_tests.rs"]
mod tests;
