//! What the accounts and calendars are called: the names the user gives them, in Nimbra alone
//! (`CalendarPrefs::names`, never told to a provider), written over their row in the sidebar,
//! and each provider's logo beside its accounts.

use std::sync::LazyLock;

use nimbra_core::calendar::{Account, Service};

use super::prefs::key_of;
use super::*;
use crate::input::{InputEvent, TextInput};

/// Zoho's four squares. A PNG made from `assets/zoho.svg`, as Google's is (`GOOGLE_LOGO`).
static ZOHO_LOGO: LazyLock<Arc<gpui::Image>> = LazyLock::new(|| {
    Arc::new(gpui::Image::from_bytes(
        gpui::ImageFormat::Png,
        include_bytes!("../../assets/zoho.png").to_vec(),
    ))
});

/// Who keeps the account's calendars, in words: its provider, or its server where CalDAV is
/// only how it is spoken to.
pub fn kept_at(account: &Account) -> &str {
    let server = account
        .server
        .as_deref()
        .filter(|_| account.service == Service::CalDav);
    let host = server
        .and_then(|url| url.split_once("://"))
        .and_then(|(_, rest)| rest.split('/').next());
    host.filter(|host| !host.is_empty())
        .unwrap_or(account.service.name())
}

/// A provider's logo, in a box `size` across. Zoho's is wide: it comes out of the box a
/// little on both sides, to look as large as the others.
pub fn service_logo(t: &Theme, service: Service, size: f32) -> Div {
    let mark = match service {
        Service::Google => gpui::img(add_account::GOOGLE_LOGO.clone())
            .size(dp(size - 1.))
            .into_any_element(),
        Service::Microsoft => {
            settings_window::provider_logo(t, settings_window::Provider::Microsoft, size - 1.)
        }
        Service::Zoho => gpui::img(ZOHO_LOGO.clone())
            .flex_none()
            .w(dp(size * 1.25))
            .h(dp(size * 1.25 * 9. / 23.))
            .into_any_element(),
        // Many have one, and it is nobody's mark.
        Service::CalDav => icon("calendar", size - 1., t.text2).into_any_element(),
    };
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(dp(size))
        .child(mark)
}

/// A name being written over a row of the sidebar.
pub struct Renaming {
    /// The account's or the calendar's row.
    pub of: SidebarRow,
    /// A calendar's colours, under the field.
    pub palette: Option<colors::Palette>,
    input: Entity<TextInput>,
    /// The mouse button went down outside of the field.
    leaving: bool,
    _heard: gpui::Subscription,
}

/// The key of a row's name (`CalendarPrefs::names`), and what it is called at its provider.
/// `None` for a row with no name to give, or whose calendar went.
pub fn own_name(prefs: &CalendarPrefs, book: &Book, row: &SidebarRow) -> Option<(String, String)> {
    match row {
        SidebarRow::CalendarAccount(id) => {
            let account = prefs.accounts.iter().find(|account| account.id == *id)?;
            Some((id.clone(), account.email.clone()))
        }
        SidebarRow::OneCalendar { account, id } => {
            let calendar = book
                .calendars
                .iter()
                .find(|calendar| calendar.id == *id && calendar.account == *account)?;
            Some((key_of(account, id), calendar.name.clone()))
        }
        _ => None,
    }
}

impl Nimbra {
    fn own_name(&self, row: &SidebarRow) -> Option<(String, String)> {
        own_name(&self.calendar.prefs, &self.calendar.book, row)
    }

    /// The pencil, and E in the sidebar: the row's name in a field in its place.
    pub(super) fn start_renaming(&mut self, row: SidebarRow, cx: &mut Context<Self>) {
        self.stop_renaming(true, cx);
        let Some((key, own)) = self.own_name(&row) else {
            return;
        };
        let name = self.calendar.prefs.names.get(&key).unwrap_or(&own).clone();
        let t = self.theme();
        let input = cx.new(|cx| {
            let mut input = TextInput::new(cx, &own, t.text3, t.violet);
            input.set_label(t!("calendar-new-name"));
            input.set(name, usize::MAX, cx);
            input.select_all_text(cx);
            input
        });
        let heard = cx.subscribe(&input, |this, input, event, cx| {
            let renaming = this.calendar.renaming.as_mut();
            let Some(renaming) = renaming.filter(|renaming| renaming.input == input) else {
                return;
            };
            match (event, &mut renaming.palette) {
                (InputEvent::Tab | InputEvent::Down, Some(palette)) => {
                    palette.has_keys = true;
                    this.pending_focus = Some(palette.focus.clone());
                    cx.notify();
                }
                // The keys went to the colours.
                (InputEvent::Blur, Some(palette)) if palette.has_keys => {}
                (
                    InputEvent::Enter | InputEvent::Tab | InputEvent::BackTab | InputEvent::Blur,
                    _,
                ) => {
                    this.stop_renaming(true, cx);
                }
                _ => {}
            }
        });
        self.pending_focus = Some(input.read(cx).focus_handle(cx));
        self.calendar.renaming = Some(Renaming {
            palette: self.palette_for(&row, cx),
            of: row,
            input,
            leaving: false,
            _heard: heard,
        });
        cx.notify();
    }

