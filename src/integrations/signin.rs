//! Signing in to an app's MCP server through the browser (OAuth 2.1): the server says who
//! signs people in (RFC 9728 and 8414), Nimbra makes itself known there (RFC 7591, so it
//! needs no key of its own), and the browser comes back to a port on this computer.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use nimbra_core::signin_page::{self, Outcome};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use url::Url;

use super::Fault;
use super::mcp::{self, address, agent, body, failed, header, shown};
use crate::ai::model::Cancel;
use crate::ai::providers::Key;

/// How long the browser may take.
const PATIENCE: Duration = Duration::from_secs(300);
/// A sign-in this close to its end counts as over.
const MARGIN: u64 = 60;
const BACK: &str = "/callback";

/// A sign-in that worked, as it is kept.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Grant {
    /// The server it is for: its tokens go to no other.
    server: String,
    resource: String,
    token_endpoint: String,
    client: String,
    access: Key,
    refresh: Option<Key>,
    /// When it runs out, in seconds since 1970, if the app said.
    ends: Option<u64>,
}

impl Grant {
    pub fn is_for(&self, server: &str) -> bool {
        self.server == server
    }

    pub fn access(&self) -> Key {
        self.access.clone()
    }

    pub fn has_run_out(&self) -> bool {
        self.ends.is_some_and(|ends| now() + MARGIN >= ends)
    }

    /// The same sign-in with new tokens. `SignedOut` when the app no longer takes it.
    pub fn renewed(&self) -> Result<Grant, Fault> {
        let refresh = self.refresh.as_ref().ok_or(Fault::SignedOut)?;
        let form = [
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh.expose()),
            ("client_id", self.client.as_str()),
            ("resource", self.resource.as_str()),
        ];
        let mut new = self.clone();
        new.take(ask_tokens(&self.token_endpoint, &form)?);
        Ok(new)
    }

    fn take(&mut self, tokens: Tokens) {
        self.access = tokens.access_token;
        // An app that gives no new one keeps the old.
        self.refresh = tokens
            .refresh_token
            .filter(|t| !t.is_empty())
            .or(self.refresh.take());
        self.ends = tokens.expires_in.map(|left| now().saturating_add(left));
    }
}

fn now() -> u64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map_or(0, |d| d.as_secs())
}

#[derive(Deserialize)]
struct Tokens {
    access_token: Key,
    #[serde(default)]
    refresh_token: Option<Key>,
    #[serde(default)]
    expires_in: Option<u64>,
}

fn ask_tokens(endpoint: &str, form: &[(&str, &str)]) -> Result<Tokens, Fault> {
    let response = agent()
        .post(address(endpoint)?.as_str())
        .header("Accept", "application/json")
        .send_form(form.iter().copied())
        .map_err(failed)?;
    let status = response.status().as_u16();
    if status >= 500 {
        return Err(Fault::Unreachable);
    }
    let answer = body(response)?;
    match answer["error"].as_str() {
        Some("invalid_grant" | "invalid_client") => return Err(Fault::SignedOut),
        Some(error) => return Err(Fault::Refused(shown(error))),
        None if status >= 400 => return Err(Fault::Refused(format!("HTTP {status}"))),
        None => {}
    }
    let tokens: Tokens = serde_json::from_value(answer).map_err(|_| Fault::BadAnswer)?;
    if tokens.access_token.is_empty() {
        return Err(Fault::BadAnswer);
    }
    Ok(tokens)
}

/// Who signs people in for a server.
#[derive(Debug)]
struct Door {
    resource: String,
    scope: Option<String>,
    issuer: String,
    authorize: Url,
    tokens: Url,
    register: Option<Url>,
    /// Whether it promises to say who it is when the browser comes back (RFC 9207).
    names_itself: bool,
}

