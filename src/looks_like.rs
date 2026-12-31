//! Nimbra laid out like another mail app (Settings › Appearance › Looks like): the
//! reading pane, the list, the toolbar and the mailboxes' names set together to what that
//! app has. Each stays a setting of its own, to change after, and nothing of
//! Nimbra's is taken away.

use gpui::Context;
use nimbra_core::settings::ThemeColors;

use super::Nimbra;
use crate::list_look::{Density, ListLook, MailboxNames, Separation};
use crate::shortcuts::Preset;

/// The settings an app's layout is made of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Layout {
    /// Below the list, and no split (`ListLook`).
    pane: (bool, bool),
    density: Density,
    separation: Separation,
    two_line_preview: bool,
    worded_buttons: bool,
    column_titles: bool,
    checkboxes: bool,
    names: MailboxNames,
    conversations: bool,
    newest_first: bool,
    subject_own_line: bool,
    compose_in_window: bool,
}

impl Layout {
    pub(super) fn of(app: Preset) -> Layout {
        let nimbra = Layout {
            pane: (false, false),
            density: Density::Default,
            separation: Separation::None,
            two_line_preview: false,
            worded_buttons: false,
            column_titles: false,
            checkboxes: false,
            names: MailboxNames::Nimbra,
            conversations: true,
            newest_first: false,
            subject_own_line: true,
            compose_in_window: false,
        };
        match app {
            Preset::Nimbra => nimbra,
            // One line for each conversation, across the window, with its checkbox.
            Preset::Gmail => Layout {
                pane: (false, true),
                density: Density::Compact,
                separation: Separation::Lines,
                checkboxes: true,
                compose_in_window: true,
                ..nimbra
            },
            Preset::AppleMail => Layout {
                separation: Separation::Lines,
                two_line_preview: true,
                names: MailboxNames::AppleMail,
                compose_in_window: true,
                ..nimbra
            },
            // A table of emails, one by one, over the one being read.
            Preset::Outlook => Layout {
                pane: (true, false),
                density: Density::Compact,
                separation: Separation::Lines,
                worded_buttons: true,
                column_titles: true,
                names: MailboxNames::Outlook,
                conversations: false,
                newest_first: true,
                ..nimbra
            },
        }
    }

    pub(super) fn now(n: &Nimbra) -> Layout {
        Layout {
            pane: (n.look.below, n.look.no_split),
            density: n.look.density,
            separation: n.look.separation,
            two_line_preview: n.look.two_line_preview,
            worded_buttons: n.look.worded_buttons,
            column_titles: n.look.column_titles,
            checkboxes: n.look.checkboxes,
            names: n.look.names,
            conversations: n.settings.conversations,
            newest_first: n.settings.newest_first,
            subject_own_line: n.settings.subject_own_line,
            compose_in_window: n.settings.compose_in_window,
        }
    }

    /// `look` with the list's part of this layout; the rest of it stays as it was.
    pub(super) fn look(self, look: ListLook) -> ListLook {
        ListLook {
            below: self.pane.0,
            no_split: self.pane.1,
            density: self.density,
            separation: self.separation,
            two_line_preview: self.two_line_preview,
            worded_buttons: self.worded_buttons,
            column_titles: self.column_titles,
            checkboxes: self.checkboxes,
            names: self.names,
            ..look
        }
    }

    /// How many of its settings are not `other`'s.
    fn differences(self, other: Layout) -> usize {
        [
            self.pane != other.pane,
            self.density != other.density,
            self.separation != other.separation,
            self.two_line_preview != other.two_line_preview,
            self.worded_buttons != other.worded_buttons,
            self.column_titles != other.column_titles,
            self.checkboxes != other.checkboxes,
            self.names != other.names,
            self.conversations != other.conversations,
            self.newest_first != other.newest_first,
            self.subject_own_line != other.subject_own_line,
            self.compose_in_window != other.compose_in_window,
        ]
        .into_iter()
        .filter(|differs| *differs)
        .count()
    }

    /// The app this is closest to, and how many settings were changed from its.
    pub(super) fn nearest(self) -> (Preset, usize) {
        Preset::offered()
            .iter()
            .map(|app| (*app, self.differences(Layout::of(*app))))
            .min_by_key(|(_, changed)| *changed)
            .unwrap_or((Preset::Nimbra, 0))
    }
}

/// The colours that go with an app's layout: a blue in place of Nimbra's violet.
fn colors(app: Preset) -> ThemeColors {
    match app {
        Preset::Nimbra => ThemeColors::Nimbra,
        Preset::Gmail | Preset::AppleMail | Preset::Outlook => ThemeColors::One,
    }
}

impl Nimbra {
    /// Lays the app out like `app`. The colours follow unless others were chosen.
    pub(super) fn look_like(&mut self, app: Preset, cx: &mut Context<Self>) {
        let (was, _) = Layout::now(self).nearest();
        let layout = Layout::of(app);
        if self.settings.theme_colors == colors(was) {
            self.set_theme_colors(colors(app), cx);
        }
        self.settings.newest_first = layout.newest_first;
        self.settings.subject_own_line = layout.subject_own_line;
        self.settings.compose_in_window = layout.compose_in_window;
        self.set_look(layout.look(self.look), cx);
        // Lists the mailbox again when it changes.
        self.set_conversations(layout.conversations, cx);
        self.save_settings(cx);
    }
}
