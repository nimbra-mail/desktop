//! Settings › Integrations: a line for each app emails can be sent to (`send_to`), to
//! connect or sign out of, the ones in use first. The lines come from `integrations/`: a file
//! there is a line here.

use std::sync::{Arc, LazyLock};

use super::*;
use crate::integrations::{self, App as SentApp};

/// The names' column, and the room it takes for what an app does to go beside its name.
const NAMES: f32 = 104.;
const SIDE_BY_SIDE: f32 = 440.;

/// The section in search, found by every app's name too.
pub(super) static INTEGRATIONS: LazyLock<SettingMeta> = LazyLock::new(|| SettingMeta {
    id: "integrations",
    tab: Tab::Integrations,
    label: "settings-tab-integrations",
    detail: None,
    // Made once, for the life of the app.
    keywords: integrations::apps()
        .iter()
        .map(|app| &*app.name.clone().leak())
        .chain(["apps", "connect", "webhook", "mcp", "zapier", "make"])
        .collect::<Vec<_>>()
        .leak(),
    target_id: Some(|_| "add-app".into()),
    available: None,
});

/// What a line's button does.
enum Does {
    Connect(Option<Arc<SentApp>>),
    Leave(String),
}

impl SettingsWindow {
    pub(super) fn integrations(&mut self, t: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let owner = self.owner.read(cx);
        let connected = owner.send_to.connected.clone();
        let (signed_out, senders) = (
            owner.sender_facts.signed_out.clone(),
            !owner.sender_facts.off,
        );
        let mut apps = integrations::apps();
        // The ones added by their address follow Nimbra's.
        apps.extend(
            connected
                .iter()
                .filter(|app| app.id.starts_with(integrations::ADDED))
                .cloned(),
        );
        let (active, others): (Vec<_>, Vec<_>) = apps.into_iter().partition(|app| {
            let on = connected.iter().any(|a| a.id == app.id);
            app.is_local() || on && !signed_out.contains(&app.id)
        });
        let section = |title: SharedString, rows: Vec<AnyElement>| {
            div()
                .flex()
                .flex_col()
                .child(
                    div()
                        .pb(dp(4.))
                        .text_size(dp(12.))
                        .line_height(dp(18.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.text3)
                        .child(title),
                )
                .children(rows)
        };
        let mut lists = Vec::new();
        let senders = self.setting_row(
            t,
            setting!(
                Integrations,
                "integrations-senders",
                "send-to-about",
                "send-to-about-detail",
                keywords = ["sender", "linear", "stripe", "hubspot", "pipedrive"]
            ),
            |id| {
                switch(t, id, senders)
                    .stop(self.stops.get(id, cx).tab_stop(true).round(10.5), t)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.owner
                            .update(cx, |n, cx| n.show_sender_facts(!senders, cx));
                        cx.notify();
                    }))
            },
        );
        lists.push(div().child(group(t, None, vec![senders])));
        if !active.is_empty() {
            let rows = active.iter().map(|app| self.app_line(app, true, t, cx));
            let rows = rows.collect();
            lists.push(section(t!("send-to-active"), rows));
        }
        let mut rows: Vec<_> = others
            .iter()
            .map(|app| self.app_line(app, false, t, cx))
            .collect();
        rows.push(self.other_app_line(t, cx));
        lists.push(section(t!("send-to-to-connect"), rows));
        vec![
            div()
                .flex()
                .flex_col()
                .gap(dp(22.))
                .children(lists)
                .into_any_element(),
        ]
    }

    fn app_line(
        &self,
        app: &Arc<SentApp>,
        active: bool,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let logo = super::super::send_to::logo(app, 20., t.surface, t);
        // One added by its address is named after its site: what it is says more.
        let detail = if app.id.starts_with(integrations::ADDED) {
            t!("send-to-other-kinds")
        } else {
            super::super::send_to::does(app.makes)
        };
        let id = SharedString::from(format!("app-{}", app.id));
        let end = if app.is_local() {
            meta(t!("send-to-on-this-mac"), t.text2)
                .flex_none()
                .into_any_element()
        } else {
            let (words, says, does) = if active {
                let words = t!("send-to-disconnect");
                (words.clone(), words, Does::Leave(app.id.clone()))
            } else {
                let says = t!("send-to-connect", app = app.name.clone());
                let does = Does::Connect(Some(app.clone()));
                (t!("send-to-connect-button"), says, does)
            };
            self.line_button(id, words, says, does, t, cx)
                .in_row(&app.name, &detail)
                .into_any_element()
        };
        self.line(logo, &app.name, detail, end, t)
    }

    /// The last one: an app by the address it gives.
    fn other_app_line(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let (name, detail) = (t!("send-to-other"), t!("send-to-other-kinds"));
        let add = t!("send-to-add");
        let does = Does::Connect(None);
        let button = self
            .line_button("add-app".into(), add.clone(), add, does, t, cx)
            .in_row(&name, &detail)
            .into_any_element();
        self.line(icon("plus", 20., t.text2), &name, detail, button, t)
    }

    /// The logo, the name and what it does, then its button. Where there is little room, what
    /// it does goes under the name.
    fn line(
        &self,
        logo: gpui::Svg,
        name: &str,
        detail: SharedString,
        end: AnyElement,
        t: &Theme,
    ) -> AnyElement {
        let wide = self.room >= SIDE_BY_SIDE;
        let name = div()
            .truncate()
            .text_size(dp(14.))
            .line_height(dp(18.))
            .font_weight(FontWeight::MEDIUM)
            .child(name.to_string());
        let detail = div().line_height(dp(17.)).text_color(t.text3).child(detail);
        div()
            .flex()
            .items_center()
            .gap(dp(12.))
            .min_h(dp(48.))
            .py(dp(7.))
            .border_t_1()
            .border_color(t.border)
            .child(logo.flex_none())
            .child(div().flex_1().min_w(dp(0.)).flex().map(|d| {
                if wide {
                    d.items_center()
                        .gap(dp(12.))
                        .child(name.flex_none().w(dp(NAMES)))
                        .child(detail.flex_1().min_w(dp(0.)))
                } else {
                    d.flex_col().child(name).child(detail)
                }
            }))
            .child(end)
            .into_any_element()
    }

    fn line_button(
        &self,
        id: SharedString,
        words: SharedString,
        says: SharedString,
        does: Does,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        // Where the panel drops from: the button's right and bottom.
        let at = std::rc::Rc::new(std::cell::Cell::new((0., 0.)));
        let drawn = at.clone();
        button(t, ButtonKind::Secondary, &words, None)
            .id(id.clone())
            .a11y_button(says)
            .stop(self.stops.get(id, cx), t)
            .press_soft()
            .child(
                gpui::canvas(
                    move |bounds, _, _| {
                        drawn.set((
                            from_screen(bounds.right()),
                            from_screen(bounds.bottom()) + 4.,
                        ))
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.owner.update(cx, |n, cx| match &does {
                    Does::Connect(app) => n.open_connect_app(at.get(), app.clone(), window, cx),
                    Does::Leave(id) => n.leave_app(id.clone(), cx),
                })
            }))
    }
}