/// `None` when the server asks for no sign-in.
fn door(server: &str) -> Result<Option<Door>, Fault> {
    let server = address(server)?;
    let knock = json!({
        "jsonrpc": "2.0", "id": 1, "method": "initialize",
        "params": {
            "protocolVersion": "2025-06-18", "capabilities": {},
            "clientInfo": { "name": "Nimbra", "version": env!("CARGO_PKG_VERSION") },
        },
    });
    let response = agent()
        .post(server.as_str())
        .header("Accept", "application/json, text/event-stream")
        .send_json(knock)
        .map_err(failed)?;
    match response.status().as_u16() {
        200..=299 => return Ok(None),
        401 => {}
        status => return Err(Fault::Refused(format!("HTTP {status}"))),
    }
    let says = header(&response, "www-authenticate").unwrap_or_default();
    let about = match param(&says, "resource_metadata") {
        Some(at) => address(&at)?,
        None => well_known(&server, "oauth-protected-resource"),
    };
    // Only the server speaks for itself.
    if about.origin() != server.origin() {
        return Err(Fault::BadAnswer);
    }
    let about = get(&about)?.ok_or(Fault::NeedsToken)?;
    let resource = about["resource"].as_str().ok_or(Fault::BadAnswer)?;
    if address(resource)?.origin() != server.origin() {
        return Err(Fault::BadAnswer);
    }
    let issuer = about["authorization_servers"][0]
        .as_str()
        .ok_or(Fault::NeedsToken)?;
    let at = address(issuer)?;
    let found = match get(&well_known(&at, "oauth-authorization-server"))? {
        Some(found) => found,
        None => get(&well_known(&at, "openid-configuration"))?.ok_or(Fault::NeedsToken)?,
    };
    let named = found["issuer"].as_str().unwrap_or_default();
    if named.trim_end_matches('/') != issuer.trim_end_matches('/') {
        return Err(Fault::BadAnswer);
    }
    let endpoint = |name: &str| found[name].as_str().map(address).transpose();
    // Without S256 the code could be taken on its way back.
    let guarded = found["code_challenge_methods_supported"]
        .as_array()
        .is_some_and(|methods| methods.iter().any(|m| m == "S256"));
    if !guarded {
        return Err(Fault::NeedsToken);
    }
    Ok(Some(Door {
        resource: resource.to_string(),
        scope: param(&says, "scope").or_else(|| scopes(&about["scopes_supported"])),
        issuer: named.to_string(),
        authorize: endpoint("authorization_endpoint")?.ok_or(Fault::BadAnswer)?,
        tokens: endpoint("token_endpoint")?.ok_or(Fault::BadAnswer)?,
        register: endpoint("registration_endpoint")?,
        names_itself: found["authorization_response_iss_parameter_supported"] == true,
    }))
}

fn scopes(list: &Value) -> Option<String> {
    let names: Vec<&str> = list.as_array()?.iter().filter_map(Value::as_str).collect();
    (!names.is_empty()).then(|| names.join(" "))
}

/// The JSON at `url`, or `None` when there is none.
fn get(url: &Url) -> Result<Option<Value>, Fault> {
    let response = agent()
        .get(url.as_str())
        .header("Accept", "application/json")
        .call()
        .map_err(failed)?;
    match response.status().as_u16() {
        200..=299 => body(response).map(Some),
        500.. => Err(Fault::Unreachable),
        _ => Ok(None),
    }
}

/// `https://host/a/b` to `https://host/.well-known/<name>/a/b`.
fn well_known(of: &Url, name: &str) -> Url {
    let mut url = of.clone();
    let path = of.path().trim_end_matches('/');
    url.set_path(&format!("/.well-known/{name}{path}"));
    url
}

/// `name="value"` in a `WWW-Authenticate` header.
fn param(header: &str, name: &str) -> Option<String> {
    let start = header.match_indices(name).find_map(|(at, _)| {
        let before = header[..at].chars().next_back();
        let rest = header[at + name.len()..].strip_prefix("=\"")?;
        before.is_none_or(|c| c == ' ' || c == ',').then_some(rest)
    })?;
    Some(start[..start.find('"')?].to_string())
}

/// What starting to sign in gives.
pub enum Start {
    /// The server asks for no sign-in.
    Open,
    /// `url` is for the browser; then `SignIn::finish`.
    Browser { url: String, sign_in: Box<SignIn> },
}

/// A sign-in the browser is on, waited for on a port of this computer.
pub struct SignIn {
    listener: TcpListener,
    server: String,
    door: Door,
    client: String,
    redirect: String,
    state: String,
    verifier: String,
}

