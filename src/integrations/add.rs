//! Connecting an app: one Nimbra knows, or another one by the address the person pastes (an
//! MCP server's, or a webhook's). An app added this way is kept as a file of `integrations/`
//! would describe it, so everything else treats it as one. Blocking.

use std::sync::Arc;

use serde_json::{Value, json};
use url::Url;

use super::api::Api;
use super::{App, Connect, Fault, SignIn, Start, Vault, apps, mcp, read};
use crate::ai::model::Cancel;
use crate::ai::providers::Key;

/// How the ids of the apps added by their address begin.
pub const ADDED: &str = "added-";

/// Signs in to `app`: `browse` opens the page to say yes on.
pub fn connect(
    app: &App,
    vault: &Vault,
    cancel: &Cancel,
    browse: impl FnOnce(String),
) -> Result<(), Fault> {
    let Connect::Mcp(server) = &app.connect else {
        return Ok(());
    };
    match SignIn::start(server)? {
        Start::Open => vault.keep_open(&app.id),
        Start::Browser { url, sign_in } => {
            browse(url);
            let grant = sign_in.finish(cancel)?;
            // Closed as the answer came: nothing is kept that was not wanted any more.
            if cancel.is_cancelled() {
                return Err(Fault::Cancelled);
            }
            vault.keep_grant(&app.id, grant)
        }
    }
}

/// Connects `app` with what the person pasted: a token for its API, or its webhook's address.
pub fn connect_with(app: &App, pasted: &str, vault: &Vault) -> Result<(), Fault> {
    let pasted = pasted.trim();
    match &app.connect {
        Connect::Api(api) => {
            let token = Key::new(pasted);
            match Api::new(api, token.clone()).check() {
                // Not a sign-in that ended: this token never was one.
                Err(Fault::SignedOut) => return Err(Fault::BadToken),
                checked => checked?,
            }
            vault.keep_token(&app.id, &api.at, token)
        }
        Connect::Hook(hook) => {
            if !hook.starts.iter().any(|start| pasted.starts_with(start)) {
                return Err(Fault::BadToken);
            }
            vault.keep_address(&app.id, pasted)
        }
        _ => Err(Fault::BadAddress),
    }
}

/// Connects the app at `address`: one Nimbra knows by its site, an MCP server, or else a
/// webhook, told apart by the address alone, as asking a webhook what it is would run it.
pub fn add(
    address: &str,
    vault: &Vault,
    cancel: &Cancel,
    browse: impl FnOnce(String),
) -> Result<Arc<App>, Fault> {
    let url = Url::parse(address.trim()).map_err(|_| Fault::BadAddress)?;
    let mut plain = url.clone();
    plain.set_query(None);
    mcp::address(plain.as_str())?;
    let host = url.host_str().ok_or(Fault::BadAddress)?.to_string();
    if let Some(app) = known(&host) {
        connect(&app, vault, cancel, browse)?;
        return Ok(app);
    }
    // Slack's or Discord's own webhook, pasted here: its app, which it has a form of its own for.
    let hook = apps().into_iter().find(|app| {
        matches!(&app.connect, Connect::Hook(hook)
            if hook.starts.iter().any(|start| url.as_str().starts_with(start)))
    });
    if let Some(app) = hook {
        connect_with(&app, url.as_str(), vault)?;
        return Ok(app);
    }
    let id = id_of(&url);
    if !is_mcp(&url) {
        let shape = webhook(&host);
        let app = read(&id, &shape.to_string()).map_err(|_| Fault::BadAddress)?;
        vault.keep_address(&id, url.as_str())?;
        vault.change(|habits| {
            habits.added.insert(id, shape);
        })?;
        return Ok(Arc::new(app));
    }
    let shape = |save: Value| json!({ "name": host, "makes": "message", "connect": { "mcp": url.as_str() }, "save": save });
    let app =
        read(&id, &shape(json!({ "with": {} })).to_string()).map_err(|_| Fault::BadAddress)?;
    connect(&app, vault, cancel, browse)?;
    // What it can do is known once signed in.
    let found = vault
        .client(&id, url.as_str())
        .and_then(|mut client| client.described())
        .and_then(|tools| save_with(&tools).ok_or(Fault::NoTool));
    let shape = match found {
        Ok(save) => shape(save),
        Err(fault) => {
            vault.forget(&id);
            return Err(fault);
        }
    };
    let app = read(&id, &shape.to_string()).map_err(|_| Fault::BadAnswer)?;
    vault.change(|habits| {
        habits.added.insert(id, shape);
    })?;
    Ok(Arc::new(app))
}

