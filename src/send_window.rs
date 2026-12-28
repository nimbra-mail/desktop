//! The small window that asks before an assistant's message goes (`mcp`), over whatever app
//! the user is in: they answer without leaving their conversation, and Nimbra's own window
//! stays where it is. After a yes, a pill in the same place counts down the Undo delay.
//!
//! On a Mac, where a panel can take the keyboard while another app stays in front. Elsewhere
//! the question is the main window's sheet (`Ask::SendForAssistant`).

use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{
    App, Bounds, Context, DisplayId, FocusHandle, FontWeight, KeyDownEvent, Pixels, Point, Render,
    ScrollHandle, SharedString, Window, WindowHandle, div, prelude::*, px, size,
};

use super::menus::{MENU_MARGIN, popup_shadows, remove_popup};
use super::reading::button_width;
use super::{
    AssistantChoice, AssistantSend, assistant_name, assistant_send_text, short, text_width,
    title_text,
};
use crate::a11y::Accessible as _;
use crate::mcp::choices::Choice;
use crate::mcp::text;
use crate::theme::Theme;
use crate::ui::{ButtonKind, OwnPress as _, Press as _, button, dp, icon, to_screen};

/// Whether the question has its own window here.
pub(super) const ON: bool = cfg!(target_os = "macos");

/// The question's card, in design points.
const WIDTH: f32 = 440.;
const MOST_HEIGHT: f32 = 600.;
const PILL_HEIGHT: f32 = 48.;
/// The most people a question about mail names; a number says how many more.
const MOST_NAMED: usize = 6;

/// Send does nothing this soon after the window opens: the second click of a double click
/// on the conversation's own Send.
const SETTLE: Duration = Duration::from_millis(600);

/// How long "Not sent" stays.
const SAID: Duration = Duration::from_secs(5);

/// What the user did in the window. Closed in any other way, it is a no.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Did {
    /// Yes: to send it, to delete it, or to what was asked about mail.
    Send,
    Edit,
    Cancel,
    Undo,
}

type Tell = Rc<dyn Fn(Did, &mut App)>;

/// Where the window goes: in the middle of the display the pointer is on. The pill comes
/// back to the same place.
#[derive(Clone, Copy)]
pub(super) struct Place {
    display: Option<DisplayId>,
    area: Bounds<Pixels>,
}

impl Place {
    pub(super) fn at_pointer(cx: &App) -> Place {
        // Tests have no screens of their own to ask about.
        let display = (!cfg!(test))
            .then(|| crate::popup::display_at(crate::blur::screen_pointer(), cx))
            .flatten()
            .or_else(|| cx.primary_display().map(|d| d.id()));
        let area = display
            .and_then(|display| crate::popup::usable_area(display, cx))
            .unwrap_or_else(|| Bounds::new(Point::default(), size(px(1200.), px(800.))));
        Place { display, area }
    }

    /// A card of this size in design points, with the margin its shadow needs.
    fn bounds(&self, width: f32, height: f32) -> Bounds<Pixels> {
        let room = |card: f32, most: Pixels| to_screen(card + 2. * MENU_MARGIN).min(most);
        let window = size(
            room(width, self.area.size.width),
            room(height, self.area.size.height),
        );
        Bounds::centered_at(self.area.center(), window)
    }
}

enum Stage {
    Asking {
        send: Arc<AssistantSend>,
        can_edit: bool,
    },
    /// About mail in the conversation: leave a list, let someone in…
    Choosing(Arc<AssistantChoice>),
    /// The user said yes: it goes at this moment.
    Leaving(Instant),
    /// They pressed Undo.
    Unsent,
}

pub(super) struct SendWindow {
    stage: Stage,
    dark: bool,
    opened: Instant,
    focus: FocusHandle,
    /// The button Tab went to, which Return presses. None at first: the window may take the
    /// keyboard while the user types somewhere else, and that Return is no answer.
    picked: Option<Did>,
    people: ScrollHandle,
    text: ScrollHandle,
    tell: Tell,
}

