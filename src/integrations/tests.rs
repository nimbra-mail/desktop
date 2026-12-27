//! The apps' files, and the whole way (sign in, pick, save, renew) against an app on this
//! machine. No test reaches a real one, but `sign_in_for_real`, run by hand.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};

use nimbra_core::store::Store;
use serde_json::{Value, json};

use super::*;
use crate::ai::model::Cancel;
use crate::ai::providers::Key;

/// Every file, other systems' too.
fn every_app() -> Vec<App> {
    SOURCES
        .iter()
        .map(|(id, text)| read(id, text).unwrap_or_else(|e| panic!("integrations/{id}.json: {e}")))
        .collect()
}

#[test]
fn every_app_is_well_described() {
    for app in every_app() {
        let id = app.id.as_str();
        assert!(!app.name.trim().is_empty(), "{id}: no name");
        if app.connect != Connect::Webhook {
            // The one drawn, built in by build.rs.
            let logo = format!("icons/{}.svg", app.icon());
            let drawn = gpui::AssetSource::load(&crate::Assets, &logo).unwrap();
            assert!(drawn.is_some(), "{id}: no assets/{logo}");
        }
        if let Some(color) = &app.color {
            assert!(crate::theme::hex_color(color).is_some(), "{id}: {color}");
        }
        let choices = &app.save.choices;
        match &app.connect {
            Connect::Mcp(server) => {
                assert!(server.starts_with("https://"), "{id}: {server}");
                assert!(mcp::address(server).is_ok(), "{id}: {server}");
            }
            Connect::Api(api) => {
                assert!(api.at.starts_with("https://"), "{id}: {}", api.at);
                assert!(mcp::address(&api.at).is_ok(), "{id}: {}", api.at);
                let asked = choices.iter().map(|c| &c.tool);
                for tool in asked.chain(&app.save.tools).chain([&api.check]) {
                    let (method, path) = tool.split_once(' ').expect(id);
                    assert!(["GET", "POST"].contains(&method), "{id}: {tool}");
                    assert!(path.starts_with('/'), "{id}: {tool}");
                }
            }
            Connect::Hook(hook) => {
                for start in &hook.starts {
                    // The whole site: "https://hooks.slack.com" also starts ".com.evil".
                    let rest = start.strip_prefix("https://").expect(id);
                    assert!(rest.contains('/'), "{id}: {start}");
                }
                assert!(choices.is_empty(), "{id}: a webhook lists nothing");
            }
            Connect::Open(address) => {
                let scheme = url::Url::parse(address).expect(id).scheme().to_string();
                assert!(
                    !["http", "https", "file", "javascript"].contains(&scheme.as_str()),
                    "{id}: {address} is no app's link"
                );
                assert!(choices.is_empty(), "{id}: a link lists nothing");
            }
            Connect::Webhook => assert!(choices.is_empty(), "{id}"),
            Connect::Reminders => assert_eq!(app.only.as_deref(), Some("macos")),
        }
        if let Some(page) = app.page() {
            assert!(page.starts_with("https://"), "{id}: {page}");
        }
        assert!(choices.len() <= MOST_CHOICES, "{id}: too many choices");
        assert!(app.saves() || app.about.is_some(), "{id}: does nothing");
        assert_eq!(app.saves(), app.makes != Makes::About, "{id}: makes");

        let tools = app.save.tools.iter().map(|tool| tool.as_str().into());
        let mut names = fill::names(&app.save.with);
        names.extend(tools.flat_map(|tool: Value| fill::names(&tool)));
        if app.saves() {
            assert!(app.save.with.is_object(), "{id}: \"with\" is an object");
            let asked = matches!(app.connect, Connect::Mcp(_) | Connect::Api(_));
            assert!(
                !asked || !app.save.tools.is_empty(),
                "{id}: no tool to call"
            );
        }
        if let Some(then) = &app.save.then {
            assert!(!then.tools.is_empty(), "{id}: nothing to call then");
            names.extend(fill::names(&then.with).into_iter().filter(|n| n != "made"));
        }
        let mut known: Vec<&str> = FIELDS.to_vec();
        for choice in choices {
            assert!(!FIELDS.contains(&choice.id.as_str()), "{id}: {}", choice.id);
            // Only what is picked before it is known by then.
            let asks = fill::names(&json!([choice.tool, choice.with]));
            for name in &asks {
                assert!(known.contains(&name.as_str()), "{id}: no {{{name}}} yet");
            }
            known.push(&choice.id);
            names.extend(asks);
        }
        for name in &names {
            assert!(
                known.contains(&name.as_str()),
                "{id}: nothing is called {{{name}}}"
            );
        }
        for choice in choices {
            assert!(names.contains(&choice.id), "{id}: {} is unused", choice.id);
        }
        if app.saves() {
            let has = |wanted: &[&str]| names.iter().any(|name| wanted.contains(&name.as_str()));
            assert!(has(&["title", "title_html"]), "{id}: no {{title}}");
            assert!(has(&["link", "see", "see_html"]), "{id}: no {{see}}");
        }
        if let Some(about) = &app.about {
            let mut known = vec!["from".to_string()];
            let asks = |tool: &str, with: &Value| fill::names(&json!([tool, with]));
            for step in &about.first {
                for name in asks(&step.tool, &step.with) {
                    assert!(known.contains(&name), "{id}: no {{{name}}} yet");
                }
                known.extend(step.take.keys().cloned());
            }
            let mut about = Some(about);
            while let Some(asked) = about {
                let mut names = asks(&asked.tool, &asked.with);
                names.extend(asked.page.iter().flat_map(|page| fill::names(&json!(page))));
                for name in names {
                    assert!(known.contains(&name), "{id}: no {{{name}}}");
                }
                assert!(asked.title.is_some() || asked.amount.is_some(), "{id}");
                about = asked.or.as_deref();
            }
        }
    }
}

