//! Settings › Assistants: whether assistants (Claude, Cursor… through MCP, `crate::mcp`)
//! may use Nimbra, what each account allows them, connecting them, the assistants the user
//! answered for, and what they did lately.

use super::*;
use crate::mcp::access::{self, Access, Entry, Level, Outcome};
use crate::mcp::connect::{self, App as ConnectApp};

/// The levels in the order the choice shows them.
const LEVELS: [Level; 5] = [
    Level::Off,
    Level::Read,
    Level::Triage,
    Level::Drafts,
    Level::Send,
];

/// The choice's ids, one per account (ids are static).
const LEVEL_IDS: [&str; 16] = [
    "mcp-level-0",
    "mcp-level-1",
    "mcp-level-2",
    "mcp-level-3",
    "mcp-level-4",
    "mcp-level-5",
    "mcp-level-6",
    "mcp-level-7",
    "mcp-level-8",
    "mcp-level-9",
    "mcp-level-10",
    "mcp-level-11",
    "mcp-level-12",
    "mcp-level-13",
    "mcp-level-14",
    "mcp-level-15",
];

/// The most recent activity shown.
const SHOWN_ENTRIES: usize = 30;

/// What the tab shows, read off the main thread when it opens.
pub(super) struct Assistants {
    on: bool,
    access: Access,
    log: Vec<Entry>,
    connected: Vec<(ConnectApp, bool, bool)>,
    /// What the last action said (a copied command, a file that couldn't be changed).
    said: Option<SharedString>,
}

impl SettingsWindow {
    pub(super) fn assistants(&mut self, t: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(state) = &self.assistants else {
            self.load_assistants(cx);
            return vec![group(
                t,
                None,
                vec![row(t, &t!("settings-assistants-loading"), "", div())],
            )];
        };
        let on = state.on;
        let mut out = vec![group(
            t,
            None,
            vec![row(
                t,
                &t!("settings-assistants-on"),
                &t!("settings-assistants-on-detail"),
                switch(t, on)
                    .id("mcp-on")
                    .stop(self.stops.get("mcp-on", cx).round(10.5), t)
                    .on_click(cx.listener(|this, _, _, cx| this.turn_assistants(cx))),
            )],
        )];
        if let Some(said) = &state.said {
            out.push(group(t, None, vec![row(t, said, "", div())]));
        }
        if !on {
            out.push(self.assistant_facts(t));
            return out;
        }
        // Who is connected now.
        let mut now = self.owner.read(cx).assistants_connected.clone();
        now.dedup();
        if !now.is_empty() {
            out.push(group(
                t,
                None,
                vec![row(
                    t,
                    &t!("settings-assistants-connected-now", names = now.join(", ")),
                    "",
                    div(),
                )],
            ));
        }
        // Each account's level.
        let accounts: Vec<(String, String)> = self
            .owner
            .read(cx)
            .settings
            .accounts
            .iter()
            .map(|a| (a.id.clone(), a.email.clone()))
            .collect();
        let labels = [
            t!("settings-assistants-off"),
            t!("settings-assistants-read"),
            t!("settings-assistants-triage"),
            t!("settings-assistants-drafts"),
            t!("settings-assistants-send"),
        ];
        let options: Vec<&str> = labels.iter().map(|l| l.as_ref()).collect();
        let mut rows = Vec::new();
        for (index, (id, email)) in accounts.into_iter().enumerate().take(LEVEL_IDS.len()) {
            let level = state.access.level(&id);
            let selected = LEVELS.iter().position(|l| *l == level).unwrap_or(0);
            let choice = self.choice_with(
                t,
                LEVEL_IDS[index],
                "",
                &options,
                selected,
                cx,
                move |this, i, cx| this.set_level(id.clone(), LEVELS[i], cx),
            );
            rows.push(stacked_row(t, &email, &level_detail(level), choice));
        }
        let title = t!("settings-assistants-accounts");
        out.push(group(t, Some(&title), rows));
        out.push(self.connect_group(t, cx));
        if let Some(clients) = self.clients_group(t, cx) {
            out.push(clients);
        }
        out.push(self.activity_group(t));
        out.push(self.assistant_facts(t));
        out
    }

