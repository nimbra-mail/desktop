//! Writing help that changes the message, in the message itself: the page holds it still under
//! a passing light while the model reads it, then only what changed is changed there, marked,
//! to accept or reject (`editor.html`). Its bold, links and pictures stay, as the model's
//! answer never takes the message's place.
//!
//! Fix grammar sends the words alone and corrects letters (`ai::changes`). The others send the
//! formatting with them, and can change it (`ai::rewrite`). Without the web editor they are on
//! the card (`ai_compose.rs`).

use super::*;
use crate::ai::{
    self, StopOnDrop, Update,
    actions::Action,
    changes::{self, Change},
    model::AiError,
    prompt::{self, Job},
    rewrite::{self, Edit},
    settings as ai_settings,
};
use crate::editor::ProofreadAsks;

/// Each one's number, so an answer to one that was replaced is dropped.
static RUNS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// A change to the message: on its way, or the last one made.
pub(super) struct Proofread {
    action: Action,
    /// The request, stopped when dropped.
    on_its_way: Option<(u64, StopOnDrop)>,
}

/// What the page gave to read.
enum Given {
    Text(String),
    Lines(Vec<rewrite::Line>),
}

/// How a proofread ended.
#[derive(Debug, PartialEq)]
enum Ended {
    Changes(Vec<Change>),
    Edits(Vec<Edit>),
    /// Stopped at the limit (Settings › AI): the rest of the message would read as removed.
    Cut,
    Failed(AiError),
}

/// What the model's whole `answer` changes in what it was given for `action`.
fn outcome(action: &Action, given: &Given, answer: &str) -> Ended {
    let answer = prompt::tidy(answer);
    if answer.is_empty() {
        return Ended::Failed(AiError::BadAnswer);
    }
    let text = match given {
        Given::Text(text) => text,
        Given::Lines(lines) => {
            let asked = match action {
                Action::Ask { instruction } => instruction,
                _ => "",
            };
            let in_order = matches!(action, Action::Translate { .. });
            return match rewrite::edits(lines, &answer, asked, in_order) {
                Ok(edits) => Ended::Edits(edits),
                Err(rewrite::Unusable::Nothing) => Ended::Failed(AiError::BadAnswer),
                Err(rewrite::Unusable::TooLong) => Ended::Failed(AiError::TooLong),
            };
        }
    };
    match changes::changes(text, &answer) {
        Some(changes) => Ended::Changes(changes),
        None => Ended::Failed(AiError::TooLong),
    }
}

impl Nimbra {
    /// Starts `action` in the message, in place of the card. False where there is no web editor.
    pub(super) fn proofread(&mut self, action: &Action, cx: &mut Context<Self>) -> bool {
        let Some(composer) = self.compose.as_mut().filter(|c| c.rich) else {
            return false;
        };
        let Some(editor) = &self.editor else {
            return false;
        };
        composer.ai.card = None;
        composer.ai.proofread = Some(Proofread {
            action: action.clone(),
            on_its_way: None,
        });
        editor.proofread(false, *action != Action::FixGrammar);
        // Return accepts, there.
        self.back_to_message(cx);
        cx.notify();
        true
    }

    /// What the page asks for during a proofread.
    pub(super) fn proofread_asks(&mut self, asks: ProofreadAsks, cx: &mut Context<Self>) {
        match asks {
            ProofreadAsks::Read(text) => self.proofread_given(Given::Text(text), cx),
            ProofreadAsks::Lines(lines) => self.proofread_given(Given::Lines(lines), cx),
            ProofreadAsks::Stop => {
                if let Some(composer) = self.compose.as_mut() {
                    composer.ai.proofread = None;
                }
            }
            ProofreadAsks::Again => {
                let Some(action) = self.proofread_action() else {
                    return;
                };
                // Another provider since: its notice first.
                if ai_settings::load().needs_notice_for(&action) {
                    self.start_review(action, cx);
                } else if let Some(editor) = &self.editor {
                    editor.proofread(true, action != Action::FixGrammar);
                }
            }
            ProofreadAsks::Settings => self.open_ai_settings_from_composer(cx),
        }
    }

    fn proofread_action(&self) -> Option<Action> {
        let proofread = self.compose.as_ref()?.ai.proofread.as_ref()?;
        Some(proofread.action.clone())
    }