    /// Puts the field away, what is in it kept as the name (`save`) or not. Whether there was
    /// one. The keys it had go back to the window (`Nimbra::render`).
    pub(super) fn stop_renaming(&mut self, save: bool, cx: &mut Context<Self>) -> bool {
        let Some(renaming) = self.calendar.renaming.take() else {
            return false;
        };
        if let Some(palette) = renaming.palette.as_ref().filter(|_| !save) {
            self.take_back_calendar_color(&renaming.of, palette);
        }
        if save && let Some((key, own)) = self.own_name(&renaming.of) {
            let name = renaming.input.read(cx).text();
            self.calendar.prefs.rename(key, &name, &own);
            self.save_calendar_prefs();
        }
        cx.notify();
        true
    }

    /// The field over `row` while its name is written, after its `mark`, and under it where
    /// the name goes.
    pub(super) fn renaming_row(
        &self,
        t: &Theme,
        row: &SidebarRow,
        mark: impl IntoElement,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let renaming = self.calendar.renaming.as_ref()?;
        let (_, own) = Some(row)
            .filter(|row| renaming.of == **row)
            .and_then(|row| self.own_name(row))?;
        let note = match row {
            SidebarRow::CalendarAccount(_) => t!("calendar-rename-account-note", address = own),
            _ => t!("calendar-rename-note", name = own),
        };
        let field = div()
            .id("calendar-rename-field")
            .flex()
            .flex_1()
            .min_w(dp(0.))
            .items_center()
            .h(dp(26.))
            .ml(dp(-6.))
            .px(dp(6.))
            .rounded(dp(6.))
            .bg(t.surface)
            .border_1()
            .border_color(t.focus)
            .overflow_hidden()
            .own_press()
            .child(renaming.input.clone());
        let colors = renaming.palette.as_ref();
        let colors = colors.and_then(|palette| self.calendar_palette(t, row, palette, cx));
        Some(
            div()
                // Put away as the button comes up: on its way down, the rows under it would move
                // from under the pointer, and the click would be lost. Text selected out of the
                // field leaves it there.
                .on_mouse_down_out(cx.listener(|this, _, _, _| {
                    if let Some(renaming) = &mut this.calendar.renaming {
                        renaming.leaving = true;
                    }
                }))
                .on_mouse_up_out(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        let renaming = this.calendar.renaming.as_ref();
                        if renaming.is_some_and(|renaming| renaming.leaving) {
                            this.stop_renaming(true, cx);
                        }
                    }),
                )
                .flex()
                .flex_col()
                .flex_none()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(dp(10.))
                        .h(dp(30.))
                        .pl(dp(10.))
                        .pr(dp(2.))
                        .child(mark)
                        .child(field),
                )
                .children(colors.map(|colors| colors.ml(dp(30.)).mt(dp(4.))))
                .child(
                    meta(note, t.text2)
                        .pl(dp(36.))
                        .pr(dp(10.))
                        .pt(dp(3.))
                        .pb(dp(7.)),
                ),
        )
    }

    /// An account after the name of one of its calendars: its logo, and its name unless the
    /// calendar has the same.
    pub(super) fn account_named(&self, t: &Theme, account: &Account, calendar: &Calendar) -> Div {
        let prefs = &self.calendar.prefs;
        let name = prefs.account_label(account);
        div()
            .flex()
            .items_center()
            .min_w(dp(0.))
            .gap(dp(6.))
            .child(
                service_logo(t, account.service, 13.)
                    .id("calendar-service")
                    .role(gpui::Role::Image)
                    .aria_label(kept_at(account).to_string()),
            )
            .when(
                prefs.account_name(account) != prefs.calendar_name(calendar),
                |d| {
                    d.child(
                        div()
                            .min_w(dp(0.))
                            .truncate()
                            .text_color(t.text2)
                            .child(name),
                    )
                },
            )
    }

    /// An account as a screen reader tells it from another at the same address: its provider,
    /// and its address once it has a name.
    pub(super) fn account_said(&self, account: &Account) -> String {
        let service = kept_at(account);
        if self.calendar.prefs.names.contains_key(&account.id) {
            format!("{service}, {}", account.email)
        } else {
            service.to_string()
        }
    }
}
