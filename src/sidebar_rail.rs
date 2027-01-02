//! The sidebar as a rail of icons: every row it has, in the same order, without its words. A
//! row's name is its tooltip, its count a small number beside its icon, a section's title a
//! line between the rows. The sidebar's edge dragged far enough in shrinks it to the rail and
//! dragged out brings the names back; a shortcut, the View menu and the command palette do
//! the same.
//!
//! The rows are the sidebar's own (`sidebar.rs`), drawn narrower: their menus, drops, keys and
//! words for a screen reader stay as they are.

use super::*;
use unicode_segmentation::UnicodeSegmentation as _;

/// How wide the rail is. On a Mac the traffic lights (60 across) fit between its insets;
/// elsewhere only its icons have to.
pub(super) const RAIL_W: f32 = if cfg!(target_os = "macos") { 84. } else { 60. };

/// Dragged narrower than this, the sidebar shrinks to its icons; dragged wider than that,
/// its names come back. Apart, so that a hand resting between them switches once.
const SHRINKS_AT: f32 = 104.;
const OPENS_AT: f32 = 118.;

/// The rail's buttons (`window_controls`): a row under the traffic lights, or one under the
/// other where there are none.
const CONTROL: f32 = 28.;
const CONTROLS_ROW: f32 = 32.;

/// The line between two sections.
const RULE_W: f32 = 20.;
/// A count past this is shown as "99+" (its tooltip says it all).
const MOST_SHOWN: u64 = 99;

/// The sidebar's right edge, dragged.
#[derive(Clone, Copy, Debug)]
pub(super) struct Grab {
    /// Where the pointer pressed it, and the sidebar's width then.
    pub pointer: f32,
    pub width: f32,
    /// The width kept in the settings then: what the names come back to when the drag ends
    /// on the icons.
    pub kept: f32,
}

/// What dragging the edge to a width does.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Drag {
    Shrink,
    Open(f32),
    Size(f32),
    Stay,
}

/// The sidebar dragged `to` a width, from its icons (`rail`) or its names.
fn dragged(rail: bool, to: f32) -> Drag {
    let width = to.clamp(SIDEBAR_MIN, SIDEBAR_MAX);
    match rail {
        true if to > OPENS_AT => Drag::Open(width),
        true => Drag::Stay,
        false if to < SHRINKS_AT => Drag::Shrink,
        false => Drag::Size(width),
    }
}

/// A count in the room beside an icon.
fn short_count(count: &str) -> String {
    match count.parse::<u64>() {
        Ok(n) if n > MOST_SHOWN => format!("{MOST_SHOWN}+"),
        _ => count.to_string(),
    }
}

/// What tells rows with the same icon apart (labels, folders, smart mailboxes): the first
/// letter, or emoji, of the name. None for the mailboxes, whose icons are their own.
fn initial(icon: &str, name: &str) -> Option<String> {
    matches!(icon, "tag" | "folder" | "funnel")
        .then(|| name.trim_start().graphemes(true).next())
        .flatten()
        .map(str::to_uppercase)
}

/// A row of the rail: its icon, in the middle, with its count over and its initial under it
/// on the right.
pub(super) fn rail_row(
    t: &Theme,
    name: &str,
    label: &str,
    count: Option<String>,
    selected: bool,
    tint: Option<Hsla>,
) -> Div {
    let hover = t.hover;
    let color = tint.unwrap_or(if selected { t.violet } else { t.text2 });
    let letter = initial(name, label).map(|letter| {
        rail_mark(letter, if selected { t.text } else { t.text2 })
            .top(dp(5.))
            .font_family(crate::theme::SANS)
    });
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .h(dp(NAV_ROW))
        .rounded(dp(NAV_RADIUS))
        .cursor_pointer()
        .when(selected, |d| d.relative().child(active_pill(t)))
        .when(!selected, |d| d.hover(move |s| s.bg(hover)))
        .child(
            div()
                .relative()
                .flex_none()
                .size(dp(16.))
                .child(icon(name, 16., color))
                .children(rail_count(t, count, selected))
                .children(letter),
        )
}