/// Asks about `send`. With `keyboard`, the window takes it (the user has just pressed Send in
/// the conversation); without, it only shows: they may be typing.
pub(super) fn ask(
    send: Arc<AssistantSend>,
    place: Place,
    dark: bool,
    can_edit: bool,
    keyboard: bool,
    tell: Tell,
    cx: &mut App,
) -> anyhow::Result<WindowHandle<SendWindow>> {
    open(
        Stage::Asking { send, can_edit },
        place.bounds(WIDTH, MOST_HEIGHT),
        place,
        dark,
        keyboard,
        tell,
        cx,
    )
}

/// Asks about mail the user pressed something on, in the conversation.
pub(super) fn ask_choice(
    choice: Arc<AssistantChoice>,
    place: Place,
    dark: bool,
    tell: Tell,
    cx: &mut App,
) -> anyhow::Result<WindowHandle<SendWindow>> {
    open(
        Stage::Choosing(choice),
        place.bounds(WIDTH, MOST_HEIGHT),
        place,
        dark,
        true,
        tell,
        cx,
    )
}

/// The pill after a yes, for as long as Undo can stop the message.
pub(super) fn leaving(
    delay: Duration,
    place: Place,
    dark: bool,
    tell: Tell,
    cx: &mut App,
) -> anyhow::Result<WindowHandle<SendWindow>> {
    let says = in_seconds(delay.as_secs());
    let undo = button_width(&t!("keyboard-undo-send"), cx);
    let width = pill_words(&says, cx) + 12. + undo;
    let handle = open(
        Stage::Leaving(Instant::now() + delay),
        place.bounds(width, PILL_HEIGHT),
        place,
        dark,
        false,
        tell,
        cx,
    )?;
    handle.update(cx, |_, _, cx| {
        cx.spawn(async move |this, cx| {
            // Drawn again often enough that no second is skipped; until it closes.
            while this.update(cx, |_, cx| cx.notify()).is_ok() {
                cx.background_executor()
                    .timer(Duration::from_millis(250))
                    .await;
            }
        })
        .detach();
    })?;
    Ok(handle)
}

/// "Not sent", a few seconds, in the place of the pill Undo was pressed in.
pub(super) fn unsent(place: Place, dark: bool, cx: &mut App) {
    let width = pill_words(&t!("app-assistant-unsent"), cx) + 10.;
    let opened = open(
        Stage::Unsent,
        place.bounds(width, PILL_HEIGHT),
        place,
        dark,
        false,
        Rc::new(|_, _| {}),
        cx,
    );
    if let Ok(handle) = opened {
        cx.spawn(async move |cx| {
            cx.background_executor().timer(SAID).await;
            cx.update(|cx| remove_popup(handle, cx));
        })
        .detach();
    }
}

fn open(
    stage: Stage,
    bounds: Bounds<Pixels>,
    place: Place,
    dark: bool,
    keyboard: bool,
    tell: Tell,
    cx: &mut App,
) -> anyhow::Result<WindowHandle<SendWindow>> {
    crate::popup::open_over_apps(cx, bounds, place.display, keyboard, |window, cx| {
        crate::popup::enter(window, false);
        let view = cx.new(|cx| SendWindow {
            stage,
            dark,
            opened: Instant::now(),
            focus: cx.focus_handle(),
            picked: None,
            people: ScrollHandle::new(),
            text: ScrollHandle::new(),
            tell,
        });
        let focus = view.read(cx).focus.clone();
        window.focus(&focus, cx);
        view
    })
}

/// The width of a pill's words with the padding before them, and its border.
fn pill_words(words: &str, cx: &App) -> f32 {
    // A little air: the widths are measured a character at a time.
    (16. + text_width(words, 13., crate::theme::SANS, cx) * 1.07 + 8.).ceil()
}

fn in_seconds(n: u64) -> SharedString {
    t!("app-assistant-send-in", n = n.to_string())
}

/// Each person of a To, Cc or Bcc, split as sending splits them, without the characters no
/// one sees: their name (if any) and their address.
fn people(list: &str) -> Vec<(String, String)> {
    list.split([',', ';'])
        .map(|person| text::clean(person).trim().to_string())
        .filter(|person| !person.is_empty())
        .map(|person| {
            let address = nimbra_core::mail::address_of(&person);
            let name = match person.rfind('<') {
                Some(at) if address != person => {
                    person[..at].trim().trim_matches('"').trim().to_string()
                }
                _ => String::new(),
            };
            (name, address)
        })
        .collect()
}