/// The app Nimbra knows whose server is at `host`.
fn known(host: &str) -> Option<Arc<App>> {
    apps().into_iter().find(|app| match &app.connect {
        Connect::Mcp(server) => Url::parse(server).is_ok_and(|url| url.host_str() == Some(host)),
        _ => false,
    })
}

/// Its own for each address: two webhooks of one site are two apps.
fn id_of(url: &Url) -> String {
    use sha2::{Digest, Sha256};
    let hash = Sha256::digest(url.as_str().as_bytes());
    let hex: String = hash.iter().take(8).map(|b| format!("{b:02x}")).collect();
    format!("{ADDED}{hex}")
}

fn is_mcp(url: &Url) -> bool {
    url.host_str()
        .into_iter()
        .flat_map(|host| host.split('.'))
        .chain(url.path().split('/'))
        .any(|part| part.eq_ignore_ascii_case("mcp") || part.eq_ignore_ascii_case("sse"))
}

/// `integrations/webhook.json`, named after the webhook's site.
fn webhook(host: &str) -> Value {
    let text = super::SOURCES
        .iter()
        .find(|(id, _)| *id == "webhook")
        .map_or("{}", |(_, text)| text);
    let mut shape: Value = serde_json::from_str(text).unwrap_or_default();
    shape["name"] = host.into();
    shape
}

/// What saving an email calls on a server Nimbra does not know: its first tool that makes
/// something of a title and a text, and needs nothing else.
fn save_with(tools: &[Value]) -> Option<Value> {
    const MAKES: [&str; 5] = ["create", "add", "save", "new", "capture"];
    const TITLES: [&str; 5] = ["title", "name", "subject", "summary", "content"];
    const TEXTS: [&str; 7] = [
        "description",
        "body",
        "text",
        "content",
        "notes",
        "note",
        "markdown",
    ];
    tools.iter().find_map(|tool| {
        let name = tool["name"].as_str()?;
        let makes = name
            .split(|c: char| !c.is_ascii_alphanumeric())
            .any(|word| MAKES.contains(&word.to_ascii_lowercase().as_str()));
        if !makes {
            return None;
        }
        let schema = &tool["inputSchema"];
        let takes = |field: &&&str| schema["properties"][**field]["type"] == "string";
        let title = TITLES.iter().find(takes)?;
        let text = TEXTS.iter().filter(|f| *f != title).find(takes);
        let needs_more = schema["required"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|field| field != title && text.is_none_or(|text| field != text));
        if needs_more {
            return None;
        }
        let mut with = serde_json::Map::new();
        match text {
            Some(text) => {
                with.insert(title.to_string(), "{title}".into());
                with.insert(text.to_string(), "{text}\n\n{see}".into());
            }
            None => {
                with.insert(title.to_string(), "{title}\n\n{text}\n\n{see}".into());
            }
        }
        Some(json!({ "tools": [name], "with": with }))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_says_what_it_is_without_being_asked() {
        for (address, mcp) in [
            ("https://mcp.example.com/", true),
            ("https://example.com/v1/mcp", true),
            ("https://hooks.zapier.com/hooks/catch/1/a", false),
            ("https://hook.eu2.make.com/abc", false),
            ("https://mcpizza.example/hook", false),
        ] {
            assert_eq!(is_mcp(&Url::parse(address).unwrap()), mcp, "{address}");
        }
        assert_eq!(known("mcp.linear.app").unwrap().id, "linear");
        assert!(known("hooks.zapier.com").is_none());
    }

    #[test]
    fn a_tool_that_takes_a_title_and_a_text_is_found() {
        let tool = |name: &str, fields: &[&str], required: &[&str]| {
            let properties: serde_json::Map<_, _> = fields
                .iter()
                .map(|f| (f.to_string(), json!({ "type": "string" })))
                .collect();
            json!({ "name": name,
                    "inputSchema": { "properties": properties, "required": required } })
        };
        let tools = [
            tool("list_cards", &["title", "text"], &[]),
            // Needs what the person cannot give.
            tool("add_comment", &["body", "title", "card"], &["card"]),
            tool("create_card", &["name", "description"], &["name"]),
        ];
        assert_eq!(
            save_with(&tools),
            Some(json!({ "tools": ["create_card"],
                         "with": { "name": "{title}", "description": "{text}\n\n{see}" } }))
        );
        assert_eq!(save_with(&tools[..2]), None);
        let one = [tool("add-note", &["content"], &["content"])];
        assert_eq!(
            save_with(&one).unwrap()["with"]["content"],
            "{title}\n\n{text}\n\n{see}"
        );
    }
}