fn email() -> Email {
    Email {
        title: "Quote & plan + 10%".into(),
        text: "Line one\nkeep {link} and {team} as they are".into(),
        link: "nimbra://message/%3Ca@x.test%3E".into(),
        link_words: "View message".into(),
        from_name: "Ana".into(),
        from: "ana@example.com".into(),
    }
}

#[test]
fn an_emails_own_braces_stay_and_an_empty_field_is_left_out() {
    let with =
        json!({ "a": [{ "t": "{title}", "d": "{text}\n\n{link}", "p": "{project}" }], "n": 1 });
    let email = email();
    let filled = fill::fill(&with, &|name| email.field(name).unwrap_or_default());
    assert_eq!(
        filled,
        json!({ "a": [{
            "t": "Quote & plan + 10%",
            "d": "Line one\nkeep {link} and {team} as they are\n\nnimbra://message/%3Ca@x.test%3E",
        }], "n": 1 })
    );
}

#[test]
fn an_apps_link_carries_the_words_as_they_are() {
    let with = json!({ "title": "Quote & plan + 10%", "notes": "a b\nc" });
    assert_eq!(
        open_link("things:///add", &with).unwrap(),
        "things:///add?title=Quote%20%26%20plan%20%2B%2010%25&notes=a%20b%0Ac"
    );
}

/// An app on this machine: an MCP server, and who signs people in to it.
pub struct Fake {
    pub base: String,
    pub state: Arc<Mutex<State>>,
}

#[derive(Default)]
pub struct State {
    /// The access token taken now, and the refresh token.
    access: String,
    refresh: String,
    renewals: usize,
    challenge: String,
    /// What the tools were given.
    pub calls: Vec<Value>,
    /// What was asked of its API: the method and the path.
    pub asked: Vec<String>,
    /// Its second step says no.
    pub half: bool,
    pub refuses: bool,
    /// Another issuer than its own, in its metadata.
    pub impostor: bool,
}

