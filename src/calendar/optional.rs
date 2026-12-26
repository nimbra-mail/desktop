//! Guests who may come or not, as Cc is to an email: a line of their own under the others',
//! once it is asked for. A name is typed in it, dragged between the two, or pressed to
//! change lines. The provider tells them which they are.

use nimbra_core::calendar::Guest;

use super::form::Form;
use super::*;

/// A guest dragged from a line to the other.
#[derive(Clone)]
struct DraggedGuest {
    email: String,
    is_optional: bool,
    look: crate::glide::Look,
    dark: bool,
}

impl crate::glide::Card for DraggedGuest {
    fn card(
        &self,
        pose: crate::glide::Pose,
        _: gpui::Point<gpui::Pixels>,
        _: Option<gpui::Size<gpui::Pixels>>,
    ) -> AnyElement {
        let t = Theme::of(self.dark);
        crate::glide::lifted((self.look)(), None, 7., pose.lift, &t)
    }
}

impl Form {
    /// Their line shows: it was asked for, or has someone.
    fn has_optional_line(&self) -> bool {
        self.optional_line || self.guests.iter().any(|guest| guest.optional)
    }

    /// Puts a guest on the other line, or on this one.
    fn set_optional(&mut self, email: &str, is_optional: bool) {
        // Emptied, it stays for who comes next.
        self.optional_line |= self.has_optional_line() || is_optional;
        let mut guests = self.guests.iter_mut();
        if let Some(guest) = guests.find(|guest| guest.email == email) {
            guest.optional = is_optional;
        }
    }
}

impl Nimbra {
    /// A line of the guests' field takes a guest dragged from the other.
    fn takes_guests<E: InteractiveElement>(
        el: E,
        t: &Theme,
        is_optional: bool,
        cx: &mut Context<Self>,
    ) -> E {
        let tint = t.hover;
        el.drag_over::<DraggedGuest>(move |s, dragged, _, _| {
            if dragged.is_optional == is_optional {
                s
            } else {
                s.bg(tint)
            }
        })
        .on_drop(cx.listener(move |this, dragged: &DraggedGuest, _, cx| {
            crate::glide::landed();
            if let Some(form) = &mut this.calendar.form {
                form.set_optional(&dragged.email, is_optional);
            }
            cx.notify();
        }))
    }

    /// The guests' two lines, or the first alone with the word that opens the other.
    pub(super) fn guest_field(&self, t: &Theme, form: &Form, cx: &mut Context<Self>) -> Div {
        let (hover, focus) = (t.hover, t.focus);
        let open = (!form.has_optional_line()).then(|| {
            let word = div()
                .id("calendar-optional")
                .debug_selector(|| "calendar-optional".into())
                .a11y_button(t!("calendar-optional"))
                .tab_index(0)
                .flex()
                .flex_none()
                .items_center()
                .h(dp(24.))
                .px(dp(6.))
                .rounded(dp(6.))
                .border_1()
                .border_color(gpui::transparent_black())
                .focus_visible(move |s| s.border_color(focus))
                .cursor_pointer()
                .own_press()
                .hover(move |s| s.bg(hover))
                .text_color(t.text2)
                .child(t!("calendar-optional"))
                .on_click(cx.listener(|this, _, _, cx| {
                    cx.stop_propagation();
                    this.open_optional_line(cx)
                }));
            Self::takes_guests(word, t, true, cx)
        });
        let optional = form.has_optional_line().then(|| {
            let line = self
                .guest_line(t, form, true, cx)
                .border_t_1()
                .border_color(t.border);
            Self::takes_guests(line, t, true, cx)
        });
        let others = self.guest_line(t, form, false, cx).children(open);
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(dp(0.))
            .rounded(dp(8.))
            .bg(t.surface)
            .border_1()
            .border_color(t.control_edge)
            .child(Self::takes_guests(others, t, false, cx))
            .children(optional)
    }

    fn guest_line(&self, t: &Theme, form: &Form, is_optional: bool, cx: &mut Context<Self>) -> Div {
        let label = is_optional.then(|| {
            div()
                .flex_none()
                .pl(dp(7.))
                .pr(dp(4.))
                .text_color(t.text2)
                .child(t!("calendar-optional"))
        });
        let guests = form.guests.iter().enumerate();
        let guests = guests.filter(|(_, guest)| guest.optional == is_optional);
        let chips: Vec<AnyElement> = guests
            .map(|(i, guest)| {
                let chip = self.guest_chip(t, i, guest, cx);
                self.changes_line(t, chip, guest, cx)
            })
            .collect();
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(dp(4.))
            .p(dp(3.))
            .rounded(dp(7.))
            .children(label)
            .children(chips)
            .child(
                div()
                    .flex()
                    .flex_1()
                    .items_center()
                    .min_w(dp(if is_optional { 60. } else { 110. }))
                    .h(dp(24.))
                    .px(dp(6.))
                    .child(form.guest_input(is_optional).clone()),
            )
    }

    /// Pressed or dragged, a guest goes to the other line.
    fn changes_line(
        &self,
        t: &Theme,
        chip: Stateful<Div>,
        guest: &Guest,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (hover, focus) = (t.selected, t.focus);
        let is_optional = guest.optional;
        let words = if is_optional {
            t!("calendar-make-required")
        } else {
            t!("calendar-make-optional")
        };
        let name = form::name_of(guest);
        let dragged = DraggedGuest {
            email: guest.email.clone(),
            is_optional,
            look: {
                let (t, name, guest) = (*t, name.clone(), guest.clone());
                let tone = crate::data::tone_of(&guest.email, &name);
                let initials = crate::data::initials(&name);
                Rc::new(move || {
                    let face = avatar(tone, &initials, 18.).into_any_element();
                    form::chip(&t, face, &name).pr(dp(8.)).into_any_element()
                })
            },
            dark: t.dark,
        };
        let email = guest.email.clone();
        chip.a11y_button(name)
            .aria_description(words.clone())
            .tooltip(tip(t.dark, words, ""))
            .tab_index(0)
            .cursor_pointer()
            .own_press()
            .hover(move |s| s.bg(hover))
            .focus_visible(move |s| s.border_color(focus))
            .on_drag(dragged, |dragged, grab, window, cx| {
                crate::glide::start(dragged, grab, window, cx)
            })
            .on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                if let Some(form) = &mut this.calendar.form {
                    form.set_optional(&email, !is_optional);
                }
                cx.notify();
            }))
            .into_any_element()
    }

    pub(super) fn open_optional_line(&mut self, cx: &mut Context<Self>) {
        use gpui::Focusable as _;
        if let Some(form) = &mut self.calendar.form {
            form.optional_line = true;
            self.pending_focus = Some(form.guest_input(true).read(cx).focus_handle(cx));
        }
        cx.notify();
    }
}

#[cfg(test)]
#[path = "optional_tests.rs"]
mod tests;