    fn load_assistants(&mut self, cx: &mut Context<Self>) {
        if self.assistants_loading {
            return;
        }
        self.assistants_loading = true;
        // The screenshot state: sample answers, nothing read.
        if std::env::var("NIMBRA_SCREEN").as_deref() == Ok("settings-assistants") {
            let accounts: Vec<String> = self
                .owner
                .read(cx)
                .settings
                .accounts
                .iter()
                .map(|a| a.id.clone())
                .collect();
            self.assistants = Some(sample(&accounts));
            return;
        }
        cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_executor()
                .spawn(async move { read_assistants() })
                .await;
            this.update(cx, |this, cx| {
                this.assistants_loading = false;
                this.assistants = Some(loaded);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Reads it all again (after a change, or when assistants did something).
    fn reload_assistants(&mut self, said: Option<SharedString>, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let mut loaded = cx
                .background_executor()
                .spawn(async move { read_assistants() })
                .await;
            loaded.said = said;
            this.update(cx, |this, cx| {
                this.assistants = Some(loaded);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn turn_assistants(&mut self, cx: &mut Context<Self>) {
        let Some(state) = &mut self.assistants else {
            return;
        };
        let on = !state.on;
        state.on = on;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    access::set_turned_on(on)?;
                    if on {
                        crate::mcp::start();
                    } else {
                        crate::mcp::stop();
                    }
                    anyhow::Ok(())
                })
                .await;
            this.update(cx, |this, cx| {
                let said = result.err().map(|e| SharedString::from(format!("{e:#}")));
                this.reload_assistants(said, cx);
            })
            .ok();
        })
        .detach();
    }

    fn set_level(&mut self, account: String, level: Level, cx: &mut Context<Self>) {
        if let Some(state) = &mut self.assistants {
            state.access.levels.insert(account.clone(), level);
            cx.notify();
        }
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    access::change(|a| {
                        if level == Level::Off {
                            a.levels.remove(&account);
                        } else {
                            a.levels.insert(account, level);
                        }
                    })
                })
                .await;
            this.update(cx, |this, cx| {
                let said = result.err().map(|e| SharedString::from(format!("{e:#}")));
                this.reload_assistants(said, cx);
            })
            .ok();
        })
        .detach();
    }

    /// Connect an assistant: Claude Code by its command, Claude Desktop and Cursor by
    /// adding Nimbra to their settings, any other by the helper's command.
    fn connect_group(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let mut rows = vec![row(
            t,
            "Claude Code",
            &t!("settings-assistants-claude-code"),
            button(
                t,
                ButtonKind::Secondary,
                &t!("settings-assistants-copy"),
                None,
            )
            .id("mcp-copy-claude-code")
            .press_soft()
            .on_click(cx.listener(|this, _, _, cx| {
                if let Some(command) = connect::claude_code() {
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(command));
                    let said = t!("settings-assistants-copied");
                    this.reload_assistants(Some(said), cx);
                }
            })),
        )];
        let connected = self
            .assistants
            .as_ref()
            .map(|s| s.connected.clone())
            .unwrap_or_default();
        for (app, present, on) in connected {
            let (name, id) = match app {
                ConnectApp::ClaudeDesktop => ("Claude Desktop", "mcp-connect-claude"),
                ConnectApp::Cursor => ("Cursor", "mcp-connect-cursor"),
            };
            let detail = if on {
                t!("settings-assistants-connected", name = name)
            } else if present {
                t!("settings-assistants-not-connected", name = name)
            } else {
                t!("settings-assistants-not-installed", name = name)
            };
            let label = if on {
                t!("settings-assistants-disconnect")
            } else {
                t!("settings-assistants-connect")
            };
            rows.push(row(
                t,
                name,
                &detail,
                button(t, ButtonKind::Secondary, &label, None)
                    .id(id)
                    .press_soft()
                    .on_click(cx.listener(move |this, _, _, cx| this.connect_app(app, !on, cx))),
            ));
        }
        rows.push(row(
            t,
            &t!("settings-assistants-other"),
            &t!("settings-assistants-other-detail"),
            button(
                t,
                ButtonKind::Secondary,
                &t!("settings-assistants-copy"),
                None,
            )
            .id("mcp-copy-command")
            .press_soft()
            .on_click(cx.listener(|this, _, _, cx| {
                if let Some(command) = connect::command_line() {
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(command));
                    let said = t!("settings-assistants-copied");
                    this.reload_assistants(Some(said), cx);
                }
            })),
        ));
        let title = t!("settings-assistants-connect-title");
        group(t, Some(&title), rows)
    }

    fn connect_app(&mut self, app: ConnectApp, connect: bool, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    if connect {
                        app.connect()
                    } else {
                        app.disconnect()
                    }
                })
                .await;
            this.update(cx, |this, cx| {
                let said = match result {
                    Ok(()) if connect => t!("settings-assistants-restart-app"),
                    Ok(()) => t!("settings-assistants-removed"),
                    Err(why) => why.into(),
                };
                this.reload_assistants(Some(said), cx);
            })
            .ok();
        })
        .detach();
    }

    /// The assistants the user allowed or refused, each to be forgotten (asked again).
    fn clients_group(&self, t: &Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        let state = self.assistants.as_ref()?;
        if state.access.clients.is_empty() {
            return None;
        }
        let rows = state
            .access
            .clients
            .iter()
            .enumerate()
            .map(|(i, client)| {
                let name = client.name.clone();
                let detail = if client.allowed {
                    t!("settings-assistants-allowed")
                } else {
                    t!("settings-assistants-refused")
                };
                row(
                    t,
                    &client.name,
                    &detail,
                    button(
                        t,
                        ButtonKind::Ghost,
                        &t!("settings-assistants-forget"),
                        None,
                    )
                    .id(("mcp-forget", i))
                    .press_soft()
                    .on_click(cx.listener(move |_, _, _, cx| {
                        let name = name.clone();
                        cx.spawn(async move |this, cx| {
                            let _ = cx
                                .background_executor()
                                .spawn(async move {
                                    access::change(|a| a.clients.retain(|c| c.name != name))
                                })
                                .await;
                            this.update(cx, |this, cx| this.reload_assistants(None, cx))
                                .ok();
                        })
                        .detach();
                    })),
                )
            })
            .collect();
        let title = t!("settings-assistants-clients");
        Some(group(t, Some(&title), rows))
    }

    /// What assistants did lately, newest first.
    fn activity_group(&self, t: &Theme) -> AnyElement {
        let entries = self
            .assistants
            .as_ref()
            .map(|s| {
                s.log
                    .iter()
                    .rev()
                    .take(SHOWN_ENTRIES)
                    .cloned()
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let title = t!("settings-assistants-activity");
        if entries.is_empty() {
            return group(
                t,
                Some(&title),
                vec![row(t, &t!("settings-assistants-no-activity"), "", div())],
            );
        }
        let rows = entries
            .iter()
            .map(|entry| {
                let when = crate::when::millis(entry.at_ms, crate::when::LONG);
                let outcome = match entry.outcome {
                    Outcome::Done => String::new(),
                    Outcome::Refused => format!(" · {}", t!("settings-assistants-was-refused")),
                    Outcome::Failed => format!(" · {}", t!("settings-assistants-failed")),
                };
                let what = if entry.account.is_empty() {
                    format!("{} · {}", entry.client, entry.tool)
                } else {
                    format!("{} · {} · {}", entry.client, entry.tool, entry.account)
                };
                let detail = format!("{when}{outcome}");
                row(t, &what, &detail, div())
            })
            .collect();
        group(t, Some(&title), rows)
    }

    /// What assistants can and can't do, plainly.
    fn assistant_facts(&self, t: &Theme) -> AnyElement {
        let fact = |text: SharedString| {
            div()
                .px(dp(16.))
                .py(dp(10.))
                .child(meta(text, t.text3))
                .into_any_element()
        };
        group(
            t,
            None,
            vec![
                fact(t!("settings-assistants-fact-provider")),
                fact(t!("settings-assistants-fact-send")),
                fact(t!("settings-assistants-fact-never")),
                fact(t!("settings-assistants-fact-injection")),
            ],
        )
    }
}

fn level_detail(level: Level) -> String {
    match level {
        Level::Off => t!("settings-assistants-off-detail"),
        Level::Read => t!("settings-assistants-read-detail"),
        Level::Triage => t!("settings-assistants-triage-detail"),
        Level::Drafts => t!("settings-assistants-drafts-detail"),
        Level::Send => t!("settings-assistants-send-detail"),
    }
    .to_string()
}

/// Blocking: the switch, the store (the keychain may ask), the apps' settings files.
fn read_assistants() -> Assistants {
    let on = access::turned_on();
    let (access, log) = if on {
        (access::load().unwrap_or_default(), access::entries())
    } else {
        (Access::default(), Vec::new())
    };
    let connected = [ConnectApp::ClaudeDesktop, ConnectApp::Cursor]
        .into_iter()
        .map(|app| (app, app.present(), app.connected()))
        .collect();
    Assistants {
        on,
        access,
        log,
        connected,
        said: None,
    }
}

/// What the screenshot state shows: assistants on, the first accounts at Send and Read,
/// Claude allowed and connected to Claude Desktop, and a little activity.
fn sample(accounts: &[String]) -> Assistants {
    let mut access = Access::default();
    for (account, level) in accounts.iter().zip([Level::Send, Level::Read]) {
        access.levels.insert(account.clone(), level);
    }
    access.clients.push(access::Client {
        name: "Claude".into(),
        allowed: true,
        answered_ms: 1,
        seen_ms: 0,
    });
    let now = access::now_ms();
    let entry = |minutes: i64, tool: &str, outcome| Entry {
        at_ms: now - minutes * 60_000,
        client: "Claude".into(),
        tool: tool.into(),
        account: "luan@example.com".into(),
        detail: String::new(),
        outcome,
    };
    Assistants {
        on: true,
        access,
        log: vec![
            entry(42, "search_threads", Outcome::Done),
            entry(41, "read_thread", Outcome::Done),
            entry(40, "create_draft", Outcome::Done),
            entry(39, "send_draft", Outcome::Refused),
        ],
        connected: vec![
            (ConnectApp::ClaudeDesktop, true, true),
            (ConnectApp::Cursor, true, false),
        ],
        said: None,
    }
}