impl SendWindow {
    fn did(&self, did: Did, cx: &mut App) {
        if did == Did::Send && self.opened.elapsed() < SETTLE {
            return;
        }
        // Once the window is done with this press: the answer closes it.
        let tell = self.tell.clone();
        cx.defer(move |cx| tell(did, cx));
    }

    /// The user's answer, long enough after the window opened.
    #[cfg(test)]
    pub(super) fn answer(&mut self, did: Did, cx: &mut App) {
        self.did(Did::Send, cx); // too soon: nothing
        self.opened -= SETTLE;
        self.did(did, cx);
    }

    /// A key pressed there, and the button Tab is on after it.
    #[cfg(test)]
    pub(super) fn press_key(
        &mut self,
        event: &KeyDownEvent,
        cx: &mut Context<Self>,
    ) -> Option<Did> {
        self.opened -= SETTLE;
        self.key(event, cx);
        self.picked
    }

    fn key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let stops: &[Did] = match &self.stage {
            Stage::Asking { send, can_edit } if *can_edit && !send.delete => {
                &[Did::Edit, Did::Cancel, Did::Send]
            }
            Stage::Asking { .. } | Stage::Choosing(_) => &[Did::Cancel, Did::Send],
            _ => return,
        };
        let modifiers = event.keystroke.modifiers;
        let key = event.keystroke.key.as_str();
        let back = key == "tab" && modifiers.shift && modifiers.number_of_modifiers() == 1;
        if event.is_held || modifiers.modified() && !back {
            return;
        }
        match key {
            "tab" => {
                let at = stops.iter().position(|s| Some(*s) == self.picked);
                let last = stops.len() - 1;
                self.picked = Some(
                    stops[match at {
                        None if back => last,
                        None => 0,
                        Some(at) if back => at.checked_sub(1).unwrap_or(last),
                        Some(at) => (at + 1) % stops.len(),
                    }],
                );
                cx.notify();
            }
            "enter" | "space" => {
                if let Some(did) = self.picked {
                    self.did(did, cx);
                }
            }
            "escape" => self.did(Did::Cancel, cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    fn press(
        &self,
        t: &Theme,
        kind: ButtonKind,
        label: SharedString,
        did: Did,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        button(t, kind, &label, None)
            .id(match did {
                Did::Send => "send",
                Did::Edit => "edit",
                Did::Cancel => "cancel",
                Did::Undo => "undo",
            })
            .a11y_button(label)
            .press_soft()
            .relative()
            .when(self.picked == Some(did), |d| {
                d.child(crate::ui::focus_edge(t, 9.))
            })
            .on_click(cx.listener(move |this, _, _, cx| this.did(did, cx)))
    }

    fn question(
        &self,
        t: &Theme,
        send: &AssistantSend,
        can_edit: bool,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let draft = &send.draft;
        let title = if send.delete {
            t!("app-assistant-delete-title")
        } else {
            t!(
                "app-assistant-send-title",
                name = short(&assistant_name(&send.client), 30)
            )
        };
        let subject = match text::clean_to_edit(&draft.subject).trim() {
            "" => t!("reading-print-no-subject"),
            subject => SharedString::from(subject.to_string()),
        };
        let row = |label: SharedString| {
            div().flex().gap(dp(10.)).child(
                div()
                    .w(dp(56.))
                    .flex_none()
                    .text_color(t.text3)
                    .child(label),
            )
        };
        let value = || div().flex_1().min_w_0().flex().flex_col();
        let list = |label: SharedString, list: &str| {
            let people = people(list);
            (!people.is_empty()).then(|| {
                row(label).child(value().children(people.into_iter().map(|(name, address)| {
                    let new = send
                        .unknown
                        .iter()
                        .any(|u| u.eq_ignore_ascii_case(&address));
                    let color = if new { t.amber } else { t.text3 };
                    let named = !name.is_empty();
                    // The address on a line of its own where both don't fit.
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_x(dp(6.))
                        .when(named, |d| d.child(div().max_w_full().child(name)))
                        .child(
                            div()
                                .max_w_full()
                                .when(named || new, |d| d.text_color(color))
                                .child(address),
                        )
                })))
            })
        };
        let from = draft
            .from
            .as_ref()
            .map_or_else(|| send.email.clone(), |p| p.address.clone());
        let files: Vec<String> = draft
            .attachments
            .iter()
            .map(|a| text::clean(&a.name))
            .collect();
        let unknown = send
            .unknown
            .iter()
            .map(|u| text::clean(u))
            .collect::<Vec<_>>()
            .join(", ");
        let scrolled = |id: &'static str, most: f32, handle: &ScrollHandle| {
            div()
                .id(id)
                .max_h(dp(most))
                .overflow_y_scroll()
                .track_scroll(handle)
        };
        div()
            .id("send-question")
            .role(gpui::Role::AlertDialog)
            .aria_label(title.clone())
            .w_full()
            .max_h_full()
            .flex()
            .flex_col()
            .rounded(dp(14.))
            .overflow_hidden()
            .bg(t.raised)
            .border_1()
            .border_color(t.border_strong)
            .child(
                div()
                    .flex_none()
                    .px(dp(20.))
                    .pt(dp(16.))
                    .flex()
                    .flex_col()
                    .gap(dp(4.))
                    .child(div().text_color(t.text3).child(title))
                    .child(title_text(&subject, 17., t.text).line_clamp(3)),
            )
            .child(
                div()
                    .relative()
                    .flex_none()
                    .child(
                        scrolled("send-people", 150., &self.people)
                            .px(dp(20.))
                            .pt(dp(8.))
                            .pb(dp(12.))
                            .flex()
                            .flex_col()
                            .gap(dp(2.))
                            .line_height(dp(20.))
                            .children(list(t!("app-assistant-send-to"), &draft.to))
                            .children(list(t!("app-assistant-send-cc"), &draft.cc))
                            .children(list(t!("app-assistant-send-bcc"), &draft.bcc))
                            .child(row(t!("app-assistant-send-from")).child(value().child(from)))
                            .when(!files.is_empty(), |d| {
                                d.child(
                                    row(t!("app-assistant-send-files"))
                                        .child(value().children(files)),
                                )
                            }),
                    )
                    .child(crate::scrollbars::bar(t, &self.people)),
            )
            .when(!unknown.is_empty() && !send.delete, |d| {
                d.child(
                    div()
                        .flex_none()
                        .px(dp(20.))
                        .pb(dp(12.))
                        .flex()
                        .gap(dp(8.))
                        .text_color(t.amber)
                        .child(icon("alert", 15., t.amber).mt(dp(1.5)))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                // Each of them is marked in the list too.
                                .line_clamp(4)
                                .child(t!("app-assistant-send-unknown", people = unknown)),
                        ),
                )
            })
            .child(
                div()
                    .relative()
                    .min_h(dp(60.))
                    .flex()
                    .flex_col()
                    .border_t_1()
                    .border_color(t.border)
                    .child(
                        scrolled("send-text", 216., &self.text)
                            .px(dp(20.))
                            .py(dp(14.))
                            .text_size(dp(14.))
                            .line_height(dp(21.))
                            .text_color(t.text2)
                            .child(text::clean_to_edit(&assistant_send_text(draft))),
                    )
                    .child(crate::scrollbars::bar(t, &self.text)),
            )
            .child(
                div()
                    .flex_none()
                    .pl(dp(20.))
                    .pr(dp(14.))
                    .py(dp(12.))
                    .border_t_1()
                    .border_color(t.border)
                    .child(crate::ui::dialog_buttons(
                        (can_edit && !send.delete).then(|| {
                            let label = t!("app-assistant-edit");
                            // Its words in line with the message's.
                            div()
                                .ml(dp(-14.))
                                .child(self.press(t, ButtonKind::Ghost, label, Did::Edit, cx))
                                .into_any_element()
                        }),
                        [
                            self.press(t, ButtonKind::Secondary, t!("app-cancel"), Did::Cancel, cx)
                                .into_any_element(),
                            if send.delete {
                                let label = t!("reading-delete");
                                self.press(t, ButtonKind::Secondary, label, Did::Send, cx)
                                    .text_color(t.rose)
                                    .into_any_element()
                            } else {
                                let label = t!("app-assistant-send");
                                self.press(t, ButtonKind::Primary, label, Did::Send, cx)
                                    .into_any_element()
                            },
                        ],
                    )),
            )
            .own_press()
            .into_any_element()
    }