impl Fake {
    pub fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let state = Arc::new(Mutex::new(State {
            access: "access-0".into(),
            refresh: "refresh-0".into(),
            ..State::default()
        }));
        let (at, kept) = (base.clone(), state.clone());
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                serve(stream, &at, &kept);
            }
        });
        Self { base, state }
    }

    fn server(&self) -> String {
        format!("{}/mcp", self.base)
    }

    pub fn app(&self) -> App {
        App {
            id: "fake".into(),
            name: "Fake".into(),
            makes: Makes::Issue,
            color: None,
            only: None,
            connect: Connect::Mcp(self.server()),
            save: serde_json::from_value(json!({
                "tools": ["old_name", "create_issue"],
                "with": { "title": "{title}", "body": "{link}", "team": "{team}" },
                "choices": [{ "id": "team", "tool": "list_teams", "items": "teams",
                              "value": "id", "name": "name", "needed": true }],
            }))
            .unwrap(),
            about: None,
        }
    }

    /// The same machine's API, with a token: a project's kinds depend on the project.
    pub fn chained(&self) -> App {
        let mut app: App = serde_json::from_value(json!({
            "name": "Chained", "makes": "task",
            "connect": { "api": { "at": self.base, "check": "GET /api/me", "page": "https://x.test" } },
            "save": {
                "tools": ["POST /api/projects/{project}/tasks"],
                "with": { "name": "{title}", "kind": "{kind}" },
                "then": { "tools": ["POST /api/notes"], "with": { "task": "{#made}", "text": "{text}" } },
                "choices": [
                    { "id": "project", "tool": "GET /api/projects", "items": "",
                      "value": "id", "name": "id", "needed": true },
                    { "id": "kind", "tool": "GET /api/kinds?of={project}", "items": "kinds",
                      "value": "id", "name": "id", "needed": true },
                ],
            },
            "about": {
                "first": [{ "tool": "GET /api/people?email={from}", "items": "people",
                            "take": { "person": "id", "live": "live" } }],
                "tool": "GET /api/deals?of={person}&live={live}", "items": "deals", "title": "{name}",
                "state": "state", "amount": { "value": "worth", "currency": "in" },
                "url": "url", "page": "https://app.example/people/{person}",
            },
        }))
        .unwrap();
        app.id = "chained".into();
        app
    }

    /// Signs in, the browser's part played here.
    fn sign_in(&self, vault: &Vault) -> Result<(), Fault> {
        let Start::Browser { url, sign_in } = SignIn::start(&self.server())? else {
            panic!("it asks for a sign-in");
        };
        let url = url::Url::parse(&url).unwrap();
        let query: BTreeMap<_, _> = url.query_pairs().into_owned().collect();
        assert_eq!(query["code_challenge_method"], "S256");
        assert_eq!(query["resource"], self.server());
        assert_eq!(query["scope"], "read write");
        self.state.lock().unwrap().challenge = query["code_challenge"].clone();
        let back = |tail: &str| format!("{}{tail}", query["redirect_uri"]);
        // Someone else's visit first, with another state: it changes nothing.
        let visits = [
            back("?code=stolen&state=other"),
            back(&format!(
                "?code=good&state={}&iss={}",
                query["state"], self.base
            )),
        ];
        std::thread::spawn(move || {
            for visit in visits {
                let _ = mcp::agent().get(&visit).call();
            }
        });
        vault.keep_grant("fake", sign_in.finish(&Cancel::new())?)
    }
}

