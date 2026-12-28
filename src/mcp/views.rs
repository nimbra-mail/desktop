//! The views Nimbra shows in the conversation itself, in assistants' apps that take them (MCP
//! Apps, `ui://`): emails and a draft. Each is one page with nothing from the network,
//! made of its own part and of what they share (`view.css`, `view.js`). A view has no rights
//! of its own: it calls the same tools as the assistant, at the same levels.

use std::sync::LazyLock;

use rmcp::model::{
    ListResourcesResult, MetaObject, ReadResourceResult, Resource, ResourceContents,
};
use rmcp::service::RequestContext;
use rmcp::{ErrorData, RoleServer};
use serde_json::json;

/// The type that tells an assistant's app a page is a view.
const TYPE: &str = "text/html;profile=mcp-app";

pub(super) const MAIL: &str = "ui://nimbra/mail.html";
pub(super) const DRAFT: &str = "ui://nimbra/draft.html";

static MAIL_PAGE: LazyLock<String> = LazyLock::new(|| whole(include_str!("mail.html")));
static DRAFT_PAGE: LazyLock<String> = LazyLock::new(|| whole(include_str!("draft.html")));

fn base64(bytes: &[u8]) -> String {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

/// Nimbra's icon, in the page itself: a view loads nothing.
fn logo() -> String {
    let icon = base64(include_bytes!("../../assets/app-icon-96.png"));
    format!("data:image/png;base64,{icon}")
}

/// Nimbra's font, the same way: its Latin, Greek and Cyrillic letters, as entries of
/// `view.js`'s list. (`pyftsubset` made them from the files in assets/fonts.)
fn fonts() -> String {
    macro_rules! font {
        ($family:literal, $weight:literal, $file:literal) => {
            (
                $family,
                $weight,
                &include_bytes!(concat!("../../assets/fonts/view/", $file, ".woff2"))[..],
            )
        };
    }
    [
        font!("Geist", 400, "Geist-Regular"),
        font!("Geist", 500, "Geist-Medium"),
        font!("Geist", 600, "Geist-SemiBold"),
        font!("Geist Mono", 500, "GeistMono-Medium"),
    ]
    .map(|(family, weight, file)| format!("['{family}', '{weight}', '{}']", base64(file)))
    .join(", ")
}

/// A view's page with what the views share put in.
fn whole(page: &str) -> String {
    page.replace("/*VIEW.CSS*/", include_str!("view.css"))
        .replace("/*VIEW.JS*/", include_str!("view.js"))
        .replace("/*LOGO*/", &logo())
        .replace("/*FONTS*/", &fonts())
}

fn page(uri: &str) -> Option<&'static str> {
    match uri {
        MAIL => Some(&MAIL_PAGE),
        DRAFT => Some(&DRAFT_PAGE),
        _ => None,
    }
}

/// The `_meta` that ties a tool to its view.
pub(super) fn meta(uri: &str) -> MetaObject {
    let mut meta = MetaObject::default();
    meta.0.insert("ui".into(), json!({ "resourceUri": uri }));
    // Its first name, which some apps still read.
    meta.0.insert("ui/resourceUri".into(), json!(uri));
    meta
}

/// The `_meta` of a tool for the views alone: apps that show them keep it from the assistant.
pub(super) fn for_views() -> MetaObject {
    let mut meta = MetaObject::default();
    meta.0.insert("ui".into(), json!({ "visibility": ["app"] }));
    meta
}

pub(super) fn list() -> ListResourcesResult {
    let views = [(MAIL, "Nimbra mail"), (DRAFT, "Nimbra draft")];
    ListResourcesResult::with_all_items(
        views
            .map(|(uri, name)| {
                let mut view = Resource::new(uri, name);
                view.mime_type = Some(TYPE.into());
                view
            })
            .into(),
    )
}

pub(super) fn read(uri: &str) -> Result<ReadResourceResult, ErrorData> {
    let page = page(uri).ok_or_else(|| ErrorData::resource_not_found("no such view", None))?;
    let mut meta = MetaObject::default();
    meta.0.insert("ui".into(), json!({ "prefersBorder": true }));
    Ok(ReadResourceResult::new(vec![
        ResourceContents::TextResourceContents {
            uri: uri.into(),
            mime_type: Some(TYPE.into()),
            text: page.into(),
            meta: Some(meta),
        },
    ]))
}

/// Whether the assistant's app says it shows views.
pub(super) fn shown_by(context: &RequestContext<RoleServer>) -> bool {
    context
        .client_capabilities()
        .and_then(|c| c.extensions)
        .is_some_and(|e| e.contains_key("io.modelcontextprotocol/ui"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn views_take_nothing_from_the_network() {
        for uri in [MAIL, DRAFT] {
            let page = page(uri).unwrap();
            for part in ["/*VIEW.", "/*FONTS*/", "/*LOGO*/"] {
                assert!(!page.contains(part), "{uri} is whole");
            }
            for outside in ["http://", "https://", "src=\"", "@import", "url("] {
                assert!(!page.contains(outside), "{outside} in {uri}");
            }
        }
        assert!(read("ui://nimbra/other.html").is_err());
        assert_eq!(list().resources.len(), 2);
    }
}
