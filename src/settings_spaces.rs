//! Settings › Spaces: what Spaces are, a card for each Space in the switcher's order (its
//! chip, name and accounts; dragged by its header to reorder, accounts dragged between
//! cards), New Space, and a page for editing one (name, icon, colour, muting). Each
//! account's own page has the Space it is in too.

use super::super::spaces::{DraggedSpace, space_chip};
use super::*;

/// An account being dragged onto another Space's card.
#[derive(Clone)]
pub(super) struct DraggedSpaceAccount {
    id: String,
    look: crate::glide::Look,
    dark: bool,
}

impl crate::glide::Card for DraggedSpaceAccount {
    fn card(
        &self,
        pose: crate::glide::Pose,
        _: gpui::Point<gpui::Pixels>,
        size: Option<gpui::Size<gpui::Pixels>>,
    ) -> AnyElement {
        lifted_row(&self.look, size, pose.lift, self.dark)
    }

    fn scales(&self) -> bool {
        false
    }
}

/// The list the Space cards reorder in, and the one their accounts are dragged out of
/// (between cards: it doesn't slide, `glide::held`).
pub(super) const CARDS: &str = "settings-spaces";
pub(super) const ACCOUNTS: &str = "settings-space-accounts";

/// The line between a card's rows.
const LINE: f32 = 1.;

/// How long a card takes to open the place an account will land in, or to close the one it
/// left.
const SLOT_TIME: std::time::Duration = std::time::Duration::from_millis(180);

/// An account's row while it is dragged between Space cards: where it is going.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Hole {
    /// Its place open, empty, as it was picked up (and flying back).
    Open,
    /// Over another card: its place closes.
    Closing,
    /// Off that card again: it opens back.
    Opening,
}

/// What the hole an account leaves does next, from what it did (`None`: not dragged) and
/// whether it is over another Space's card now.
pub(super) fn next_hole(was: Option<Hole>, elsewhere: bool) -> Hole {
    match (was, elsewhere) {
        (_, true) => Hole::Closing,
        (Some(Hole::Closing | Hole::Opening), false) => Hole::Opening,
        (_, false) => Hole::Open,
    }
}

/// The place an account dragged over a card would land in: its row's height (with its
/// line), opened from
/// `from` (the empty card's line) over `SLOT_TIME`. Where it is (its top left) is kept for
/// the drop (`glide::land_at`).
fn drop_slot(t: &Theme, space: &str, from: f32, height: f32) -> AnyElement {
    use gpui::{Animation, AnimationExt as _};
    let key = crate::glide::key_of(space) as usize;
    let at = gpui::canvas(
        |bounds, _, _| SLOT_AT.with(|s| s.set(Some(bounds.origin))),
        |_, _, _, _| {},
    )
    .absolute()
    .size_full();
    // With the line above it, as the row it stands for has (`divided`).
    let line = div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .h(px(1.))
        .bg(t.border);
    let slot = div()
        .relative()
        .flex_none()
        .overflow_hidden()
        .bg(t.selected)
        .debug_selector(|| "space-drop-slot".into())
        .child(at)
        .child(line);
    if crate::system::reduces_motion() {
        return slot.h(px(height)).into_any_element();
    }
    slot.with_animation(
        ("space-drop-slot", key),
        Animation::new(SLOT_TIME).with_easing(super::super::sidebar::panel_ease),
        move |slot, delta| slot.h(px(from + (height - from) * delta)),
    )
    .into_any_element()
}