fn serve(stream: TcpStream, base: &str, state: &Mutex<State>) {
    let mut reader = BufReader::new(&stream);
    let mut first = String::new();
    if reader.read_line(&mut first).unwrap_or(0) == 0 {
        return;
    }
    let path = first.split_whitespace().nth(1).unwrap_or("").to_string();
    let (mut length, mut bearer) = (0, String::new());
    loop {
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        let Some((name, value)) = line.trim().split_once(": ") else {
            break;
        };
        match name.to_ascii_lowercase().as_str() {
            "content-length" => length = value.parse().unwrap(),
            "authorization" => bearer = value.trim_start_matches("Bearer ").into(),
            _ => {}
        }
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).unwrap();
    let mut state = state.lock().unwrap();
    let mut extra = String::new();
    let mut kind = "application/json";
    let (status, answer) = match path.split('?').next().unwrap_or("") {
        "/.well-known/oauth-protected-resource/mcp" => (
            200,
            json!({ "resource": format!("{base}/mcp"), "authorization_servers": [base] })
                .to_string(),
        ),
        "/.well-known/oauth-authorization-server" => {
            let issuer = if state.impostor {
                "https://evil.example"
            } else {
                base
            };
            (
                200,
                json!({
                    "issuer": issuer,
                    "authorization_endpoint": format!("{base}/authorize"),
                    "token_endpoint": format!("{base}/token"),
                    "registration_endpoint": format!("{base}/register"),
                    "code_challenge_methods_supported": ["S256"],
                    "authorization_response_iss_parameter_supported": true,
                })
                .to_string(),
            )
        }
        "/register" => (201, json!({ "client_id": "me" }).to_string()),
        "/token" => {
            let form: BTreeMap<String, String> =
                url::form_urlencoded::parse(&body).into_owned().collect();
            let good = match form["grant_type"].as_str() {
                "authorization_code" => {
                    use base64::Engine as _;
                    use sha2::Digest as _;
                    let digest = sha2::Sha256::digest(form["code_verifier"].as_bytes());
                    let made = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(digest);
                    form["code"] == "good" && made == state.challenge
                }
                _ => form["refresh_token"] == state.refresh,
            };
            if good {
                state.renewals += 1;
                state.access = format!("access-{}", state.renewals);
                state.refresh = format!("refresh-{}", state.renewals);
                let tokens = json!({ "access_token": state.access,
                                     "refresh_token": state.refresh, "expires_in": 3600 });
                (200, tokens.to_string())
            } else {
                (400, json!({ "error": "invalid_grant" }).to_string())
            }
        }
        api if api.starts_with("/api/") => {
            let method = first.split_whitespace().next().unwrap_or("");
            state.asked.push(format!("{method} {path}"));
            let query = path.split_once('?').map_or("", |(_, query)| query);
            let of = query.split_once('=').map_or("", |(_, of)| of);
            if method == "POST" {
                state.calls.push(serde_json::from_slice(&body).unwrap());
            }
            if bearer != state.access {
                (401, String::new())
            } else {
                match api {
                    "/api/me" => (200, "{}".into()),
                    "/api/projects" => (200, json!([{ "id": "one" }, { "id": "two" }]).to_string()),
                    "/api/kinds" => {
                        let kinds = [format!("{of}-task"), format!("{of}-bug")];
                        let kinds = kinds.map(|id| json!({ "id": id }));
                        (200, json!({ "kinds": kinds }).to_string())
                    }
                    "/api/people" if ["ana%40example.com", "t1%40example.com"].contains(&of) => (
                        200,
                        json!({ "people": [{ "id": 5, "live": true }] }).to_string(),
                    ),
                    "/api/people" => (200, json!({ "people": [] }).to_string()),
                    "/api/deals" => {
                        let deal = json!({ "name": "Big deal", "state": "open", "worth": 1200.5,
                                           "in": "eur", "url": "https://app.example/deal" });
                        (200, json!({ "deals": [deal] }).to_string())
                    }
                    "/api/notes" if state.half => {
                        (422, json!({ "message": "Too long" }).to_string())
                    }
                    "/api/notes" => (201, "{}".into()),
                    _ => (
                        201,
                        json!({ "id": 12, "html_url": "https://app.example/12" }).to_string(),
                    ),
                }
            }
        }
        "/hook" if state.refuses => (500, String::new()),
        "/hook" => {
            state.calls.push(serde_json::from_slice(&body).unwrap());
            (200, String::new())
        }
        "/mcp" if bearer != state.access => {
            extra = format!(
                "WWW-Authenticate: Bearer resource_metadata=\"{base}/.well-known/oauth-protected-resource/mcp\", scope=\"read write\"\r\n"
            );
            (401, String::new())
        }
        "/mcp" => {
            let asked: Value = serde_json::from_slice(&body).unwrap();
            let result = match asked["method"].as_str().unwrap() {
                "initialize" => json!({ "protocolVersion": "2025-06-18" }),
                "tools/list" if asked["params"]["cursor"].is_null() => {
                    json!({ "tools": [{ "name": "list_teams" }], "nextCursor": "2" })
                }
                "tools/list" => json!({ "tools": [{ "name": "create_issue" }] }),
                "tools/call" if asked["params"]["name"] == "list_teams" => json!({
                    "content": [{ "type": "text",
                                  "text": "{\"teams\":[{\"id\":7,\"name\":\"Web\"}]}" }],
                }),
                "tools/call" if state.refuses => json!({
                    "isError": true, "content": [{ "type": "text", "text": "No such\nteam" }],
                }),
                "tools/call" => {
                    state.calls.push(asked["params"]["arguments"].clone());
                    json!({ "structuredContent": { "issue": { "url": "https://app.example/1" } } })
                }
                _ => Value::Null,
            };
            // Streamed, after a notice of the server's.
            kind = "text/event-stream";
            let notice = json!({ "jsonrpc": "2.0", "method": "notifications/message" });
            let reply = json!({ "jsonrpc": "2.0", "id": asked["id"], "result": result });
            (
                200,
                format!("data: {notice}\n\nevent: message\ndata: {reply}\n\n"),
            )
        }
        _ => (404, String::new()),
    };
    let _ = write!(
        &stream,
        "HTTP/1.1 {status} X\r\nContent-Type: {kind}\r\n{extra}Content-Length: {}\r\nConnection: close\r\n\r\n{answer}",
        answer.len()
    );
}

