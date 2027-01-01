//! Picking a kind of star (`star_kinds`): the menu of those in use, from a right-click on
//! the toolbar's star or beside a row's menu, and the chips over Starred that list one kind.

use super::menus::Menu;
use super::*;
use crate::star_kinds::{self, StarKind};

/// An item of the menu: its icon, its words and its colour.
type StarItem = (&'static str, SharedString, Hsla);

/// How many stars the menu has in a row, and each one's side.
pub(super) const PER_ROW: usize = 6;
const SIDE: f32 = 30.;
const GAP: f32 = 2.;
const PAD: f32 = 4.;

/// The stars' width in the menu, and their height for `count` of them.
pub(super) const GRID_W: f32 = PER_ROW as f32 * SIDE + (PER_ROW - 1) as f32 * GAP + 2. * PAD;
pub(super) fn grid_height(count: usize) -> f32 {
    let rows = count.div_ceil(PER_ROW) as f32;
    rows * SIDE + (rows - 1.) * GAP + 2. * PAD
}

/// Where an arrow key goes from `at` among `stars` stars in rows, then the menu's other
/// items, up to `total`. None where ← leaves the menu.
fn stepped(at: Option<usize>, key: &str, stars: usize, total: usize) -> Option<usize> {
    let Some(at) = at else {
        return match key {
            "left" => None,
            "up" => Some(total - 1),
            _ => Some(0),
        };
    };
    let last = stars - 1;
    match key {
        "left" if at >= stars => None,
        "left" => at.checked_sub(1),
        "right" if at >= last => Some(0),
        "right" => Some(at + 1),
        // Into the items under the stars, and round.
        "down" if at >= stars => Some((at + 1) % total),
        "down" if at + PER_ROW <= last => Some(at + PER_ROW),
        "down" if at / PER_ROW < last / PER_ROW => Some(last),
        "down" => Some(if total > stars { stars } else { at % PER_ROW }),
        _ if at == 0 && total == stars => Some(last),
        _ if at >= PER_ROW => Some(at - if at >= stars { 1 } else { PER_ROW }),
        _ if at >= stars => Some(at - 1),
        _ => Some(total - 1),
    }
}

impl MenuPopup {
    /// An arrow key in the menu of stars: whether it was one.
    pub(super) fn step_star(
        &mut self,
        key: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some((stars, _)) = self.stars else {
            return false;
        };
        if !matches!(key, "left" | "right" | "up" | "down") {
            return false;
        }
        match stepped(self.active, key, stars, self.items.len()) {
            Some(next) => {
                crate::ui::set_keyboard_focus(true);
                self.active = Some(next);
                cx.notify();
            }
            None if self.sub => self.dismiss(window, cx),
            None => {}
        }
        true
    }

    /// The stars in use, in rows: only their icons, each named when it is pointed at, and
    /// the one the conversation has lit.
    pub(super) fn star_grid(
        &self,
        stars: usize,
        now: Option<usize>,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        div()
            .flex()
            .flex_none()
            .flex_wrap()
            .gap(dp(GAP))
            .p(dp(PAD))
            .children((0..stars).map(|index| {
                let (glyph, name, color) = &self.items[index];
                let (active, on) = (self.active == Some(index), now == Some(index));
                div()
                    .id(("menu-item", index))
                    .debug_selector(move || format!("menu-star-{index}"))
                    .role(gpui::Role::MenuItemRadio)
                    .aria_label(name.clone())
                    .aria_toggled(if on {
                        gpui::Toggled::True
                    } else {
                        gpui::Toggled::False
                    })
                    .aria_position_in_set(index + 1)
                    .aria_size_of_set(self.items.len())
                    .when(active, |d| d.aria_active_descendant())
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(dp(SIDE))
                    .rounded(dp(8.))
                    .cursor_pointer()
                    .press(t)
                    .when(on, |d| d.bg(t.selected))
                    .when(active, |d| d.bg(t.hover))
                    .when(active && crate::ui::keyboard_focus(), |d| {
                        d.relative().child(crate::ui::focus_edge(t, 8.))
                    })
                    .child(icon(glyph, 16., *color))
                    .tooltip(tip(t.dark, name.clone(), ""))
                    .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                        this.hover_row(index, *hovered, cx)
                    }))
                    .on_click(
                        cx.listener(move |this, _, window, cx| this.choose(index, window, cx)),
                    )
            }))
            .into_any_element()
    }
}