/// A place closing, `height` tall: one an account was dragged off (its card's slot), or the
/// one it left in its own card (`Hole::Closing`).
fn closing(id: (&'static str, usize), height: f32, row: Option<AnyElement>) -> AnyElement {
    use gpui::{Animation, AnimationExt as _};
    let d = div().flex_none().overflow_hidden().children(row);
    if crate::system::reduces_motion() {
        return d.h(px(0.)).into_any_element();
    }
    d.with_animation(
        id,
        Animation::new(SLOT_TIME).with_easing(super::super::sidebar::panel_ease),
        move |d, delta| d.h(px(height * (1. - delta))),
    )
    .into_any_element()
}

thread_local! {
    /// Where the open drop slot is (`drop_slot`).
    static SLOT_AT: std::cell::Cell<Option<gpui::Point<gpui::Pixels>>> =
        const { std::cell::Cell::new(None) };
    /// The slot last open (its card, and when it was left): it closes there.
    static LEFT_SLOT: std::cell::RefCell<Option<(String, std::time::Instant)>> =
        const { std::cell::RefCell::new(None) };
    /// The hole each dragged account leaves in its card (`Hole`).
    static HOLES: std::cell::RefCell<std::collections::HashMap<u64, Hole>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
}

/// The hole the account `key` leaves while it is dragged (`Hole`).
#[cfg(test)]
pub(super) fn hole_of(key: u64) -> Option<Hole> {
    HOLES.with(|holes| holes.borrow().get(&key).copied())
}

/// The look of an account's row in a Space card: grip, picture, address and provider.
fn account_face(
    dark: bool,
    account: &crate::settings::AccountRef,
    photo: Option<&Arc<gpui::Image>>,
) -> impl Fn() -> Div + Clone + 'static {
    let (_, provider) = provider_of(account);
    let (email, name, photo) = (
        account.email.clone(),
        account.shown_name().to_string(),
        photo.cloned(),
    );
    move || {
        let t = Theme::of(dark);
        let initial = super::super::spaces::space_letter(&email);
        div()
            .flex()
            .items_center()
            .gap(dp(12.))
            .pl(dp(12.))
            .pr(dp(18.))
            .py(dp(10.))
            .child(grip(&t))
            .child(div().w(dp(8.)))
            .child(match &photo {
                Some(photo) => me_avatar(Some(photo), &initial, 24.),
                None => avatar(crate::data::tone_for(&email), &initial, 24.).into_any_element(),
            })
            .child(
                div()
                    .flex_1()
                    .min_w(dp(0.))
                    .flex()
                    .flex_col()
                    .child(div().truncate().text_color(t.text).child(name.clone()))
                    .child(meta(provider.clone(), t.text2)),
            )
    }
}

/// A Space card with no accounts: where to drag them.
fn empty_line(t: &Theme) -> Div {
    div()
        .py(dp(15.))
        .pl(dp(68.))
        .pr(dp(15.))
        .child(meta(t!("settings-spaces-empty"), t.text3))
}

impl SettingsWindow {
    pub(super) fn spaces(&mut self, t: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        // Asked for at launch (the `settings-space` screenshot): Edit Space on that Space.
        if let Some(id) = self.owner.read(cx).settings_space.clone() {
            let owner = self.owner.clone();
            cx.defer(move |cx| owner.update(cx, |n, _| n.settings_space = None));
            self.open_space_sheet_here(Some(id), cx);
        }
        // A drag that ended (dropped, let go elsewhere, Esc) is over every card.
        if !cx.has_active_drag() {
            self.space_drop = None;
        }
        let spaces = self.owner.read(cx).settings.spaces.clone();
        let (first, last) = (
            super::super::spaces::space_key_label(0),
            super::super::spaces::space_key_label(8),
        );
        let mut out = vec![
            meta(
                t!("settings-spaces-intro", first = first, last = last),
                t.text2,
            )
            .into_any_element(),
        ];
        if spaces.len() >= 2 {
            for (i, space) in spaces.iter().enumerate() {
                out.push(self.space_card(t, i, space, cx));
            }
        }
        let new_space = button(t, ButtonKind::Secondary, &t!("spaces-new"), None)
            .id("space-new")
            .stop(self.stops.get("space-new", cx), t)
            .on_click(cx.listener(|this, _, _, cx| this.open_space_sheet_here(None, cx)));
        out.push(div().flex().child(new_space).into_any_element());
        out.push(meta(t!("settings-spaces-note"), t.text2).into_any_element());
        out
    }