pub fn vault() -> Vault {
    Vault::on(Arc::new(Store::temp()))
}

fn team() -> BTreeMap<String, String> {
    BTreeMap::from([("team".to_string(), "7".to_string())])
}

#[test]
fn signs_in_lists_the_choices_and_saves_the_email() {
    let (fake, vault) = (Fake::start(), vault());
    let app = fake.app();
    assert_eq!(app.save(&email(), &team(), &vault), Err(Fault::SignedOut));
    fake.sign_in(&vault).unwrap();
    let picks = app
        .picks(&app.save.choices[0], &email(), &BTreeMap::new(), &vault)
        .unwrap();
    assert_eq!(
        picks,
        [Pick {
            value: "7".into(),
            name: "Web".into()
        }]
    );
    let saved = app.save(&email(), &team(), &vault).unwrap();
    assert_eq!(saved, Saved::There(Some("https://app.example/1".into())));
    assert_eq!(
        fake.state.lock().unwrap().calls,
        [json!({ "title": "Quote & plan + 10%", "team": "7",
                 "body": "nimbra://message/%3Ca@x.test%3E" })]
    );
}

#[test]
fn a_sign_in_that_ends_is_renewed_and_one_taken_back_is_forgotten() {
    let (fake, vault) = (Fake::start(), vault());
    fake.sign_in(&vault).unwrap();
    fake.state.lock().unwrap().access = "ended".into();
    assert!(fake.app().save(&email(), &team(), &vault).is_ok());
    assert_eq!(fake.state.lock().unwrap().renewals, 2);
    {
        let mut state = fake.state.lock().unwrap();
        state.access = "ended".into();
        state.refresh = "taken back".into();
    }
    let saved = fake.app().save(&email(), &team(), &vault);
    assert_eq!(saved, Err(Fault::SignedOut));
    assert!(!vault.has("fake"));
}

#[test]
fn a_renewal_brings_back_nothing_signed_out_meanwhile() {
    let (fake, vault) = (Fake::start(), vault());
    fake.sign_in(&vault).unwrap();
    let Some(vault::Kept::Grant(old)) = vault.kept("fake") else {
        panic!("signed in");
    };
    let new = old.renewed().unwrap();
    vault.leave("fake").unwrap();
    let late = vault.replace("fake", &old, Some(&new));
    assert_eq!(late, Err(Fault::SignedOut));
    assert!(!vault.has("fake"));
    // Nor does one that failed forget a newer sign-in.
    vault.keep_grant("fake", new.clone()).unwrap();
    assert!(vault.replace("fake", &old, None).is_err());
    assert!(vault.has("fake"));
}

#[test]
fn a_no_is_said_in_the_apps_words() {
    let (fake, vault) = (Fake::start(), vault());
    fake.sign_in(&vault).unwrap();
    fake.state.lock().unwrap().refuses = true;
    let saved = fake.app().save(&email(), &team(), &vault);
    assert_eq!(saved, Err(Fault::Refused("No such team".into())));
}

#[test]
fn an_impostor_signs_nobody_in() {
    let fake = Fake::start();
    fake.state.lock().unwrap().impostor = true;
    assert_eq!(SignIn::start(&fake.server()).err(), Some(Fault::BadAnswer));
}

