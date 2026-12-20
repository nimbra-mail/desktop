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
        let t = Theme::of(self.dark);
        crate::glide::lifted((self.look)(), size, 10., pose.lift, &t)
    }

    fn scales(&self) -> bool {
        false
    }
}

/// Where an account dragged over a Space's card would land: a 48 pt slot in
/// `surface/selected` that opens as the pointer comes over the card.
fn drop_slot(t: &Theme, space: &str) -> AnyElement {
    use gpui::{Animation, AnimationExt as _};
    let key = crate::glide::key_of(space) as usize;
    if crate::system::reduces_motion() {
        return div()
            .flex_none()
            .h(dp(DROP_SLOT))
            .bg(t.selected)
            .into_any_element();
    }
    div()
        .flex_none()
        .overflow_hidden()
        .bg(t.selected)
        .with_animation(
            ("space-drop-slot", key),
            Animation::new(std::time::Duration::from_millis(160))
                .with_easing(super::super::sidebar::panel_ease),
            |slot, delta| slot.h(dp(DROP_SLOT * delta)),
        )
        .into_any_element()
}

/// The slot an account dragged over a card opens.
const DROP_SLOT: f32 = 48.;

impl SettingsWindow {
    pub(super) fn spaces(&mut self, t: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        // Asked for at launch (the `settings-space` screenshot): Edit Space on that Space.
        if let Some(id) = self.owner.read(cx).settings_space.clone() {
            let owner = self.owner.clone();
            cx.defer(move |cx| owner.update(cx, |n, _| n.settings_space = None));
            self.open_space_sheet_here(Some(id), cx);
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
    /// then its accounts, or where to drag them.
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
                                    .child(space.name.clone()),
                            )
                            .child(meta(detail.clone(), t.text2)),
                    )
            }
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
        let look: crate::glide::Look = {
            let header_look = header_look.clone();
            let dark = t.dark;
            std::rc::Rc::new(move || {
                div()
                    .w(dp(520.))
                    .bg(Theme::of(dark).raised)
                    .child(header_look())
                    .into_any_element()
            })
        };
        let dragged = DraggedSpace {
            id: space.id.clone(),
            look,
            dark: t.dark,
            radius: 10.,
        };
        let key = crate::glide::key_of(&space.id);
        let header = div()
            .id(("space-header", i))
            .flex()
            .items_center()
            .child(div().flex_1().min_w(dp(0.)).child(header_look()))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(dp(4.))
                    .pr(dp(14.))
                    .child(edit)
                    .child(delete),
            )
            .on_drag(dragged, move |dragged, grab, window, cx| {
                crate::glide::start_in("settings-spaces", key, true, dragged, grab, window, cx)
            });
        let mut rows = vec![header.into_any_element()];
        if accounts.is_empty() {
            rows.push(
                div()
                    .py(dp(15.))
                    .pl(dp(68.))
                    .pr(dp(15.))
                    .child(meta(t!("settings-spaces-empty"), t.text3))
                    .into_any_element(),
            );
        }
        // An account of another Space dragged over this card: the slot it lands in, in its
        // place among this card's (accounts keep their own order).
        let incoming = self
            .space_drop
            .as_ref()
            .filter(|(to, account)| {
                cx.has_active_drag()
                    && *to == space.id
                    && !accounts.iter().any(|a| &a.id == account)
            })
            .map(|(_, account)| account.clone());
        let slot_at = incoming.as_ref().map(|account| {
            let n = self.owner.read(cx);
            let place = |id: &str| n.settings.accounts.iter().position(|a| a.id == id);
            let mine = place(account);
            accounts.iter().filter(|a| place(&a.id) < mine).count()
        });
        for (k, account) in accounts.iter().enumerate() {
            if slot_at == Some(k) {
                rows.push(drop_slot(t, &space.id));
            }
            rows.push(self.space_account_row(t, i, k, account, photos.get(&account.id)));
        }
        if slot_at == Some(accounts.len()) {
            if accounts.is_empty() {
                // Its "Drag accounts here." gives way to the slot.
                rows.pop();
            }
            rows.push(drop_slot(t, &space.id));
        }
        let violet = t.violet;
        let moved_to = space.id.clone();
        let over = space.id.clone();
        let card = group(t, None, rows);
        let card = div()
            .id(("space-card-body", i))
            .rounded(dp(14.))
            .child(card)
            // An account dropped on it joins it: its border says where.
            .drag_over::<DraggedSpaceAccount>(move |style, _, _, _| {
                style.border(dp(1.5)).border_color(violet)
            })
            .on_drag_move::<DraggedSpaceAccount>(cx.listener(
                move |this, event: &gpui::DragMoveEvent<DraggedSpaceAccount>, _, cx| {
                    let account = event.drag(cx).id.clone();
                    let here = event.bounds.contains(&event.event.position);
                    let target = (over.clone(), account);
                    if here && this.space_drop.as_ref() != Some(&target) {
                        this.space_drop = Some(target);
                        cx.notify();
                    } else if !here && this.space_drop.as_ref() == Some(&target) {
                        this.space_drop = None;
                        cx.notify();
                    }
                },
            ));
        // Dragged by its header, the cards between slide aside to open its place.
        crate::glide::slot::<DraggedSpace>("settings-spaces", key, card)
            .on_drop(cx.listener(move |this, dragged: &DraggedSpace, _, cx| {
                crate::glide::landed();
                let id = dragged.id.clone();
                this.owner.update(cx, |n, cx| n.move_space(&id, i, cx));
                cx.notify();
            }))
            .on_drop(
                cx.listener(move |this, dragged: &DraggedSpaceAccount, _, cx| {
                    crate::glide::landed();
                    this.space_drop = None;
                    let (account, space) = (dragged.id.clone(), moved_to.clone());
                    this.owner
                        .update(cx, |n, cx| n.set_account_space(&account, &space, cx));
                    cx.notify();
                }),
            )
            .into_any_element()
    }

    /// An account in a Space's card: grip, picture, address and provider. Dragged onto
    /// another Space's card, it moves there.
    fn space_account_row(
        &self,
        t: &Theme,
        i: usize,
        k: usize,
        account: &crate::settings::AccountRef,
        photo: Option<&Arc<gpui::Image>>,
    ) -> AnyElement {
        let (_, provider) = provider_of(account);
        let face = {
            let (email, name, photo, dark) = (
                account.email.clone(),
                account.shown_name().to_string(),
                photo.cloned(),
                t.dark,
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
                        None => {
                            avatar(crate::data::tone_for(&email), &initial, 24.).into_any_element()
                        }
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
        };
        let look: crate::glide::Look = {
            let face = face.clone();
            let dark = t.dark;
            std::rc::Rc::new(move || {
                div()
                    .w(dp(504.))
                    .bg(Theme::of(dark).raised)
                    .child(face())
                    .into_any_element()
            })
        };
        let dragged = DraggedSpaceAccount {
            id: account.id.clone(),
            look,
            dark: t.dark,
        };
        let key = crate::glide::key_of(&account.id);
        div()
            .id(("space-account", i * 1000 + k))
            .child(face())
            .on_drag(dragged, move |dragged, grab, window, cx| {
                crate::glide::start_in(
                    "settings-space-accounts",
                    key,
                    false,
                    dragged,
                    grab,
                    window,
                    cx,
                )
            })
            .into_any_element()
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
