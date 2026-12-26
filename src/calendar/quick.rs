//! A new event written as one sentence in its title (`sentence`): what was understood shows
//! under it, Return or a click puts it in the form, and only then is it asked who to invite.
//! Nobody is invited without being picked, even when only one person has that name.

use nimbra_core::calendar::Guest;

use super::form::Form;
use super::sentence::{self, Understood};
use super::*;
use crate::when;

/// What the form has of the sentence in its title.
#[derive(Default)]
pub struct Quick {
    /// What the title says, until it is taken or Esc leaves it as it is.
    said: Option<Understood>,
    /// The names it had once taken, and who has them.
    who: Vec<(String, Vec<Guest>)>,
}

impl Nimbra {
    /// The title changed under the user's keys.
    pub(super) fn title_typed(&mut self, cx: &mut Context<Self>) {
        let now = self.calendar.now();
        if let Some(form) = &mut self.calendar.form {
            form.quick.said = form.event().is_none().then_some(()).and_then(|()| {
                let title = form.title_or_new(cx);
                sentence::read(&title, &sentence::Words::shown(), now, form.span())
            });
        }
        cx.notify();
    }

    /// Return in the title: what it says goes in the form, else the event is saved.
    pub(super) fn title_entered(&mut self, cx: &mut Context<Self>) {
        if !self.take_sentence(cx) {
            self.save_form_without_guests(cx);
        }
    }

    fn take_sentence(&mut self, cx: &mut Context<Self>) -> bool {
        let form = self.calendar.form.as_mut();
        let Some((form, said)) = form.and_then(|form| form.quick.said.take().map(|s| (form, s)))
        else {
            return false;
        };
        form.write(&said, cx);
        let known = said.who.into_iter().map(|name| {
            let people = self.people_like(&name);
            (name, people)
        });
        let known: Vec<_> = known.filter(|(_, people)| !people.is_empty()).collect();
        if let Some(form) = &mut self.calendar.form {
            form.quick.who = known;
        }
        self.follow_form(cx);
        true
    }

    /// Esc: the title is a title. Whether there was something to leave.
    pub(super) fn leave_sentence(&mut self, cx: &mut Context<Self>) -> bool {
        let form = self.calendar.form.as_mut();
        let is_left = form.is_some_and(|form| form.quick.said.take().is_some());
        if is_left {
            cx.notify();
        }
        is_left
    }

    /// What was understood, under the title.
    pub(super) fn sentence_row(
        &self,
        t: &Theme,
        form: &Form,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        let said = form.quick.said.as_ref()?;
        let (start, end) = said.times;
        let when = if said.all_day {
            let day = when::day(start.date_naive(), when::FULL_DAY);
            format!("{day} · {}", t!("reading-event-all-day"))
        } else if start.date_naive() == end.date_naive() {
            let day = when::day(start.date_naive(), when::FULL_DAY);
            format!("{day} · {}", grid::times_said(start, end))
        } else {
            let at = |at| when::local(at, when::WEEKDAY_DAY_TIME);
            t!("reading-event-range", start = at(start), end = at(end)).to_string()
        };
        let words = format!("{}, {when}", said.title);
        let row = div()
            .id("calendar-sentence")
            .debug_selector(|| "calendar-sentence".into())
            .a11y_button(words.clone())
            .flex()
            .gap(dp(10.))
            .mx(dp(-8.))
            .p(dp(8.))
            .rounded(dp(8.))
            .bg(t.selected)
            .cursor_pointer()
            .own_press()
            .child(
                div()
                    .flex_none()
                    .pt(dp(2.))
                    .child(icon("clock", 15., t.text2)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(dp(0.))
                    .child(
                        div()
                            .truncate()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(said.title.clone()),
                    )
                    .child(div().truncate().text_color(t.text2).child(when)),
            )
            .on_click(cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.take_sentence(cx);
            }));
        // Read out as it changes, while the keys stay in the title.
        Some(
            div()
                .id("calendar-sentence-said")
                .role(gpui::Role::Status)
                .aria_label(words)
                .child(row),
        )
    }

    /// "Invite Ana?", and the people by that name, under the guests.
    pub(super) fn who_rows(
        &self,
        t: &Theme,
        form: &Form,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        let is_out = |guest: &&Guest| !form.has_guest(&guest.email);
        let (at, name, people) = form.quick.who.iter().enumerate().find_map(|(i, who)| {
            let people: Vec<&Guest> = who.1.iter().filter(is_out).collect();
            (!people.is_empty()).then_some((i, &who.0, people))
        })?;
        let (hover, focus) = (t.hover, t.focus);
        let question = t!("calendar-invite-who", name = name.as_str());
        let rows = people.into_iter().enumerate().map(|(i, guest)| {
            let picked = guest.clone();
            let name = form::name_of(guest);
            div()
                .id(("calendar-who", i))
                .debug_selector(move || format!("calendar-who-{i}"))
                .a11y_button(name.clone())
                .aria_description(guest.email.clone())
                .tab_index(0)
                .flex()
                .items_center()
                .gap(dp(8.))
                .h(dp(30.))
                .px(dp(5.))
                .rounded(dp(7.))
                .border_1()
                .border_color(gpui::transparent_black())
                .focus_visible(move |s| s.border_color(focus))
                .cursor_pointer()
                .own_press()
                .hover(move |s| s.bg(hover))
                .child(self.guest_face(guest, 20.))
                .child(div().flex_none().child(name))
                .child(
                    meta(guest.email.clone(), t.text2)
                        .flex_1()
                        .min_w(dp(0.))
                        .truncate(),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    if let Some(form) = &mut this.calendar.form {
                        form.quick.who.remove(at);
                        form.invite(picked.clone());
                    }
                    cx.notify();
                }))
        });
        Some(
            div()
                .id("calendar-who")
                .role(gpui::Role::Group)
                .aria_label(question.clone())
                .flex()
                .flex_col()
                .pl(dp(19.))
                .child(meta(question, t.text2).pl(dp(6.)).pt(dp(2.)).pb(dp(3.)))
                .children(rows),
        )
    }
}