#[test]
fn a_token_goes_to_no_other_server() {
    let (fake, vault) = (Fake::start(), vault());
    vault
        .keep_token("fake", "https://other.example/mcp", Key::new("access-0"))
        .unwrap();
    let app = fake.app();
    assert_eq!(app.save(&email(), &team(), &vault), Err(Fault::SignedOut));
    vault
        .keep_token("fake", &fake.server(), Key::new("access-0"))
        .unwrap();
    assert!(app.save(&email(), &team(), &vault).is_ok());
}

#[test]
fn a_webhook_gets_the_email_as_json() {
    let (fake, vault) = (Fake::start(), vault());
    let apps = every_app();
    let hook = apps.iter().find(|a| a.id == "webhook").unwrap();
    vault
        .keep_address("webhook", &format!("{}/hook", fake.base))
        .unwrap();
    let saved = hook.save(&email(), &BTreeMap::new(), &vault);
    assert_eq!(saved, Ok(Saved::There(None)));
    let sent = fake.state.lock().unwrap().calls[0].clone();
    // Nothing the panel does not show.
    assert_eq!(sent.as_object().unwrap().len(), 3);
}

/// An answer's fields and their kinds, without a word of what is in them.
fn shape(value: &Value) -> Value {
    match value {
        Value::Object(entries) => entries
            .iter()
            .map(|(key, value)| (key.clone(), shape(value)))
            .collect::<serde_json::Map<_, _>>()
            .into(),
        Value::Array(items) => json!([items.len(), items.first().map(shape)]),
        Value::String(_) => "text".into(),
        Value::Number(_) => "number".into(),
        other => other.clone(),
    }
}

/// Signs in to a real app in the browser, then asks it for its tools, its choices and what it
/// knows about `FROM`, to write or check its file. The sign-in is kept for this run alone.
/// Prints none of what the account has, and saves nothing there but with `SAVE=1`: a test
/// email, to delete there afterwards.
/// `APP=linear cargo test sign_in_for_real -- --ignored --nocapture`
#[test]
#[ignore = "signs in to a real app"]
fn sign_in_for_real() {
    let id = std::env::var("APP").expect("APP=linear");
    let apps = every_app();
    let app = apps.iter().find(|a| a.id == id).expect("an app's id");
    let Connect::Mcp(server) = &app.connect else {
        panic!("{id} has no MCP server");
    };
    let vault = vault();
    match SignIn::start(server).unwrap() {
        Start::Open => vault.keep_open(&app.id).unwrap(),
        Start::Browser { url, sign_in } => {
            println!("Open this in the browser:\n{url}");
            let grant = sign_in.finish(&Cancel::new()).unwrap();
            vault.keep_grant(&app.id, grant).unwrap();
        }
    }
    let mut client = vault.client(&app.id, server).unwrap();
    println!("tools: {:?}", client.tools().unwrap());
    println!("saves with: {:?}", client.first_of(&app.save.tools));
    for tool in client.described().unwrap() {
        if app.save.tools.iter().any(|name| tool["name"] == **name) {
            println!("{}: {}", tool["name"], tool["inputSchema"]);
        }
    }
    let mut email = email();
    email.from = std::env::var("FROM").unwrap_or(email.from);
    let forms = email.forms();
    let mut picked = BTreeMap::new();
    for choice in &app.save.choices {
        let picks = app.picks(choice, &email, &picked, &vault);
        println!("{}: {:?}", choice.id, picks.as_ref().map(Vec::len));
        let first = picks.ok().and_then(|picks| picks.into_iter().next());
        let Some(first) = first else {
            let field = |name: &str| app.field(name, &email, &forms, &picked);
            let with = given(&fill::fill(&choice.with, &field));
            let answer = client.call(&choice.tool, with);
            println!(
                "  answered {:?}",
                answer.map(|a| shape(&a.data).to_string())
            );
            break;
        };
        picked.insert(choice.id.clone(), first.value);
    }
    if app.about.is_some() {
        let facts = app.about(&email.from, &vault);
        println!(
            "about: {:?}",
            facts.map(|known| (known.facts.len(), known.page.is_some()))
        );
    }
    if std::env::var("SAVE").is_ok() {
        email.title = "Test Nimbra".into();
        email.text = "Créé par un test de Nimbra, à supprimer.".into();
        println!("saved: {:?}", app.save(&email, &picked, &vault));
    }
}