    /// What a yes does, in the app's own words for it, to whose mail and in which account.
    fn choosing(
        &self,
        t: &Theme,
        asked: &AssistantChoice,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        // Its button's word, the title where that says more, and a line under it.
        let same = |label: SharedString, says| (label.clone(), label, says);
        let (label, title, says) = match &asked.choice {
            Choice::Archive => same(t!("system-notification-archive"), None),
            Choice::Inbox => same(t!("list-move-to-inbox"), None),
            Choice::Snooze(until) => {
                let until = chrono::DateTime::from_timestamp_millis(*until)
                    .unwrap_or_default()
                    .with_timezone(&chrono::Local);
                let when = crate::when::soon(until, crate::when::now_local());
                same(t!("snooze-menu-confirm"), Some(when.into()))
            }
            Choice::Unsubscribe(site) => same(
                t!("reading-unsubscribe"),
                Some(t!("reading-unsubscribe-asks", host = short(site, 48))),
            ),
            Choice::LetIn => (t!("screener-yes"), t!("screener-yes-tip"), None),
            Choice::Block => (t!("screener-no"), t!("screener-no-tip"), None),
        };
        let row = |label: SharedString| {
            div().flex().gap(dp(10.)).child(
                div()
                    .w(dp(56.))
                    .flex_none()
                    .text_color(t.text3)
                    .child(label),
            )
        };
        let value = || div().flex_1().min_w_0().flex().flex_col();
        let more = asked.people.len().saturating_sub(MOST_NAMED);
        let people = asked.people.iter().take(MOST_NAMED).map(|(name, address)| {
            let named = !name.is_empty();
            div()
                .flex()
                .flex_wrap()
                .gap_x(dp(6.))
                .when(named, |d| {
                    d.child(div().max_w_full().child(text::clean(name)))
                })
                .child(
                    div()
                        .max_w_full()
                        .when(named, |d| d.text_color(t.text3))
                        .child(text::clean(address)),
                )
        });
        div()
            .id("choice-question")
            .role(gpui::Role::AlertDialog)
            .aria_label(title.clone())
            .w_full()
            .flex()
            .flex_col()
            .rounded(dp(14.))
            .overflow_hidden()
            .bg(t.raised)
            .border_1()
            .border_color(t.border_strong)
            .child(
                div()
                    .px(dp(20.))
                    .pt(dp(16.))
                    .pb(dp(14.))
                    .flex()
                    .flex_col()
                    .gap(dp(4.))
                    .child(title_text(&title, 17., t.text))
                    .children(says.map(|says: SharedString| div().text_color(t.text2).child(says))),
            )
            .child(
                div()
                    .px(dp(20.))
                    .pb(dp(16.))
                    .flex()
                    .flex_col()
                    .gap(dp(4.))
                    .line_height(dp(20.))
                    .child(
                        row(t!("app-assistant-send-from")).child(
                            value()
                                .children(people)
                                .when(more > 0, |d| d.child(format!("+{more}"))),
                        ),
                    )
                    .child(
                        row(t!("app-assistant-send-to"))
                            .child(value().children(asked.emails.iter().map(|e| text::clean(e)))),
                    ),
            )
            .child(
                div()
                    .px(dp(14.))
                    .py(dp(12.))
                    .border_t_1()
                    .border_color(t.border)
                    .child(crate::ui::dialog_buttons(
                        None,
                        [
                            self.press(t, ButtonKind::Secondary, t!("app-cancel"), Did::Cancel, cx)
                                .into_any_element(),
                            if asked.choice == Choice::Block {
                                self.press(t, ButtonKind::Secondary, label, Did::Send, cx)
                                    .text_color(t.rose)
                                    .into_any_element()
                            } else {
                                self.press(t, ButtonKind::Primary, label, Did::Send, cx)
                                    .into_any_element()
                            },
                        ],
                    )),
            )
            .own_press()
            .into_any_element()
    }