impl Nimbra {
    /// A toolbar's star, with its word when `worded`: its icon, in its colour where there
    /// are several to tell apart.
    pub(super) fn star_button(&self, t: &Theme, now: Option<StarKind>, worded: bool) -> Div {
        let name = now.map_or(crate::flags::icon("star"), StarKind::icon);
        let color = now
            .filter(|kind| *kind != StarKind::Yellow || self.look.stars.several())
            .map_or(t.text2, |kind| kind.color(t));
        if worded {
            crate::app::reading::action_button_in(t, name, color, &t!("reading-star"), true)
        } else {
            crate::ui::icon_button_in(name, color, t)
        }
    }

    /// What a screen reader says of a conversation's star: that it has one, and which when
    /// it is not the plain yellow one.
    pub(super) fn star_said(&self, mail: &Mail) -> Vec<SharedString> {
        let Some(kind) = self.star_kind(mail) else {
            return Vec::new();
        };
        let which = (kind != StarKind::Yellow).then(|| kind.name());
        std::iter::once(t!("list-row-starred-a11y"))
            .chain(which)
            .collect()
    }

    /// The words of a toolbar's star, which say that a right-click has the others.
    pub(super) fn star_words(&self, starred: bool) -> SharedString {
        match (self.look.stars.several(), starred) {
            (false, false) => t!("reading-star"),
            (false, true) => t!("reading-remove-star"),
            (true, false) => t!("stars-star-tip"),
            (true, true) => t!("stars-remove-tip"),
        }
    }