impl SignIn {
    /// Blocking.
    pub fn start(server: &str) -> Result<Start, Fault> {
        let Some(door) = door(server)? else {
            return Ok(Start::Open);
        };
        let register = door.register.clone().ok_or(Fault::NeedsToken)?;
        let listener =
            TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).map_err(|_| Fault::Unreachable)?;
        listener
            .set_nonblocking(true)
            .map_err(|_| Fault::Unreachable)?;
        let port = listener
            .local_addr()
            .map_err(|_| Fault::Unreachable)?
            .port();
        let redirect = format!("http://127.0.0.1:{port}{BACK}");
        let client = make_known(&register, &redirect, door.scope.as_deref())?;
        let sign_in = Box::new(Self {
            listener,
            server: server.to_string(),
            client,
            redirect,
            state: random()?,
            verifier: random()?,
            door,
        });
        Ok(Start::Browser {
            url: sign_in.url(),
            sign_in,
        })
    }

    fn url(&self) -> String {
        let mut url = self.door.authorize.clone();
        let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(self.verifier.as_bytes()));
        let mut query = url.query_pairs_mut();
        query
            .append_pair("response_type", "code")
            .append_pair("client_id", &self.client)
            .append_pair("redirect_uri", &self.redirect)
            .append_pair("state", &self.state)
            .append_pair("code_challenge", &challenge)
            .append_pair("code_challenge_method", "S256")
            .append_pair("resource", &self.door.resource);
        if let Some(scope) = &self.door.scope {
            query.append_pair("scope", scope);
        }
        drop(query);
        url.into()
    }

    /// Waits for the browser, then gets the tokens. Blocking, until `cancel`.
    pub fn finish(self, cancel: &Cancel) -> Result<Grant, Fault> {
        let code = self.wait(cancel)?;
        let form = [
            ("grant_type", "authorization_code"),
            ("code", code.as_str()),
            ("redirect_uri", self.redirect.as_str()),
            ("client_id", self.client.as_str()),
            ("code_verifier", self.verifier.as_str()),
            ("resource", self.door.resource.as_str()),
        ];
        let tokens = ask_tokens(self.door.tokens.as_str(), &form)?;
        let mut grant = Grant {
            server: self.server,
            resource: self.door.resource,
            token_endpoint: self.door.tokens.into(),
            client: self.client,
            access: Key::default(),
            refresh: None,
            ends: None,
        };
        grant.take(tokens);
        Ok(grant)
    }

    fn wait(&self, cancel: &Cancel) -> Result<String, Fault> {
        let started = Instant::now();
        while started.elapsed() < PATIENCE {
            if cancel.is_cancelled() {
                return Err(Fault::Cancelled);
            }
            match self.listener.accept() {
                Ok((stream, _)) => {
                    if let Some(result) = self.answer(&stream) {
                        return result;
                    }
                }
                Err(_) => std::thread::sleep(Duration::from_millis(100)),
            }
        }
        Err(Fault::TimedOut)
    }

    /// Answers one visit to the port. `None` when it is not the sign-in coming back.
    fn answer(&self, stream: &TcpStream) -> Option<Result<String, Fault>> {
        stream.set_nonblocking(false).ok()?;
        stream.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
        let mut line = String::new();
        BufReader::new(stream.take(8 * 1024))
            .read_line(&mut line)
            .ok()?;
        let result = self.back(&line);
        match &result {
            Some(Ok(_)) => page(stream, "200 OK", &signin_page::html(Outcome::Connected)),
            Some(Err(_)) => page(stream, "200 OK", &signin_page::html(Outcome::Cancelled)),
            None => page(stream, "404 Not Found", ""),
        }
        result
    }

    /// The code in a request line (`GET /callback?code=…&state=… HTTP/1.1`).
    fn back(&self, line: &str) -> Option<Result<String, Fault>> {
        let target = line.strip_prefix("GET ")?.split_whitespace().next()?;
        let url = Url::parse(&format!("http://127.0.0.1{target}")).ok()?;
        let param = |name: &str| {
            let mut pairs = url.query_pairs();
            let value = pairs.find(|(key, _)| key == name)?.1.into_owned();
            (!value.is_empty()).then_some(value)
        };
        if url.path() != BACK || param("state").as_deref() != Some(&self.state) {
            return None;
        }
        // From another than the one asked: the code is not for it to have.
        let named = match param("iss") {
            Some(iss) => iss == self.door.issuer,
            None => !self.door.names_itself,
        };
        if !named {
            return Some(Err(Fault::BadAnswer));
        }
        Some(match (param("error"), param("code")) {
            (Some(error), _) if error == "access_denied" => Err(Fault::Cancelled),
            (Some(error), _) => Err(Fault::Refused(shown(&error))),
            (None, Some(code)) => Ok(code),
            (None, None) => Err(Fault::BadAnswer),
        })
    }
}

/// Registers Nimbra with who signs people in, for a sign-in that comes back to `redirect`.
fn make_known(register: &Url, redirect: &str, scope: Option<&str>) -> Result<String, Fault> {
    let mut about = json!({
        "client_name": "Nimbra",
        "client_uri": "https://nimbra.me",
        "redirect_uris": [redirect],
        "grant_types": ["authorization_code", "refresh_token"],
        "response_types": ["code"],
        "token_endpoint_auth_method": "none",
    });
    if let Some(scope) = scope {
        about["scope"] = scope.into();
    }
    let response = agent()
        .post(register.as_str())
        .header("Accept", "application/json")
        .send_json(about)
        .map_err(failed)?;
    match response.status().as_u16() {
        200..=299 => {}
        500.. => return Err(Fault::Unreachable),
        _ => return Err(Fault::NeedsToken),
    }
    let answer = mcp::body(response)?;
    let id = answer["client_id"].as_str().filter(|id| !id.is_empty());
    id.map(str::to_string).ok_or(Fault::BadAnswer)
}

fn random() -> Result<String, Fault> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|_| Fault::NotKept)?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

fn page(mut stream: &TcpStream, status: &str, html: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\n\
         Content-Length: {}\r\nCache-Control: no-store\r\nContent-Security-Policy: {}\r\n\
         X-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\n\
         Connection: close\r\n\r\n{html}",
        html.len(),
        signin_page::POLICY,
    );
}