    fn pill(&self, t: &Theme, says: SharedString, undo: bool, cx: &mut Context<Self>) -> gpui::Div {
        div()
            .h(dp(PILL_HEIGHT))
            .flex()
            .items_center()
            .justify_between()
            .gap(dp(12.))
            .pl(dp(16.))
            .pr(dp(8.))
            .rounded(dp(14.))
            .bg(t.raised)
            .border_1()
            .border_color(t.border_strong)
            .child(
                div()
                    .whitespace_nowrap()
                    .font_weight(FontWeight::MEDIUM)
                    .child(says),
            )
            .when(undo, |d| {
                let label = t!("keyboard-undo-send");
                d.child(self.press(t, ButtonKind::Secondary, label, Did::Undo, cx))
            })
    }
}

impl Render for SendWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::ui::apply_zoom(window);
        let t = Theme::of(self.dark);
        let card = match &self.stage {
            Stage::Asking { send, can_edit } => {
                let (send, can_edit) = (send.clone(), *can_edit);
                self.question(&t, &send, can_edit, cx)
            }
            Stage::Choosing(asked) => {
                let asked = asked.clone();
                self.choosing(&t, &asked, cx)
            }
            Stage::Leaving(at) => {
                let left = at.saturating_duration_since(Instant::now());
                // Never 0: it closes then.
                let says = in_seconds((left.as_secs_f32().ceil() as u64).max(1));
                self.pill(&t, says, true, cx).into_any_element()
            }
            Stage::Unsent => self
                .pill(&t, t!("app-assistant-unsent"), false, cx)
                .into_any_element(),
        };
        div()
            .size_full()
            .p(dp(MENU_MARGIN))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, event, _, cx| this.key(event, cx)))
            .flex()
            .flex_col()
            .justify_center()
            .font_family(crate::theme::SANS)
            .text_size(dp(13.))
            .line_height(dp(18.))
            .text_color(t.text)
            .child(
                div()
                    .max_h_full()
                    .flex()
                    .flex_col()
                    .rounded(dp(14.))
                    .shadow(popup_shadows(&t))
                    .child(card),
            )
    }
}