/// A row's count, at the top right of what stands for it.
pub(super) fn rail_count(t: &Theme, count: Option<String>, selected: bool) -> Option<Div> {
    let color = if selected { t.accent_text } else { t.text2 };
    count.map(|n| rail_mark(short_count(&n), color).top(dp(-5.)))
}

/// Small words just right of an icon. They take no room, so the icons stay in line.
fn rail_mark(text: String, color: Hsla) -> Div {
    div()
        .absolute()
        .left(dp(17.))
        .whitespace_nowrap()
        .font_family(crate::theme::MONO)
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(dp(9.5))
        .line_height(dp(12.))
        .text_color(color)
        .child(text)
}

/// A section's title in the rail: a line, or the arrow that says its rows are folded away.
pub(super) fn rail_rule(t: &Theme, open: bool) -> Div {
    div()
        .flex()
        .items_center()
        .justify_center()
        .w_full()
        .h(dp(12.))
        .child(if open {
            div()
                .w(dp(RULE_W))
                .h(px(1.))
                .bg(t.border_strong)
                .into_any_element()
        } else {
            icon("next", 11., t.text3).into_any_element()
        })
}

impl Nimbra {
    /// Whether the sidebar is its rail of icons, shown or not.
    pub(super) fn rail(&self) -> bool {
        self.sidebar_prefs.icons_only
    }

    /// The sidebar's width `ahead` seconds from now, on its way between its names and its
    /// icons.
    pub(super) fn side_w_at(&self, ahead: f32) -> f32 {
        let to = self.side_w();
        match self.sidebar_resized {
            Some((from, _)) => from + (to - from) * self.rail_slide(ahead),
            None => to,
        }
    }

    /// How far that change is, from 0 to 1.
    fn rail_slide(&self, ahead: f32) -> f32 {
        self.sidebar_resized.map_or(1., |(_, at)| {
            panel_ease((at.elapsed().as_secs_f32() + ahead) / PANEL_SLIDE_SECONDS)
        })
    }

    /// The sidebar slides in or out, or between its names and its icons.
    pub(super) fn sidebar_moving(&self) -> bool {
        self.sidebar_sliding()
            || self
                .sidebar_resized
                .is_some_and(|(_, at)| at.elapsed().as_secs_f32() < PANEL_SLIDE_SECONDS)
    }

    /// Shrinks the sidebar to its icons or brings its names back, kept for the next launch.
    /// Every way in comes here: the drag, the button, the shortcut, the menu, the palette.
    pub(super) fn set_rail(&mut self, rail: bool, cx: &mut Context<Self>) {
        if rail == self.rail() {
            return;
        }
        let from = self.side_w_at(0.);
        let seen = self.sidebar_place(0.).is_some();
        let mut prefs = self.sidebar_prefs;
        prefs.icons_only = rail;
        self.set_sidebar_prefs(prefs, cx);
        self.sidebar_resized =
            (seen && !crate::system::reduces_motion()).then(|| (from, std::time::Instant::now()));
        // The rows are of other heights now, so the one the keys are on is looked for again.
        self.reveal_cursor.set(self.pane == Pane::Sidebar);
        // Asked for in a window with no room for the names: they show all the same, as a
        // hidden sidebar brought back there does (`fit_panes` hides it on a change only).
        if let Some(frame) = self.frame {
            self.narrow.no_sidebar = self.no_sidebar_at(from_screen(frame.size.width));
        }
    }

    /// The shortcut, the View menu and the palette: icons, or names again. A hidden sidebar
    /// comes in as its icons.
    pub(super) fn toggle_rail(&mut self, cx: &mut Context<Self>) {
        if self.sidebar_open {
            self.set_rail(!self.rail(), cx);
        } else {
            self.set_rail(true, cx);
            self.toggle_sidebar(cx);
        }
    }