    /// The menu of the stars in use on a right-click on `button`, when there are several.
    pub(super) fn with_star_menu(
        &self,
        button: Stateful<Div>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        if !self.look.stars.several() {
            return button;
        }
        button
            .when(self.menu == Some(Menu::Stars), |d| {
                d.bg(self.theme().selected)
            })
            .relative()
            .child(menus::anchor_for(&self.menu_anchors, Menu::Stars))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|this, _, window, cx| {
                    cx.stop_propagation();
                    this.toggle_menu(Menu::Stars, window, cx)
                }),
            )
    }

    /// The items of the menu of stars, for `rows`: those in use, then Remove star when they
    /// have one. With how many stars there are, and which one `rows` have.
    pub(super) fn star_items(
        &self,
        rows: &[usize],
        t: &Theme,
    ) -> (Vec<StarItem>, (usize, Option<usize>)) {
        let now = self.star_of(rows);
        let kinds = self.look.stars.list();
        let any = rows.iter().any(|&i| self.mails[i].starred);
        let items = kinds
            .iter()
            .map(|kind| (kind.icon(), kind.name(), kind.color(t)))
            .chain(any.then(|| {
                (
                    crate::flags::icon("star-minus"),
                    t!("actions-menu-unstar"),
                    t.text2,
                )
            }))
            .collect();
        let at = now.and_then(|now| kinds.iter().position(|kind| *kind == now));
        (items, (kinds.len(), at))
    }

    /// Item `index` of the menu of stars (`star_items`), for the conversations it was
    /// opened on.
    pub(super) fn pick_star(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(meant) = self.menu_for.clone() else {
            return;
        };
        let rows: Vec<usize> = meant
            .threads
            .iter()
            .filter_map(|(key, account)| self.row_of(key, account))
            .filter(|&row| !self.done[row])
            .collect();
        if rows.is_empty() {
            return self.list_changed(cx);
        }
        // A click right after is no longer one more of the last ones.
        self.star_clicked = None;
        let kind = self.look.stars.list().get(index).copied();
        self.star_rows(&rows, kind, cx);
    }

    /// Whether a search for stars surely finds this conversation.
    pub(super) fn star_found(&self, mail: &Mail, asks: &star_kinds::Asks) -> bool {
        asks.rest(
            self.account_of(mail),
            message_window::key(mail),
            mail.starred,
        )
        .is_some_and(|rest| finder::sample_found(mail, rest))
    }

    /// Whether Starred's chips hide this conversation. The one whose star was clicked last
    /// stays, so that a click right after is still on it.
    pub(super) fn star_filtered(&self, mail: &Mail) -> bool {
        let Some(only) = self.star_filter else {
            return false;
        };
        let clicked = || {
            let key = self.thread_key(mail);
            (self.star_clicked.as_ref()).is_some_and(|(keys, _)| keys.contains(&key))
        };
        self.mailbox.base() == View::Starred && self.star_kind(mail) != Some(only) && !clicked()
    }

    /// The kinds of star Starred's mail has, in their usual order: that listed, and that
    /// further down (`look_for_stars`).
    fn stars_listed(&self) -> Vec<StarKind> {
        let mut there: HashSet<StarKind> = (0..self.mails.len())
            .filter(|&i| !self.done[i])
            .filter_map(|i| self.star_kind(&self.mails[i]))
            .collect();
        if self.more().is_some() {
            let every = self.mailbox.is_every();
            let accounts = self.stars_there.iter();
            there.extend(
                accounts
                    .filter(|(id, _)| match every {
                        true => self.settings.space_accounts().any(|a| a.id == **id),
                        false => **id == self.account_id,
                    })
                    .flat_map(|(_, kinds)| kinds),
            );
        }
        let all = StarKind::ALL.into_iter();
        all.filter(|kind| there.contains(kind)).collect()
    }

    /// Over Starred: All, and a chip for each kind of star its mail has. None when it is all
    /// of one kind.
    pub(super) fn star_chips(&self, t: &Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.mailbox.base() != View::Starred || self.in_files() {
            return None;
        }
        let kinds = self.stars_listed();
        if kinds.len() < 2 {
            return None;
        }
        let chip = |kind: Option<StarKind>| {
            let on = self.star_filter == kind;
            let label = kind.map_or_else(|| t!("list-filter-all"), StarKind::name);
            let hover = t.hover;
            div()
                .id(("star-chip", kind.map_or(0, |k| k as usize + 1)))
                .debug_selector(move || format!("star-chip-{kind:?}"))
                .role(gpui::Role::Tab)
                .aria_label(label.clone())
                .aria_selected(on)
                .flex()
                .flex_none()
                .items_center()
                .gap(dp(5.))
                .h(dp(26.))
                .px(dp(9.))
                .rounded(dp(13.))
                .bg(if on { t.selected } else { t.hover })
                .when(!on, |d| {
                    d.hover(move |s| s.bg(hover.opacity(1.6 * hover.a)))
                })
                .text_size(dp(12.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(if on { t.text } else { t.text2 })
                .cursor_pointer()
                .children(kind.map(|kind| icon(kind.icon(), 13., kind.color(t))))
                .child(label)
                .on_click(cx.listener(move |this, _, _, cx| this.filter_stars(kind, cx)))
        };
        Some(
            div()
                .id("star-chips")
                .role(gpui::Role::TabList)
                .flex()
                .flex_none()
                .flex_wrap()
                .gap(dp(6.))
                .pl(dp(LIST_LEFT))
                .pr(dp(LIST_RIGHT))
                .pt(dp(10.))
                .child(chip(None))
                .children(kinds.into_iter().map(|kind| chip(Some(kind))))
                .into_any_element(),
        )
    }

    /// Lists only the starred mail of one kind, or all of it. The one picked again: all.
    fn filter_stars(&mut self, kind: Option<StarKind>, cx: &mut Context<Self>) {
        self.star_filter = kind.filter(|_| self.star_filter != kind);
        self.star_clicked = None;
        self.picked.clear();
        self.pick_end = None;
        self.list_scroll.set_offset(gpui::point(px(0.), px(0.)));
        self.keep_star_filter(cx);
        cx.notify();
    }

    /// Before each frame: a kind that Starred has none of any more is not listed alone, and
    /// what is open is one of those listed.
    pub(super) fn keep_star_filter(&mut self, cx: &mut Context<Self>) {
        let Some(only) = self.star_filter else {
            return;
        };
        if self.mailbox.base() != View::Starred {
            self.star_filter = None;
            return;
        }
        let kinds = self.stars_listed();
        if self.status == Status::Ready && (kinds.len() < 2 || !kinds.contains(&only)) {
            self.star_filter = None;
            return;
        }
        if !self.visible().contains(&self.selected) && !self.own_rows().is_empty() {
            self.select_first();
            self.load_selected(cx);
        }
    }

    /// A kind picked, or searched for, with none of it listed yet: it is further down, so
    /// pages are loaded until one comes.
    pub(super) fn seeking_star(&self) -> bool {
        let sought = match self.mailbox.base() {
            View::Starred => self.star_filter.is_some(),
            View::Search => star_kinds::Asks::of(&self.query).is_some(),
            _ => false,
        };
        sought
            && !self.is_demo()
            && self.status == Status::Ready
            && self.more().is_some()
            && !self.any_visible()
    }

    /// Starred is shown: each of its accounts is asked which of its conversations with a
    /// kind of star are still starred (`star_kinds::tidy`).
    pub(super) fn look_for_stars(&mut self, cx: &mut Context<Self>) {
        if self.is_demo() || self.mailbox.base() != View::Starred {
            return;
        }
        let accounts: Vec<String> = match self.mailbox.is_every() {
            true => (self.settings.space_accounts())
                .map(|a| a.id.clone())
                .collect(),
            false => vec![self.account_id.clone()],
        };
        for account in accounts {
            let Some(client) = self.client_for(Some(&account)) else {
                continue;
            };
            // What waits offline, told apart only for the account shown.
            let shown = account == self.account_id;
            if !shown && self.away_changes() > 0 {
                continue;
            }
            let waiting: HashSet<String> = (self.outbox.changes.iter())
                .filter(|_| shown)
                .map(|(id, _)| mail::thread_of_row(id).to_string())
                .collect();
            let of = account.clone();
            cx.spawn(async move |this, cx| {
                let there = cx
                    .background_spawn(async move { star_kinds::tidy(&*client, &of, &waiting) })
                    .await;
                this.update(cx, |this, cx| {
                    this.stars_there.insert(account, there);
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arrows_go_through_the_stars_in_their_rows_and_what_is_under_them() {
        // Twelve stars, then Remove star.
        let step = |at, key| stepped(at, key, 12, 13);
        assert_eq!(step(None, "down"), Some(0));
        assert_eq!(step(None, "up"), Some(12));
        assert_eq!(step(Some(0), "right"), Some(1));
        assert_eq!(step(Some(11), "right"), Some(0));
        assert_eq!(step(Some(0), "left"), None);
        assert_eq!(step(Some(2), "down"), Some(8));
        assert_eq!(step(Some(8), "down"), Some(12));
        assert_eq!(step(Some(12), "down"), Some(0));
        assert_eq!(step(Some(12), "up"), Some(11));
        assert_eq!(step(Some(8), "up"), Some(2));
        assert_eq!(step(Some(2), "up"), Some(12));
        // Eight: the second row is short.
        assert_eq!(stepped(Some(5), "down", 8, 8), Some(7));
        assert_eq!(stepped(Some(7), "down", 8, 8), Some(1));
        // Four, then Remove star.
        assert_eq!(stepped(Some(3), "down", 4, 5), Some(4));
        assert_eq!(stepped(Some(4), "up", 4, 5), Some(3));
        assert_eq!(stepped(Some(3), "up", 4, 5), Some(4));
        assert_eq!(stepped(Some(4), "left", 4, 5), None);
    }

    #[test]
    fn the_menu_has_room_for_every_row_of_stars() {
        assert_eq!(grid_height(6), 38.);
        assert_eq!(grid_height(7), 70.);
        assert_eq!(grid_height(12), 70.);
    }
}
