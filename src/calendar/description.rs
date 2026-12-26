//! An event's description, in its form: what its guests read, which its provider keeps as
//! text or as a page with links and styles. Only text is written over: the rest is shown as it
//! is, so that nothing of it is lost.

use super::changes::Change;
use super::form::Form;
use super::*;
use crate::input::TextInput;

/// How tall its field is, in lines: past the most, the text scrolls in it.
const LEAST: usize = 3;
const MOST: usize = 8;
/// In a pane of its own, which has the window's height.
const LEAST_IN_PANE: usize = 7;
const MOST_IN_PANE: usize = 16;
const LINE: f32 = 18.;

/// Whether the description can be written.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Written {
    #[default]
    Here,
    /// Its provider is asked whether something of it would be lost.
    Asking,
    /// Something would, or its provider could not say.
    AtProvider,
}

pub struct Description {
    pub field: Entity<TextInput>,
    /// As it was put in the field, with the spaces and line ends a field does not keep.
    given: String,
    pub written: Written,
    least: usize,
    most: usize,
}

/// What a field gives of a text.
fn bare(text: &str) -> String {
    text.replace("\r\n", "\n").trim().to_string()
}

impl Description {
    pub fn new(cx: &mut Context<Nimbra>, t: &Theme, place: super::grid::Where) -> Self {
        let (least, most) = match place {
            super::grid::Where::Page => (LEAST, MOST),
            super::grid::Where::Panel => (LEAST_IN_PANE, MOST_IN_PANE),
        };
        let field = cx.new(|cx| {
            let hint = || t!("calendar-description");
            let mut input = TextInput::translated(cx, hint, t.text3, t.violet);
            input.lines(least, most);
            input.tab_moves_focus();
            input
        });
        Description {
            field,
            given: String::new(),
            written: Written::Here,
            least,
            most,
        }
    }

    pub fn fill(&mut self, text: &str, cx: &mut App) {
        self.given = text.to_string();
        let shown = text.replace("\r\n", "\n");
        self.field.update(cx, |field, cx| field.set(shown, 0, cx));
    }

    /// What is saved: exactly what it was unless the user changed it.
    pub fn text(&self, cx: &App) -> String {
        let typed = bare(&self.field.read(cx).text());
        match self.written == Written::Here && typed != bare(&self.given) {
            true => typed,
            false => self.given.clone(),
        }
    }
}

impl Nimbra {
    /// Finds out whether the description in the form can be written over. Its provider is only
    /// asked about one that has not been written here.
    pub(super) fn look_at_description(&mut self, cx: &mut Context<Self>) {
        let Some(form) = &self.calendar.form else {
            return;
        };
        let Some(event) = form.event().cloned() else {
            return;
        };
        let is_written = form.description.given != event.notes;
        let provider = self.calendar.sync.provider(&event.account).cloned();
        let written = if is_written || self.is_description_ours(&event) {
            Written::Here
        } else if provider.is_none() || form.is_only_reminder() {
            Written::AtProvider
        } else {
            Written::Asking
        };
        self.set_description(written, cx);
        let Some(provider) = provider.filter(|_| written == Written::Asking) else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let asked = event.clone();
            let is_text = cx
                .background_spawn(async move { provider.notes_are_text(&asked) })
                .await;
            this.update(cx, |this, cx| {
                let form = this.calendar.form.as_ref();
                // Another one is written by now.
                if form.is_none_or(|form| {
                    form.description.written != Written::Asking || form.event() != Some(&event)
                }) {
                    return;
                }
                let written = match is_text {
                    Ok(true) => Written::Here,
                    _ => Written::AtProvider,
                };
                this.set_description(written, cx);
            })
            .ok();
        })
        .detach();
    }

    /// There is none, or it was just written here as text, which its provider may not have yet.
    fn is_description_ours(&self, event: &Event) -> bool {
        let key = EventKey::of(event);
        event.notes.trim().is_empty()
            || changes::is_not_made_yet(event)
            || self.calendar.sync.outbox.changes().any(|change| {
                let (Change::Update {
                    event: was, draft, ..
                }
                | Change::Move {
                    event: was, draft, ..
                }) = change
                else {
                    return false;
                };
                (change.is_of(&key) || change.changes_series_of(event))
                    && draft.notes == event.notes
                    && draft.notes != was.notes
            })
    }

    fn set_description(&mut self, written: Written, cx: &mut Context<Self>) {
        if let Some(form) = &mut self.calendar.form {
            form.description.written = written;
        }
        cx.notify();
    }
}

impl Form {
    /// Writes the sample's (`screens`), as typing it does.
    pub fn write_description(&mut self, text: &str, cx: &mut App) {
        let text = text.to_string();
        let field = &self.description.field;
        field.update(cx, |field, cx| {
            field.set(text, usize::MAX, cx);
            cx.emit(crate::input::InputEvent::Changed);
        });
    }

    /// Its field, or its words where they cannot be written over.
    pub(super) fn description_row(&self, t: &Theme) -> Div {
        let boxed = div()
            .debug_selector(|| "calendar-description".into())
            .flex_1()
            .min_w(dp(0.))
            .px(dp(10.))
            .py(dp(6.))
            .rounded(dp(8.))
            .bg(t.surface)
            .border_1()
            .border_color(t.control_edge)
            .line_height(dp(LINE));
        match self.description.written {
            Written::Here => boxed.child(self.description.field.clone()),
            // As tall as the field that takes its place.
            Written::Asking => boxed.child(
                div()
                    .min_h(dp(self.description.least as f32 * LINE))
                    .max_h(dp(self.description.most as f32 * LINE))
                    .overflow_hidden()
                    .child(bare(&self.description.given)),
            ),
            Written::AtProvider => div()
                .py(dp(8.))
                .flex_1()
                .min_w(dp(0.))
                .text_color(t.text2)
                .child(links::plain_notes(&self.description.given)),
        }
    }
}

#[cfg(test)]
#[path = "description_tests.rs"]
mod tests;