#[test]
fn the_link_reads_as_words_and_no_bracket_ends_it() {
    let mut email = email();
    let with = json!({ "d": "{text}\n\n{see}" });
    let written = |email: &Email| {
        let see = email.see();
        fill::fill(&with, &|name| if name == "see" { &see } else { "Hi" })["d"].clone()
    };
    assert_eq!(
        written(&email),
        "Hi\n\n[View message](nimbra://message/%3Ca@x.test%3E)"
    );
    email.link = "nimbra://message/a(1)@x".into();
    assert_eq!(
        written(&email),
        "Hi\n\n[View message](nimbra://message/a%281%29@x)"
    );
    // An email with no Message-ID has no link.
    email.link.clear();
    assert_eq!(written(&email), "Hi");
}

#[test]
fn a_webhook_is_added_by_its_address_and_forgotten() {
    let fake = Fake::start();
    let vault = vault();
    let address = format!("{}/hook?key=1", fake.base);
    let app = add(&address, &vault, &Cancel::new(), |_| panic!("no sign-in")).unwrap();
    assert!(fake.state.lock().unwrap().calls.is_empty(), "never tried");
    assert!(
        vault
            .apps()
            .iter()
            .any(|a| a.id == app.id && vault.ready(a))
    );
    // Its address is a secret: not with what the panel remembers.
    let kept = serde_json::to_string(&vault.habits()).unwrap();
    assert!(!kept.contains("key=1"), "{kept}");
    app.save(&email(), &BTreeMap::new(), &vault).unwrap();
    assert_eq!(fake.state.lock().unwrap().calls.len(), 1);
    vault.leave(&app.id).unwrap();
    assert!(!vault.has(&app.id));
    assert!(vault.apps().iter().all(|a| a.id != app.id));
}

#[test]
fn an_api_takes_a_token_that_works_and_what_was_picked_goes_in_its_path() {
    let (fake, vault) = (Fake::start(), vault());
    let app = fake.chained();
    let wrong = connect_with(&app, "wrong", &vault);
    assert_eq!(wrong, Err(Fault::BadToken));
    assert!(!vault.has("chained"));
    connect_with(&app, " access-0\n", &vault).unwrap();
    let mut picked = BTreeMap::from([("project".to_string(), "two".to_string())]);
    let kinds = app.picks(&app.save.choices[1], &email(), &picked, &vault);
    let kind = kinds.unwrap()[1].value.clone();
    assert_eq!(kind, "two-bug");
    picked.insert("kind".into(), kind);
    fake.state.lock().unwrap().asked.clear();
    let link = Some("https://app.example/12".to_string());
    let saved = app.save(&email(), &picked, &vault);
    assert_eq!(saved, Ok(Saved::There(link.clone())));
    {
        let state = fake.state.lock().unwrap();
        assert_eq!(
            state.asked,
            ["POST /api/projects/two/tasks", "POST /api/notes"]
        );
        assert_eq!(
            state.calls[0],
            json!({ "name": "Quote & plan + 10%", "kind": "two-bug" })
        );
        assert_eq!(state.calls[1]["task"], 12);
    }
    // Made without its text is made: an error would have it sent twice.
    fake.state.lock().unwrap().half = true;
    assert_eq!(app.save(&email(), &picked, &vault), Ok(Saved::Partly(link)));
    // What was picked never climbs out of its place.
    picked.insert("project".into(), "../../admin".into());
    fake.state.lock().unwrap().asked.clear();
    assert!(app.save(&email(), &picked, &vault).is_err());
    assert!(fake.state.lock().unwrap().asked.is_empty());
}

#[test]
fn what_an_app_knows_about_a_sender() {
    let (fake, vault) = (Fake::start(), vault());
    let app = fake.chained();
    connect_with(&app, "access-0", &vault).unwrap();
    assert_eq!(
        app.about("ana@example.com", &vault).unwrap(),
        Known {
            facts: vec![Fact {
                title: "Big deal".into(),
                state: Some(super::State::Doing),
                amount: Some(Money {
                    value: 1200.5,
                    currency: "EUR".into(),
                }),
                link: Some("https://app.example/deal".into()),
                ..Fact::default()
            }],
            page: Some("https://app.example/people/5".into()),
        }
    );
    assert_eq!(
        app.about("nobody@example.com", &vault),
        Ok(Known::default())
    );
}