    /// The sidebar's edge, held by `grab`, dragged to `pointer`.
    pub(super) fn drag_sidebar(&mut self, grab: Grab, pointer: f32, cx: &mut Context<Self>) {
        match dragged(self.rail(), grab.width + pointer - grab.pointer) {
            Drag::Shrink => {
                self.set_rail(true, cx);
                // Opened again, it is as wide as before the drag, not as narrow as it got.
                self.settings.sidebar_width = grab.kept;
            }
            Drag::Open(width) => {
                self.set_rail(false, cx);
                self.settings.sidebar_width = width;
            }
            Drag::Size(width) => self.settings.sidebar_width = width,
            Drag::Stay => {}
        }
    }

    /// The traffic lights' left edge in the sidebar, in screen points: 18 in, or in the
    /// middle of the rail.
    pub(super) fn lights_left(&self) -> f32 {
        const LEFT: f32 = 18.;
        const LIGHTS_W: f32 = 60.;
        let middle = (RAIL_W * crate::ui::zoom() - LIGHTS_W) / 2.;
        let there = self.rail_slide(0.);
        let rail = if self.rail() { there } else { 1. - there };
        LEFT + (middle - LEFT) * rail
    }

    /// How strongly the top's buttons show: those of the rail and those of the names are in
    /// different places, so they come in as the sidebar gets there.
    pub(super) fn controls_shown(&self) -> f32 {
        self.rail_slide(0.).powi(2)
    }

    /// Where the rail's buttons go, from the sidebar's left edge and its top row's: the
    /// sidebar button, then reload.
    pub(super) fn rail_control(&self, reload: bool) -> (f32, f32) {
        if cfg!(target_os = "macos") {
            // Side by side under the traffic lights, on the search field's edges.
            let right = RAIL_W - 1. - SIDEBAR_INSET - CONTROL;
            (if reload { right } else { SIDEBAR_INSET }, SIDEBAR_TOP + 2.)
        } else {
            let top = if reload { CONTROLS_ROW } else { 0. };
            ((RAIL_W - 1. - CONTROL) / 2., 25. - 14. + top)
        }
    }

    /// The room over the sidebar's rows that its buttons take.
    pub(super) fn controls_h(&self) -> f32 {
        if self.rail() {
            SIDEBAR_TOP + CONTROLS_ROW
        } else {
            SIDEBAR_TOP
        }
    }

    /// The notices over the rail's footer, as the cards `sidebar` has there: a new version, what
    /// is new in this one, and mail coming down.
    pub(super) fn rail_notices(
        &self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> (Option<AnyElement>, Option<AnyElement>, Option<AnyElement>) {
        let dot = |color: Hsla| div().size(dp(7.)).rounded_full().bg(color);
        let ready = self.update_ready.is_some();
        let update = (self.update_ready.clone())
            .or_else(|| self.update_available.clone())
            .map(|version| {
                let (said, action) = if ready {
                    (
                        t!("sidebar-update-ready", version = &version),
                        t!("sidebar-update-restart"),
                    )
                } else {
                    (
                        t!("sidebar-update-available", version = &version),
                        t!("sidebar-update-install"),
                    )
                };
                self.rail_notice(t, "update-ready", dot(t.mint), format!("{said} · {action}"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if ready {
                            this.restart_to_update(cx)
                        } else {
                            this.install_update(cx)
                        }
                    }))
                    .into_any_element()
            });
        let updated = self.just_updated.clone().map(|version| {
            let said = t!("sidebar-just-updated", version = &version);
            let action = t!("sidebar-read-changelog");
            self.rail_notice(
                t,
                "just-updated",
                dot(t.violet),
                format!("{said} · {action}"),
            )
            .on_click(cx.listener(|this, _, _, cx| this.read_release_notes(cx)))
            .into_any_element()
        });
        let done = self.downloaded.is_some() || self.fills_just_done();
        let downloading = match self.downloading() {
            Some(d) => {
                let paused = self.fills_paused();
                let said = match (&paused, d.fraction) {
                    (Some(paused), _) => paused.to_string(),
                    (None, None) => t!("sidebar-counting").to_string(),
                    (None, Some(_)) => t!("sidebar-downloading").to_string(),
                };
                Some((said, false, paused.is_some(), d.only))
            }
            None if done => Some((t!("sidebar-downloaded").to_string(), true, false, None)),
            None => None,
        }
        .filter(|_| self.first_sync.is_none())
        .map(|(said, done, paused, only)| {
            let mark = download_icon(t, done, paused, 14.);
            self.rail_notice(t, "downloading-mail", mark, said)
                .on_click(cx.listener(move |this, _, _, cx| match only.clone() {
                    Some(account) => this.open_account_page(account, cx),
                    None => this.open_settings_on(Some(settings_window::Tab::Privacy), None, cx),
                }))
                .into_any_element()
        });
        (update, updated, downloading)
    }

