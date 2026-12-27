//! A small MCP client over HTTP: enough to ask a server for its tools and call one. Blocking,
//! on the app's own HTTPS (`crate::http`), so it brings no other HTTP client in. HTTPS only,
//! or this machine, and no redirect is followed: a token never goes to another host.

use std::io::{BufReader, Read};
use std::time::Duration;

use serde_json::{Value, json};
use url::Url;

use super::Fault;
use crate::ai::http::endpoint;
use crate::ai::model::{AiError, Cancel};
use crate::ai::providers::Key;
use crate::ai::stream;

/// The version asked for; the server may answer with another, used from then on.
const VERSION: &str = "2025-06-18";
const CONNECT: Duration = Duration::from_secs(10);
/// The longest an app may take to answer.
const ANSWER: Duration = Duration::from_secs(60);
/// The most read of an answer.
const MOST_BYTES: u64 = 8 << 20;
/// The most pages of tools asked for: a server that never ends its list is left there.
const MOST_PAGES: usize = 20;
/// The longest of an app's own words shown, in characters.
const MOST_SHOWN: usize = 200;

pub type Response = ureq::http::Response<ureq::Body>;

/// Reports every status as an answer: a 401 says where to sign in.
pub fn agent() -> ureq::Agent {
    crate::http::agent(
        crate::http::settings()
            .max_redirects(0)
            .max_redirects_will_error(false)
            .http_status_as_error(false)
            .timeout_connect(Some(CONNECT))
            .timeout_global(Some(ANSWER))
            .user_agent(concat!("Nimbra/", env!("CARGO_PKG_VERSION")))
            .build(),
    )
}

pub fn failed(error: ureq::Error) -> Fault {
    match crate::ai::http::failed(error) {
        AiError::TimedOut => Fault::TimedOut,
        AiError::BadEndpoint => Fault::BadAddress,
        _ => Fault::Unreachable,
    }
}

pub fn address(text: &str) -> Result<Url, Fault> {
    endpoint(text).map_err(|_| Fault::BadAddress)
}

/// The JSON of an answer, whatever its status.
pub fn body(response: Response) -> Result<Value, Fault> {
    let reader = response.into_body().into_reader().take(MOST_BYTES);
    serde_json::from_reader(reader).map_err(|_| Fault::BadAnswer)
}

/// Sends `value` to a webhook, whose address may have a query (Make's and n8n's can).
pub fn post_json(to: &str, value: &Value) -> Result<(), Fault> {
    let mut plain = Url::parse(to.trim()).map_err(|_| Fault::BadAddress)?;
    plain.set_query(None);
    address(plain.as_str())?;
    let response = agent().post(to.trim()).send_json(value).map_err(failed)?;
    match response.status().as_u16() {
        200..=299 => Ok(()),
        status => Err(Fault::Refused(format!("HTTP {status}"))),
    }
}

/// What a tool answered.
#[derive(Debug)]
pub struct Answer {
    /// Its data: what it gave as such, or its text read as JSON.
    pub data: Value,
    pub text: String,
}

impl Answer {
    /// The address of what was made: the first `url` in the data, or the first web address
    /// in the text.
    pub fn link(&self) -> Option<String> {
        first_url(&self.data).or_else(|| {
            self.text
                .split(|c: char| c.is_whitespace() || "()<>[]\"'".contains(c))
                .find_map(web)
        })
    }
}

fn first_url(data: &Value) -> Option<String> {
    match data {
        // The page to read before the API's own address.
        Value::Object(entries) => [
            "html_url",
            "permalink_url",
            "task_url",
            "web_url",
            "webUrl",
            "url",
        ]
        .iter()
        .find_map(|key| entries.get(*key).and_then(Value::as_str).and_then(web))
        .or_else(|| entries.values().find_map(first_url)),
        Value::Array(items) => items.iter().find_map(first_url),
        _ => None,
    }
}

/// Only a web address: an app's answer never opens anything else.
pub fn web(text: &str) -> Option<String> {
    let url = Url::parse(text).ok()?;
    (url.scheme() == "https" && url.host().is_some()).then(|| url.into())
}

/// Words from an app, short and on one line.
pub fn shown(text: &str) -> String {
    let line: String = text
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(MOST_SHOWN)
        .collect();
    line.trim().to_string()
}

/// A conversation with a server, open (`Client::open`).
pub struct Client {
    server: Url,
    token: Option<Key>,
    agent: ureq::Agent,
    session: Option<String>,
    version: Option<String>,
    asked: u64,
}