#[test]
fn an_entry_that_only_looks_like_the_sender_is_left_out() {
    let about: About = serde_json::from_value(json!({
        "tool": "search", "items": "issues", "only": "text", "title": "{title}",
    }))
    .unwrap();
    assert!(about.is_on(
        &json!({ "text": "From Ana@Example.com" }),
        "ana@example.com"
    ));
    assert!(!about.is_on(
        &json!({ "text": "From ana@example.org" }),
        "ana@example.com"
    ));
    assert!(!about.is_on(&json!({}), "ana@example.com"));
    for (text, on) in [
        ("joana@example.com", false),
        ("jo.ana@example.com", false),
        ("ana@example.com.au", false),
        ("<ana@example.com>: hello", true),
        ("Write to ana@example.com.", true),
        ("joana@example.com, ana@example.com", true),
    ] {
        assert_eq!(
            about.is_on(&json!({ "text": text }), "ana@example.com"),
            on,
            "{text}"
        );
    }
}

#[test]
fn money_counts_its_own_coins() {
    let sum = |value, currency: &str| {
        let money = money(value, currency, true);
        (money.value, money.currency)
    };
    assert_eq!(sum(2900., "eur"), (29., "EUR".into()));
    assert_eq!(sum(2900., "jpy"), (2900., "JPY".into()));
    assert_eq!(money(12.5, "", false).value, 12.5);
}

/// Stripe's own file, on what its API answers.
#[test]
fn a_subscription_reads_as_stripe_has_it() {
    let app = apps().into_iter().find(|app| app.id == "stripe").unwrap();
    let about = app.about.as_ref().unwrap();
    let entry = |change: Value| {
        let mut entry = json!({
            "status": "active", "quantity": 3, "cancel_at_period_end": false,
            "plan": { "amount": 2900, "currency": "eur", "interval": "month",
                      "interval_count": 1, "product": { "name": "Team" } },
            "items": { "data": [{ "current_period_end": 1_800_000_000 }] },
            "latest_invoice": { "created": 1_797_000_000 },
        });
        for (key, value) in change.as_object().unwrap() {
            entry[key] = value.clone();
        }
        about.fact(&entry)
    };
    let fact = entry(json!({})).unwrap();
    assert!(fact.is_paid());
    assert_eq!(fact.title, "Team");
    assert_eq!(fact.amount.unwrap().value, 87.);
    assert_eq!(fact.every, Some(Every::Month));
    assert_eq!(fact.next, Some(1_800_000_000_000));
    // It ends then: nothing is paid.
    let ends = entry(json!({ "cancel_at_period_end": true })).unwrap();
    assert_eq!(ends.next, None);
    let late = entry(json!({ "status": "past_due" })).unwrap();
    assert_eq!(
        (late.state, late.last),
        (Some(super::State::Late), Some(1_797_000_000_000))
    );
    // Without a subscription, the last payment, by its amount.
    let charge = json!({ "amount": 10692, "currency": "usd", "created": 1, "status": "succeeded" });
    let paid = about.or.as_ref().unwrap().fact(&charge).unwrap();
    assert_eq!((paid.title.as_str(), paid.last), ("", Some(1000)));
    assert_eq!(paid.amount.unwrap().value, 106.92);
}

#[test]
fn what_was_made_opens_by_its_id_and_nothing_else() {
    let made = json!({ "tasks": [{ "id": "8Jx-2", "n": { "id": "no" } }] });
    let page = |made: &Value| page_at("https://app.example/task/{id}", |n| named(made, n));
    assert_eq!(
        page(&made).as_deref(),
        Some("https://app.example/task/8Jx-2")
    );
    assert_eq!(page(&json!({ "id": "../../admin?x=1" })), None);
    assert_eq!(page(&json!({ "title": "x" })), None);
}

#[test]
fn a_slack_webhook_pasted_as_another_app_is_slack() {
    let vault = vault();
    let app = add(
        "https://hooks.slack.com/services/T/B/x",
        &vault,
        &Cancel::new(),
        |_| panic!("no sign-in"),
    );
    assert_eq!(app.unwrap().id, "slack");
    assert!(vault.has("slack"));
}