/// The assistants' demo's message (`mcp::demo`), from a JSON file.
#[cfg(all(target_os = "macos", debug_assertions))]
pub(super) fn made_up(path: &std::ffi::OsStr) -> (serde_json::Value, nimbra_core::mail::Draft) {
    use nimbra_core::mail;
    let said: serde_json::Value = std::fs::read(path)
        .ok()
        .and_then(|said| serde_json::from_slice(&said).ok())
        .expect("the message, as JSON");
    let word = |key: &str| said[key].as_str().unwrap_or_default().to_string();
    let files = said["files"].as_array().cloned().unwrap_or_default();
    let draft = mail::Draft {
        id: "demo".into(),
        thread_id: String::new(),
        from: None,
        to: word("to"),
        cc: word("cc"),
        bcc: word("bcc"),
        attachments: files
            .iter()
            .filter_map(|name| name.as_str())
            .map(|name| mail::Attachment {
                message_id: String::new(),
                attachment_id: String::new(),
                name: name.into(),
                mime: String::new(),
                size: 0,
                rfc_message_id: None,
            })
            .collect(),
        subject: word("subject"),
        body: word("body"),
        quoted: None,
        html: None,
        reply: None,
        protection: Default::default(),
    };
    (said, draft)
}

/// The window alone, about a made-up message: the assistants' demo asks with it, and nothing
/// is ever sent. `NIMBRA_SEND_WINDOW` names the JSON file; what the user did is printed
/// ("send", "edit" or "cancel"), and the app ends.
#[cfg(all(target_os = "macos", debug_assertions))]
pub(crate) fn try_out(path: &std::ffi::OsStr, cx: &mut App) {
    crate::system::out_of_the_dock();
    let (said, draft) = made_up(path);
    let word = |key: &str| said[key].as_str().unwrap_or_default().to_string();
    let unknown = said["unknown"].as_array().cloned().unwrap_or_default();
    // Without an Undo delay to count down: a draft to delete, a question about mail.
    let delete = said["delete"] == true || said["stage"] == "choice";
    let (answer, _) = futures::channel::oneshot::channel();
    let send = Arc::new(AssistantSend {
        client: word("client"),
        account: String::new(),
        email: word("email"),
        draft,
        edited: false,
        delete,
        unknown: unknown
            .iter()
            .filter_map(|address| address.as_str().map(String::from))
            .collect(),
        answer: super::Answer::new(answer),
    });
    let dark = super::system_events::system_is_dark(cx);
    let place = Place::at_pointer(cx);
    let shown: Rc<std::cell::Cell<Option<WindowHandle<SendWindow>>>> = Rc::default();
    let showing = shown.clone();
    let quit_in = |after: Duration, cx: &mut App| {
        cx.spawn(async move |cx| {
            cx.background_executor().timer(after).await;
            cx.update(|cx| cx.quit());
        })
        .detach();
    };
    let tell: Tell = Rc::new(move |did, cx| {
        if let Some(handle) = showing.take() {
            remove_popup(handle, cx);
        }
        match did {
            Did::Send if delete => {
                println!("send");
                quit_in(Duration::from_millis(300), cx);
            }
            Did::Send => {
                println!("send");
                let undone: Tell = {
                    let showing = showing.clone();
                    Rc::new(move |_, cx| {
                        if let Some(handle) = showing.take() {
                            remove_popup(handle, cx);
                        }
                        unsent(place, dark, cx);
                    })
                };
                // As long as the user's own setting has it.
                let delay = crate::outbox::undo_delay(crate::settings::load().undo_send);
                showing.set(leaving(delay, place, dark, undone, cx).ok());
                // Gone as the message goes.
                let showing = showing.clone();
                cx.spawn(async move |cx| {
                    cx.background_executor().timer(delay).await;
                    cx.update(|cx| {
                        if let Some(handle) = showing.take() {
                            remove_popup(handle, cx);
                        }
                    });
                })
                .detach();
                quit_in(delay + SAID, cx);
            }
            _ => {
                println!("{}", if did == Did::Edit { "edit" } else { "cancel" });
                quit_in(Duration::from_millis(300), cx);
            }
        }
        // Its end closes nothing else here: the demo reads the line, then waits no more.
        use std::io::Write as _;
        let _ = std::io::stdout().flush();
    });
    match said["stage"].as_str() {
        Some("choice") => {
            let words = |key: &str| -> Vec<String> {
                let list = said[key].as_array().cloned().unwrap_or_default();
                list.iter()
                    .filter_map(|w| w.as_str().map(String::from))
                    .collect()
            };
            let (answer, _) = futures::channel::oneshot::channel();
            let choice = Arc::new(AssistantChoice {
                choice: match word("choice").as_str() {
                    "archive" => Choice::Archive,
                    "inbox" => Choice::Inbox,
                    "snooze" => Choice::Snooze(said["until"].as_i64().unwrap_or_default()),
                    "accept" => Choice::LetIn,
                    "block" => Choice::Block,
                    _ => Choice::Unsubscribe(word("site")),
                },
                account: String::new(),
                emails: words("emails"),
                people: words("names").into_iter().zip(words("people")).collect(),
                answer: super::Answer::new(answer),
            });
            shown.set(ask_choice(choice, place, dark, tell, cx).ok());
        }
        Some("leaving") => {
            leaving(Duration::from_secs(10), place, dark, tell, cx).ok();
        }
        Some("unsent") => unsent(place, dark, cx),
        _ => shown.set(ask(send, place, dark, true, true, tell, cx).ok()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everyone_a_message_goes_to_is_named_as_sending_reads_them() {
        let person = |name: &str, address: &str| (name.to_string(), address.to_string());
        assert_eq!(
            people("Léa <lea@x.test>, \"Ben\" <ben@x.test>; carl@x.test,"),
            [
                person("Léa", "lea@x.test"),
                person("Ben", "ben@x.test"),
                person("", "carl@x.test"),
            ]
        );
        // A name that looks like an address doesn't hide the real one, nor do characters
        // no one sees.
        assert_eq!(
            people("lea@x.test\u{202e} <eve@y.test>"),
            [person("lea@x.test", "eve@y.test")]
        );
    }
}
