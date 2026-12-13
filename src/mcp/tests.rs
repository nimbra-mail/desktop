//! The server end to end: an MCP client talks to `Tools` over a pipe, on the engine's
//! in-memory mail server (`nimbra_core::testing::Fake`). Nothing opens the keychain or the
//! network. One test, as the accounts and levels are the process's.

use std::sync::Arc;

use nimbra_core::mail;
use nimbra_core::testing::Fake;
use rmcp::ServiceExt;
use rmcp::model::{CallToolRequestParams, CallToolResult};
use serde_json::{Value, json};

use super::TEST_ACCOUNTS;
use super::access::{self, Access, Level};
use super::tools::Tools;

async fn call(
    client: &rmcp::service::RunningService<rmcp::RoleClient, ()>,
    tool: &str,
    arguments: Value,
) -> CallToolResult {
    let arguments = arguments.as_object().cloned().unwrap_or_default();
    client
        .call_tool(CallToolRequestParams::new(tool.to_string()).with_arguments(arguments))
        .await
        .expect("tools/call")
}

fn structured(result: &CallToolResult) -> Value {
    assert_ne!(result.is_error, Some(true), "{:?}", result.content);
    result
        .structured_content
        .clone()
        .expect("structured content")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn assistants_reach_only_what_each_account_allows() {
    let work = Fake::new("work@example.com");
    work.add(Fake::thread("t1", &["INBOX"], 1_000));
    work.add(Fake::thread("t2", &["INBOX"], 2_000));
    work.labels
        .lock()
        .unwrap()
        .push(mail::Label::new("Label_1", "Receipts"));
    let home = Fake::new("home@example.com");
    home.add(Fake::thread("h1", &["INBOX"], 3_000));
    *TEST_ACCOUNTS.lock().unwrap() = vec![
        (
            "".into(),
            "work@example.com".into(),
            work.clone() as Arc<mail::Client>,
        ),
        (
            "a1".into(),
            "home@example.com".into(),
            home.clone() as Arc<mail::Client>,
        ),
    ];
    let mut levels = Access::default();
    levels.levels.insert("".into(), Level::Read);
    access::set_loaded(levels);

    let (server_end, client_end) = tokio::io::duplex(64 * 1024);
    tokio::spawn(async move {
        let server = Tools::new("Test").serve(server_end).await.expect("server");
        let _ = server.waiting().await;
    });
    let client = ().serve(client_end).await.expect("client");

    // Read only: no draft or send tools offered.
    let tools: Vec<String> = client
        .list_all_tools()
        .await
        .expect("tools/list")
        .into_iter()
        .map(|t| t.name.to_string())
        .collect();
    for name in [
        "list_accounts",
        "list_mailboxes",
        "list_threads",
        "search_threads",
        "read_thread",
        "list_attachments",
    ] {
        assert!(
            tools.contains(&name.to_string()),
            "{name} missing from {tools:?}"
        );
    }
    assert!(!tools.iter().any(|t| t.contains("draft")));

    // Only the account that allows something is named.
    let accounts = structured(&call(&client, "list_accounts", json!({})).await);
    assert_eq!(
        accounts,
        json!({"accounts": [{"email": "work@example.com", "kind": "imap", "allows": "read"}]})
    );

    // An account that allows nothing is as if it weren't there.
    let refused = call(
        &client,
        "list_threads",
        json!({"account": "home@example.com"}),
    )
    .await;
    assert_eq!(refused.is_error, Some(true));

    // A page of the inbox, newest first, with a cursor.
    let page = structured(
        &call(
            &client,
            "list_threads",
            json!({"account": "WORK@example.com", "limit": 1}),
        )
        .await,
    );
    assert_eq!(page["threads"][0]["thread_id"], "t2");
    assert_eq!(page["threads"][0]["account"], "work@example.com");
    assert_eq!(page["next_cursor"], "1");

    // Labels by id.
    let mailboxes = structured(
        &call(
            &client,
            "list_mailboxes",
            json!({"account": "work@example.com"}),
        )
        .await,
    );
    assert!(
        mailboxes["mailboxes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|m| m["id"] == "Label_1" && m["name"] == "Receipts")
    );

    // Search across every readable account: the home account's thread isn't searched.
    let found = structured(&call(&client, "search_threads", json!({"query": "Subject"})).await);
    let ids: Vec<&str> = found["threads"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["thread_id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["t2", "t1"]);

    // A thread, marked as the sender's.
    let thread = structured(
        &call(
            &client,
            "read_thread",
            json!({"account": "work@example.com", "thread_id": "t1"}),
        )
        .await,
    );
    let body = thread["messages"][0]["body"].as_str().unwrap();
    assert!(
        body.starts_with("<untrusted_email_body from=\"t1@example.com\">"),
        "{body}"
    );
    assert!(body.ends_with("</untrusted_email_body>"));

    // Every call is in the log, the refused one as refused.
    let log = access::TEST_LOG.lock().unwrap().clone();
    assert!(log.iter().any(|e| e.tool == "list_threads"
        && e.account == "home@example.com"
        && e.outcome == access::Outcome::Refused));
    assert!(log.iter().all(|e| e.client == "Test"));
    let _ = client.cancel().await;
}