    /// A notice over the rail's footer (an update, mail being downloaded): `mark` in its box,
    /// what it says in its tooltip.
    pub(super) fn rail_notice(
        &self,
        t: &Theme,
        id: &'static str,
        mark: impl IntoElement,
        said: impl Into<SharedString>,
    ) -> Stateful<Div> {
        let hover = t.selected;
        let said: SharedString = said.into();
        div()
            .id(id)
            .role(gpui::Role::Button)
            .labelled_tip(t.dark, said.clone(), "")
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .h(dp(NAV_ROW))
            .mb(dp(6.))
            .rounded(dp(10.))
            .bg(t.hover)
            .border_1()
            .border_color(t.border)
            .cursor_pointer()
            .hover(move |s| s.bg(hover))
            // Said as it comes and as it changes, as the notice's words are.
            .child(
                div()
                    .id((id, 1usize))
                    .role(gpui::Role::Status)
                    .aria_label(said)
                    .aria_live(gpui::Live::Polite)
                    .child(mark),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_edge_dragged_in_shrinks_to_icons_and_out_brings_the_names_back() {
        // Narrower and narrower, down to its narrowest, where it waits.
        assert_eq!(dragged(false, 300.), Drag::Size(300.));
        assert_eq!(dragged(false, SIDEBAR_MIN - 10.), Drag::Size(SIDEBAR_MIN));
        // Then the icons, which stay until it is dragged well out again.
        assert_eq!(dragged(false, SHRINKS_AT - 1.), Drag::Shrink);
        assert_eq!(dragged(true, SHRINKS_AT + 1.), Drag::Stay);
        assert_eq!(dragged(true, OPENS_AT + 1.), Drag::Open(SIDEBAR_MIN));
        assert_eq!(dragged(true, 300.), Drag::Open(300.));
        assert_eq!(dragged(true, 9000.), Drag::Open(SIDEBAR_MAX));
    }

    #[test]
    fn a_hand_resting_between_icons_and_names_switches_once() {
        for to in SHRINKS_AT as i32..=OPENS_AT as i32 {
            assert_eq!(dragged(true, to as f32), Drag::Stay, "{to}");
            assert_ne!(dragged(false, to as f32), Drag::Shrink, "{to}");
        }
    }

    #[test]
    fn a_long_count_is_cut_to_the_room_beside_an_icon() {
        assert_eq!(short_count("7"), "7");
        assert_eq!(short_count("99"), "99");
        assert_eq!(short_count("1204"), "99+");
        // Already short ("50+"), or not a number.
        assert_eq!(short_count("50+"), "50+");
    }

    #[test]
    fn rows_with_the_same_icon_are_told_apart_by_their_first_letter() {
        assert_eq!(initial("folder", "work").as_deref(), Some("W"));
        assert_eq!(initial("tag", " élan").as_deref(), Some("É"));
        assert_eq!(initial("tag", "👩‍💻 Code").as_deref(), Some("👩‍💻"));
        assert_eq!(initial("folder", ""), None);
        assert_eq!(initial("inbox", "Inbox"), None);
    }
}

#[cfg(test)]
#[path = "sidebar_rail_tests.rs"]
mod window_tests;