impl Client {
    /// Connects to the server at `server`. `SignedOut` when it does not take `token`.
    pub fn open(server: &str, token: Option<Key>) -> Result<Self, Fault> {
        let mut client = Self {
            server: address(server)?,
            token,
            agent: agent(),
            session: None,
            version: None,
            asked: 0,
        };
        let hello = client.ask(
            "initialize",
            json!({
                "protocolVersion": VERSION,
                "capabilities": {},
                "clientInfo": { "name": "Nimbra", "version": env!("CARGO_PKG_VERSION") },
            }),
        )?;
        client.version = hello["protocolVersion"].as_str().map(str::to_string);
        client.send(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }))?;
        Ok(client)
    }

    /// The server's tools, as it describes them.
    pub fn described(&mut self) -> Result<Vec<Value>, Fault> {
        let mut all = Vec::new();
        let mut cursor = Value::Null;
        for _ in 0..MOST_PAGES {
            let with = if cursor.is_null() {
                json!({})
            } else {
                json!({ "cursor": cursor })
            };
            let page = self.ask("tools/list", with)?;
            let tools = page["tools"].as_array().ok_or(Fault::BadAnswer)?;
            all.extend(tools.iter().cloned());
            cursor = page["nextCursor"].clone();
            if cursor.is_null() {
                break;
            }
        }
        Ok(all)
    }

    /// The names of the server's tools.
    pub fn tools(&mut self) -> Result<Vec<String>, Fault> {
        Ok(self
            .described()?
            .iter()
            .filter_map(|tool| Some(tool["name"].as_str()?.to_string()))
            .collect())
    }

    /// The first of `wanted` the server has.
    pub fn first_of(&mut self, wanted: &[String]) -> Result<String, Fault> {
        let has = self.tools()?;
        let found = wanted.iter().find(|tool| has.contains(tool));
        found.cloned().ok_or(Fault::NoTool)
    }

    pub fn call(&mut self, tool: &str, with: Value) -> Result<Answer, Fault> {
        let result = self.ask("tools/call", json!({ "name": tool, "arguments": with }))?;
        let text = result["content"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|part| part["text"].as_str())
            .collect::<Vec<_>>()
            .join("\n");
        if result["isError"].as_bool() == Some(true) {
            return Err(Fault::Refused(shown(&text)));
        }
        let data = match &result["structuredContent"] {
            Value::Null => serde_json::from_str(&text).unwrap_or_default(),
            data => data.clone(),
        };
        Ok(Answer { data, text })
    }

    /// One request, and the result it is answered with.
    fn ask(&mut self, method: &str, params: Value) -> Result<Value, Fault> {
        self.asked += 1;
        let id = self.asked;
        let response = self.send(&json!({
            "jsonrpc": "2.0", "id": id, "method": method, "params": params,
        }))?;
        if let Some(session) = header(&response, "mcp-session-id") {
            self.session = Some(session);
        }
        let streamed =
            header(&response, "content-type").is_some_and(|k| k.starts_with("text/event-stream"));
        let answer = if streamed {
            answer_in(response, id)?
        } else {
            body(response)?
        };
        if let Some(error) = answer.get("error") {
            let said = error["message"].as_str().unwrap_or_default();
            return Err(Fault::Refused(shown(said)));
        }
        answer.get("result").cloned().ok_or(Fault::BadAnswer)
    }

    fn send(&self, message: &Value) -> Result<Response, Fault> {
        let mut call = self
            .agent
            .post(self.server.as_str())
            .header("Accept", "application/json, text/event-stream");
        if let Some(token) = &self.token {
            call = call.header("Authorization", &format!("Bearer {}", token.expose()));
        }
        if let Some(session) = &self.session {
            call = call.header("Mcp-Session-Id", session);
        }
        if let Some(version) = &self.version {
            call = call.header("MCP-Protocol-Version", version);
        }
        let response = call.send_json(message).map_err(failed)?;
        match response.status().as_u16() {
            200..=299 => Ok(response),
            401 => Err(Fault::SignedOut),
            status => Err(Fault::Refused(format!("HTTP {status}"))),
        }
    }
}

pub fn header(response: &Response, name: &str) -> Option<String> {
    let value = response.headers().get(name)?.to_str().ok()?;
    Some(value.to_string())
}

/// The answer to request `id` in a stream of events, past the server's notices.
fn answer_in(response: Response, id: u64) -> Result<Value, Fault> {
    let reader = response.into_body().into_reader().take(MOST_BYTES);
    let mut reader = BufReader::new(reader);
    let mut event = String::new();
    let mut found = None;
    let read = stream::lines(&mut reader, &Cancel::new(), &mut |line| {
        if let Some(data) = stream::sse_data(line) {
            event.push_str(data);
            event.push('\n');
            return Ok(true);
        }
        // A blank line ends an event.
        if line.is_empty() {
            found = message(&event, id);
            event.clear();
        }
        Ok(found.is_none())
    });
    match found.or_else(|| message(&event, id)) {
        Some(answer) => Ok(answer),
        None => Err(match read {
            Err(AiError::TimedOut) => Fault::TimedOut,
            Err(AiError::Unreachable) => Fault::Unreachable,
            _ => Fault::BadAnswer,
        }),
    }
}

fn message(event: &str, id: u64) -> Option<Value> {
    let message: Value = serde_json::from_str(event).ok()?;
    (message["id"].as_u64() == Some(id)).then_some(message)
}