    /// Sends what the page gave to the model.
    fn proofread_given(&mut self, given: Given, cx: &mut Context<Self>) {
        let settings = ai_settings::load();
        let Some(action) = self.proofread_action() else {
            return;
        };
        // Turned off, or another provider chosen, since it was asked for: nothing goes
        // anywhere without the user's yes to it.
        if !settings.ready() || settings.needs_notice_for(&action) {
            self.proofread_ended(Ended::Failed(AiError::NotSetUp));
            return;
        }
        let job = match &given {
            Given::Text(text) => Job {
                text: text.clone(),
                budget: settings.budget(),
                ..Default::default()
            },
            Given::Lines(lines) => Job {
                text: rewrite::text(lines),
                markup: Some(rewrite::markup(lines, matches!(action, Action::Ask { .. }))),
                me: self.writer(),
                budget: settings.budget(),
                ..Default::default()
            },
        };
        let voice = self
            .voice_source(&settings, cx)
            .filter(|_| action.writes_as_the_user());
        let Some(composer) = self.compose.as_mut() else {
            return;
        };
        let serial = composer.serial;
        let mut running = ai::start_like(action.clone(), job, voice, settings);
        let run = RUNS.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
        composer.ai.proofread = Some(Proofread {
            action: action.clone(),
            on_its_way: Some((run, StopOnDrop(running.cancel.clone()))),
        });
        cx.spawn(async move |this, cx| {
            use futures::StreamExt as _;
            let mut answer = String::new();
            let ended = loop {
                match running.updates.next().await {
                    Some(Update::Voice(_)) => {}
                    Some(Update::Text(more)) => answer.push_str(&more),
                    Some(Update::Done) => {
                        let compared = cx
                            .background_executor()
                            .spawn(async move { outcome(&action, &given, &answer) });
                        break compared.await;
                    }
                    Some(Update::Cut) => break Ended::Cut,
                    Some(Update::Failed(e)) => break Ended::Failed(e),
                    None => return,
                }
            };
            this.update(cx, |this, cx| {
                this.on_serial(serial, cx, |this, _| {
                    let current = this
                        .compose
                        .as_mut()
                        .and_then(|c| c.ai.proofread.as_mut())
                        .and_then(|p| p.on_its_way.take_if(|(own, _)| *own == run))
                        .is_some();
                    if current {
                        this.proofread_ended(ended);
                    }
                });
            })
            .ok();
        })
        .detach();
    }

    fn proofread_ended(&self, ended: Ended) {
        let Some(editor) = &self.editor else {
            return;
        };
        match ended {
            Ended::Edits(edits) => {
                let most: usize = edits
                    .iter()
                    .map(|edit| match edit {
                        Edit::Words { changes, .. } => changes.len(),
                        _ => 1,
                    })
                    .sum();
                let counts = (0..=most)
                    .map(|count| t!("ai-edit-count", count = count).to_string())
                    .collect();
                editor.rewrite_done(&edits, counts);
            }
            Ended::Changes(changes) => {
                let counts = (0..=changes.len())
                    .map(|count| t!("ai-fix-count", count = count).to_string())
                    .collect();
                editor.proofread_done(&changes, counts);
            }
            Ended::Cut => {
                let limit = crate::i18n::number(u64::from(ai_settings::load().answer_limit()));
                editor.proofread_says(
                    &t!("ai-limit-reached", limit = limit),
                    vec![("settings", t!("ai-limit-change").to_string())],
                );
            }
            Ended::Failed(e) => {
                let mut buttons = vec![("again", t!("ai-card-again").to_string())];
                if e.set_up() {
                    buttons.push(("settings", t!("ai-card-open-settings").to_string()));
                }
                editor.proofread_says(&settings_window::settings_ai::error_text(e), buttons);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_becomes_changes() {
        let fix = |text: &str, answer: &str| {
            outcome(&Action::FixGrammar, &Given::Text(text.into()), answer)
        };
        let Ended::Changes(changes) = fix("un chein", "```\nun chien\n```") else {
            panic!("changes");
        };
        assert_eq!(changes.len(), 1);
        assert_eq!(fix("un chien", "un chien"), Ended::Changes(Vec::new()));
        // Nothing back never empties the message.
        assert_eq!(fix("un chien", " \n"), Ended::Failed(AiError::BadAnswer));
    }

    #[test]
    fn an_answer_with_formatting_becomes_edits() {
        let line = rewrite::Line {
            solo: true,
            runs: vec![rewrite::Run {
                t: "See you Tuesday".into(),
                ..Default::default()
            }],
            ..Default::default()
        };
        let ask = Action::Ask {
            instruction: "make Tuesday Thursday".into(),
        };
        let given = Given::Lines(vec![line]);
        let answer = "```html\n<p>See you Thursday</p>\n```";
        let Ended::Edits(edits) = outcome(&ask, &given, answer) else {
            panic!("edits");
        };
        assert!(matches!(&edits[..], [Edit::Words { line: 0, changes }] if changes.len() == 1));
        assert_eq!(
            outcome(&ask, &given, "<p> </p>"),
            Ended::Failed(AiError::BadAnswer)
        );
    }
}