    /// A Space's card: its header (grip, chip, name and how many accounts, Edit and ×),
    /// then its accounts, or where to drag them. Dragged (anywhere but an account), it
    /// lifts whole and the cards between slide aside, as Settings › Accounts' rows do; an
    /// account dragged onto another card opens its place there and closes it here.
    fn space_card(
        &mut self,
        t: &Theme,
        i: usize,
        space: &crate::settings::Space,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let n = self.owner.read(cx);
        let accounts: Vec<crate::settings::AccountRef> = n
            .settings
            .accounts
            .iter()
            .filter(|a| n.settings.space_of(&a.id) == space.id)
            .cloned()
            .collect();
        let photos = n.photos.clone();
        let muted = n.settings.muted_spaces.contains(&space.id);
        let mut detail = t!("settings-spaces-count", n = accounts.len()).to_string();
        if muted {
            detail = format!("{detail} · {}", t!("settings-spaces-muted"));
        }
        let header_look = {
            let (space, detail, dark) = (space.clone(), detail.clone(), t.dark);
            move || {
                let t = Theme::of(dark);
                div()
                    .flex()
                    .items_center()
                    .gap(dp(12.))
                    .pl(dp(12.))
                    .pr(dp(18.))
                    .py(dp(14.))
                    .child(grip(&t))
                    .child(space_chip(&t, &space, 32., 16., 9.))
                    .child(
                        div()
                            .flex_1()
                            .min_w(dp(0.))
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(t.text)
                                    .truncate()
                                    .child(space.name.clone()),
                            )
                            .child(meta(detail.clone(), t.text2)),
                    )
            }
        };
        // The header's buttons: drawn again, still, in the card's look.
        let buttons = |t: &Theme, edit: Option<Stateful<Div>>, delete: Option<Stateful<Div>>| {
            let still = |name: &str| crate::ui::icon_button(t, name).id(name.to_string());
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(dp(4.))
                .pr(dp(14.))
                .child(edit.unwrap_or_else(|| still("pencil")))
                .child(delete.unwrap_or_else(|| still("x")))
        };
        let edit = {
            let id = space.id.clone();
            let stop = ("space-edit", i);
            crate::ui::icon_button(t, "pencil")
                .id(stop)
                .stop(self.stops.get(stop, cx), t)
                .role(gpui::Role::Button)
                .aria_label(t!("spaces-edit-title"))
                .tooltip(tip(t.dark, t!("spaces-edit-title"), ""))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.open_space_sheet_here(Some(id.clone()), cx)
                }))
        };
        let delete = {
            let id = space.id.clone();
            let stop = ("space-delete", i);
            crate::ui::icon_button(t, "x")
                .id(stop)
                .stop(self.stops.get(stop, cx), t)
                .role(gpui::Role::Button)
                .aria_label(t!("spaces-menu-delete"))
                .tooltip(tip(t.dark, t!("spaces-menu-delete"), ""))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.confirm_space_delete = Some(id.clone());
                    cx.notify();
                }))
        };
        // The whole card as it shows, for its card while it is dragged (`glide::lifted`).
        let faces: Vec<_> = accounts
            .iter()
            .map(|a| account_face(t.dark, a, photos.get(&a.id)))
            .collect();
        let look: crate::glide::Look = {
            let (header_look, dark) = (header_look.clone(), t.dark);
            std::rc::Rc::new(move || {
                let t = Theme::of(dark);
                let header = div()
                    .flex()
                    .items_center()
                    .child(div().flex_1().min_w(dp(0.)).child(header_look()))
                    .child(buttons(&t, None, None));
                let mut rows = vec![header.into_any_element()];
                if faces.is_empty() {
                    rows.push(empty_line(&t).into_any_element());
                }
                rows.extend(faces.iter().map(|face| face().into_any_element()));
                let card = div()
                    .font_family(crate::theme::SANS)
                    .text_size(dp(13.))
                    .line_height(dp(18.))
                    .text_color(t.text)
                    .child(group(&t, None, rows));
                card.into_any_element()
            })
        };
        let dragged = DraggedSpace {
            id: space.id.clone(),
            look,
            dark: t.dark,
            radius: 14.,
        };
        let key = crate::glide::key_of(&space.id);
        let header = div()
            .id(("space-header", i))
            .flex()
            .items_center()
            .child(div().flex_1().min_w(dp(0.)).child(header_look()))
            .child(buttons(t, Some(edit), Some(delete)));
        let mut rows = vec![header.into_any_element()];
        // An account of another Space dragged over this card: the place it lands in, in
        // its place among this card's (accounts keep their own order), as tall as its row.
        let incoming = self
            .space_drop
            .as_ref()
            .filter(|(to, account)| *to == space.id && !accounts.iter().any(|a| &a.id == account))
            .map(|(_, account)| account.clone());
        let row_h = |account: &str| {
            crate::glide::size_of(ACCOUNTS, crate::glide::key_of(account))
                .map_or(56., |s| f32::from(s.height))
        };
        let empty_h = crate::glide::size_of(ACCOUNTS, crate::glide::key_of(&space.id))
            .map_or(46., |s| f32::from(s.height));
        let slot_at = incoming.as_ref().map(|account| {
            let n = self.owner.read(cx);
            let place = |id: &str| n.settings.accounts.iter().position(|a| a.id == id);
            let mine = place(account);
            accounts.iter().filter(|a| place(&a.id) < mine).count()
        });
        // The slot this card had, the pointer gone off it: it closes.
        let left = slot_at.is_none()
            && LEFT_SLOT.with(|l| {
                l.borrow()
                    .as_ref()
                    .is_some_and(|(card, at)| *card == space.id && at.elapsed() < SLOT_TIME)
            });
        let dragging = self.space_drop.as_ref().map(|(_, account)| account.clone());
        let slot = |from: f32| {
            let h = incoming.as_deref().map_or(56., row_h);
            drop_slot(t, &space.id, from, h + LINE)
        };
        if accounts.is_empty() {
            match slot_at {
                // Its "Drag accounts here." gives way to the slot, which grows from it.
                Some(_) => rows.push(slot(empty_h + LINE)),
                None => rows.push(
                    divided(
                        t,
                        true,
                        div()
                            .relative()
                            .child(crate::glide::measure(ACCOUNTS, key))
                            .child(empty_line(t)),
                    )
                    .into_any_element(),
                ),
            }
        }
        for (k, account) in accounts.iter().enumerate() {
            if slot_at == Some(k) {
                rows.push(slot(0.));
            }
            let face = account_face(t.dark, account, photos.get(&account.id));
            let elsewhere = dragging.as_deref() == Some(account.id.as_str())
                && self
                    .space_drop
                    .as_ref()
                    .is_some_and(|(to, _)| !to.is_empty() && *to != space.id);
            rows.push(self.space_account_row(t, i, k, account, face, elsewhere));
        }
        if slot_at == Some(accounts.len()) && !accounts.is_empty() {
            rows.push(slot(0.));
        }
        if left {
            let h = dragging.as_deref().map_or(56., row_h);
            rows.push(closing(
                ("space-drop-slot-close", key as usize),
                h + LINE,
                None,
            ));
        }
        let violet = t.violet;
        let moved_to = space.id.clone();
        let over = space.id.clone();
        // Each row draws the line above it, so a place opening or closing brings its line
        // and takes it away (`group_divided`).
        let card = group_divided(t, None, rows);
        // Its ring as a drop target sits just outside it, there all along but clear: the
        // card moves nothing as it lights up or goes out.
        let ring = 1.5;
        let card = div()
            .id(("space-card-body", i))
            .m(dp(-ring))
            .rounded(dp(14. + ring))
            .border(dp(ring))
            .border_color(gpui::transparent_black())
            .child(card)
            // An account dropped on it joins it: its border says where.
            .drag_over::<DraggedSpaceAccount>(move |style, _, _, _| style.border_color(violet))
            .on_drag_move::<DraggedSpaceAccount>(cx.listener(
                move |this, event: &gpui::DragMoveEvent<DraggedSpaceAccount>, _, cx| {
                    let account = event.drag(cx).id.clone();
                    let here = event.bounds.contains(&event.event.position);
                    let target = (over.clone(), account);
                    if here && this.space_drop.as_ref() != Some(&target) {
                        this.space_drop = Some(target);
                        cx.notify();
                    } else if !here && this.space_drop.as_ref() == Some(&target) {
                        // Off it: its slot closes from where it was.
                        LEFT_SLOT.with(|l| {
                            *l.borrow_mut() = Some((over.clone(), std::time::Instant::now()))
                        });
                        // Still dragged: over no card, its own hole opens back.
                        this.space_drop = Some((String::new(), target.1));
                        cx.notify();
                    }
                },
            ));
        // Dragged, the cards between slide aside to open its place.
        crate::glide::slot::<DraggedSpace>(CARDS, key, card)
            .debug_selector(move || format!("space-card-{i}"))
            .on_drag(dragged, move |dragged, grab, window, cx| {
                crate::glide::start_in(CARDS, key, true, dragged, grab, window, cx)
            })
            .on_drop(cx.listener(move |this, dragged: &DraggedSpace, _, cx| {
                crate::glide::landed();
                let id = dragged.id.clone();
                this.owner.update(cx, |n, cx| n.move_space(&id, i, cx));
                cx.notify();
            }))
            .on_drop(
                cx.listener(move |this, dragged: &DraggedSpaceAccount, _, cx| {
                    // Into the place opened for it, if this card opened one; else back.
                    match SLOT_AT.with(|s| s.take()) {
                        Some(at)
                            if this
                                .space_drop
                                .as_ref()
                                .is_some_and(|(to, _)| *to == moved_to) =>
                        {
                            crate::glide::land_at(at)
                        }
                        _ => {}
                    }
                    this.space_drop = None;
                    LEFT_SLOT.with(|l| *l.borrow_mut() = None);
                    let (account, space) = (dragged.id.clone(), moved_to.clone());
                    this.owner
                        .update(cx, |n, cx| n.set_account_space(&account, &space, cx));
                    cx.notify();
                }),
            )
            .into_any_element()
    }

    /// An account in a Space's card (`account_face`). Dragged onto another Space's card,
    /// it moves there: while it is dragged its card stands in for it and its place stays
    /// open (`glide::held`), closing while it is over another card (`elsewhere`).
    fn space_account_row(
        &self,
        t: &Theme,
        i: usize,
        k: usize,
        account: &crate::settings::AccountRef,
        face: impl Fn() -> Div + Clone + 'static,
        elsewhere: bool,
    ) -> AnyElement {
        let look: crate::glide::Look = {
            let face = face.clone();
            std::rc::Rc::new(move || face().into_any_element())
        };
        let dragged = DraggedSpaceAccount {
            id: account.id.clone(),
            look,
            dark: t.dark,
        };
        let key = crate::glide::key_of(&account.id);
        let held = crate::glide::held(ACCOUNTS, key);
        let hole = HOLES.with(|holes| {
            let mut holes = holes.borrow_mut();
            if held {
                let next = next_hole(holes.get(&key).copied(), elsewhere);
                holes.insert(key, next);
                Some(next)
            } else {
                holes.remove(&key);
                None
            }
        });
        let height =
            crate::glide::size_of(ACCOUNTS, key).map_or(56., |s| f32::from(s.height)) + LINE;
        let row = div()
            .id(("space-account", i * 1000 + k))
            .debug_selector(move || format!("space-account-{i}-{k}"))
            .relative()
            // Its own height while its place closes or opens around it (`measure` keeps it).
            .flex_none()
            .child(crate::glide::measure(ACCOUNTS, key))
            .child(face())
            .when(held, |d| d.opacity(0.))
            .on_drag(dragged, move |dragged, grab, window, cx| {
                crate::glide::start_in(ACCOUNTS, key, false, dragged, grab, window, cx)
            });
        // Its line above it, closing and opening with it.
        let row = divided(t, true, row).flex_none();
        match hole {
            Some(Hole::Closing) => closing(
                ("space-account-close", key as usize),
                height,
                Some(row.into_any_element()),
            ),
            Some(Hole::Opening) => {
                use gpui::{Animation, AnimationExt as _};
                div()
                    .flex_none()
                    .overflow_hidden()
                    .child(row)
                    .with_animation(
                        ("space-account-open", key as usize),
                        Animation::new(SLOT_TIME).with_easing(super::super::sidebar::panel_ease),
                        move |d, delta| d.h(px(height * delta)),
                    )
                    .into_any_element()
            }
            _ => row.into_any_element(),
        }
    }

    /// Opens New Space (`None`) or Edit Space in this window, the name field focused.
    fn open_space_sheet_here(&mut self, editing: Option<String>, cx: &mut Context<Self>) {
        let focus = self
            .owner
            .update(cx, |n, cx| n.open_space_sheet_in(editing, true, cx));
        if let Some(focus) = focus {
            self.pending_focus = Some(focus);
        }
        cx.notify();
    }

    /// New Space or Edit Space, while it is open in this window (`space_sheet.rs`).
    pub(super) fn space_sheet_view(
        &mut self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let open = self
            .owner
            .read(cx)
            .space_sheet
            .as_ref()
            .is_some_and(|s| s.in_settings);
        open.then(|| self.owner.update(cx, |n, cx| n.space_sheet_view(t, cx)))
    }

    /// The dialog asking whether to delete a Space (its card's ×).
    pub(super) fn space_delete_dialog(
        &self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let id = self.confirm_space_delete.as_ref()?;
        let n = self.owner.read(cx);
        let name = n.settings.spaces.iter().find(|s| &s.id == id)?.name.clone();
        let first = n
            .settings
            .spaces
            .iter()
            .find(|s| &s.id != id)
            .map(|s| s.name.clone())
            .unwrap_or_default();
        let danger = div()
            .id("confirm-delete-space")
            .flex()
            .flex_none()
            .items_center()
            .px(dp(14.))
            .py(dp(6.))
            .rounded(dp(9.))
            .bg(t.rose)
            .text_color(gpui::white())
            .font_weight(FontWeight::SEMIBOLD)
            .cursor_pointer()
            .hover(|s| s.opacity(0.9))
            .child(t!("spaces-delete-confirm"))
            .on_click(cx.listener(|this, _, _, cx| this.confirm_delete_space(cx)));
        Some(
            div()
                .id("delete-space-scrim")
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .bg(t.scrim)
                .occlude()
                .track_focus(&self.dialog_focus)
                .on_action(cx.listener(|this, _: &Dismiss, _, cx| this.cancel_delete_space(cx)))
                .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                    match event.keystroke.key.as_str() {
                        "enter" if this.dialog_buttons[0].is_focused(window) => {
                            this.cancel_delete_space(cx)
                        }
                        "enter" => this.confirm_delete_space(cx),
                        _ => {}
                    }
                }))
                .on_mouse_down(
                    gpui::MouseButton::Left,
                    cx.listener(|this, _, _, cx| this.cancel_delete_space(cx)),
                )
                .child(
                    div()
                        .id("delete-space")
                        .role(gpui::Role::AlertDialog)
                        .w(dp(400.))
                        .max_w(gpui::relative(0.9))
                        .flex()
                        .flex_col()
                        .gap(dp(10.))
                        .p(dp(24.))
                        .rounded(dp(16.))
                        .bg(t.raised)
                        .border_1()
                        .border_color(t.border_strong)
                        .shadow(vec![shadow(
                            c(0x000000, if t.dark { 0.6 } else { 0.2 }),
                            24.,
                            60.,
                            -10.,
                        )])
                        .own_press()
                        .child(
                            div()
                                .text_size(dp(15.))
                                .line_height(dp(20.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(t!("spaces-delete-title", name = name)),
                        )
                        .child(
                            div()
                                .text_color(t.text2)
                                .child(t!("spaces-delete-detail", first = first)),
                        )
                        .child(
                            crate::ui::dialog_buttons(
                                None,
                                [
                                    (button(
                                        t,
                                        ButtonKind::Secondary,
                                        &t!("settings-cancel"),
                                        None,
                                    )
                                    .id("cancel-delete-space")
                                    .map(|b| self.dialog_button(b, 0, t))
                                    .press_soft()
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.cancel_delete_space(cx)),
                                    ))
                                    .into_any_element(),
                                    (self.dialog_button(danger, 1, t)).into_any_element(),
                                ],
                            )
                            .pt(dp(10.)),
                        ),
                )
                .into_any_element(),
        )
    }

    fn cancel_delete_space(&mut self, cx: &mut Context<Self>) {
        self.confirm_space_delete = None;
        self.dialog_closed();
        cx.notify();
    }

    fn confirm_delete_space(&mut self, cx: &mut Context<Self>) {
        if let Some(id) = self.confirm_space_delete.take() {
            self.owner.update(cx, |n, cx| n.delete_space(&id, cx));
        }
        self.dialog_closed();
        cx.notify();
    }

    /// An account's page: the Space it is in, a field with its chip and name that opens the
    /// list of Spaces. Only with Spaces.
    pub(super) fn account_space_row(
        &mut self,
        t: &Theme,
        account: &str,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let n = self.owner.read(cx);
        if !n.settings.spaces_on() {
            return None;
        }
        let spaces = n.settings.spaces.clone();
        let now = n.settings.space_of(account).to_string();
        let selected = spaces.iter().position(|s| s.id == now).unwrap_or(0);
        let current = spaces.get(selected)?.clone();
        let id = "account-space";
        let anchor = self
            .choice_anchors
            .borrow_mut()
            .entry(id)
            .or_default()
            .clone();
        let place = anchor.clone();
        let account = account.to_string();
        let field = div()
            .id(id)
            .stop(self.stops.get(id, cx), t)
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .gap(dp(8.))
            .w(dp(270.))
            .h(dp(34.))
            .px(dp(12.))
            .rounded(dp(9.))
            .bg(t.hover)
            .border_1()
            .border_color(t.border)
            .cursor_pointer()
            .hover(|s| s.border_color(t.border_strong))
            .child(space_chip(t, &current, 20., 14., 6.))
            .child(
                div()
                    .flex_1()
                    .min_w(dp(0.))
                    .truncate()
                    .text_color(t.text)
                    .child(current.name.clone()),
            )
            .child(icon("down", 16., t.text3))
            .child(
                gpui::canvas(
                    move |bounds, _, _| {
                        place.set((
                            from_screen(bounds.origin.x),
                            from_screen(bounds.origin.y + bounds.size.height),
                            from_screen(bounds.size.width),
                        ));
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                let ids: Vec<String> = spaces.iter().map(|s| s.id.clone()).collect();
                let account = account.clone();
                let pick: OptionPick = std::rc::Rc::new(move |this, i, cx| {
                    if let Some(space) = ids.get(i).cloned() {
                        let account = account.clone();
                        this.owner
                            .update(cx, |n, cx| n.set_account_space(&account, &space, cx));
                        cx.notify();
                    }
                });
                let options = spaces
                    .iter()
                    .enumerate()
                    .map(|(i, s)| (s.name.clone(), i == selected))
                    .collect();
                this.list_chips = spaces.clone();
                this.open_list(
                    ListPick::Option(pick),
                    Vec::new(),
                    options,
                    anchor.get(),
                    window,
                    cx,
                );
            }));
        Some(row(
            t,
            &t!("settings-account-space"),
            &t!("settings-account-space-detail"),
            field,
        ))
    }
}

/// A row's grip, named for screen readers.
fn grip(t: &Theme) -> Stateful<Div> {
    div()
        .id("grip")
        .role(gpui::Role::Image)
        .aria_label(t!("spaces-reorder"))
        .child(icon("grip", 16., t.faint))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_accounts_place_closes_over_another_card_and_opens_back_off_it() {
        // Picked up: its place stays open.
        assert_eq!(next_hole(None, false), Hole::Open);
        assert_eq!(next_hole(Some(Hole::Open), false), Hole::Open);
        // Over another Space's card: it closes, and stays closing.
        assert_eq!(next_hole(Some(Hole::Open), true), Hole::Closing);
        assert_eq!(next_hole(Some(Hole::Closing), true), Hole::Closing);
        // Off it: it opens back, and stays opening (open at the end).
        assert_eq!(next_hole(Some(Hole::Closing), false), Hole::Opening);
        assert_eq!(next_hole(Some(Hole::Opening), false), Hole::Opening);
        assert_eq!(next_hole(Some(Hole::Opening), true), Hole::Closing);
    }
}
