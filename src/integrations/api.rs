//! An app reached by its own web API with a token the person pastes, for one whose MCP server
//! signs in only the apps registered with it. A "tool" is a method and a path:
//! `POST /repos/{repo}/issues`. The token goes to that API's address alone.

use serde::Deserialize;
use serde_json::Value;
use url::Url;

use super::mcp::{self, Answer, address, agent, failed, shown};
use super::{Fault, fill};
use crate::ai::providers::Key;

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApiAt {
    /// Its address, that every path follows.
    pub at: String,
    /// The header the token goes in.
    #[serde(default = "authorization")]
    header: String,
    /// What comes before it there.
    #[serde(default = "bearer")]
    before: String,
    /// What is asked once to see that a token works.
    pub check: String,
    /// Where the person makes one.
    pub page: String,
    /// What it has to allow, as the app names it there.
    #[serde(default)]
    pub needs: Option<String>,
}

fn authorization() -> String {
    "Authorization".into()
}

fn bearer() -> String {
    "Bearer ".into()
}

pub struct Api {
    api: ApiAt,
    token: Key,
}

impl Api {
    pub fn new(api: &ApiAt, token: Key) -> Self {
        Self {
            api: api.clone(),
            token,
        }
    }

    /// Whether the token is taken.
    pub fn check(&self) -> Result<(), Fault> {
        self.call(&self.api.check, Value::Null, &|_| "").map(|_| ())
    }

    /// `tool`'s path filled in with `field`, then asked: `with` is its body, or its query for
    /// a `GET`.
    pub fn call<'a>(
        &self,
        tool: &str,
        with: Value,
        field: &dyn Fn(&str) -> &'a str,
    ) -> Result<Answer, Fault> {
        let (method, path) = tool.split_once(' ').ok_or(Fault::NoTool)?;
        let url = self.url(path, field)?;
        let agent = agent();
        let sent = format!("{}{}", self.api.before, self.token.expose());
        let response = if method == "GET" {
            let mut url = url;
            for (key, value) in with.as_object().into_iter().flatten() {
                if let Some(value) = super::words(value) {
                    url.query_pairs_mut().append_pair(key, &value);
                }
            }
            agent
                .get(url.as_str())
                .header(&self.api.header, &sent)
                .header("Accept", "application/json")
                .call()
        } else {
            agent
                .post(url.as_str())
                .header(&self.api.header, &sent)
                .header("Accept", "application/json")
                .send_json(with)
        }
        .map_err(failed)?;
        let status = response.status().as_u16();
        if status == 401 {
            return Err(Fault::SignedOut);
        }
        let data = mcp::body(response);
        if !(200..=299).contains(&status) {
            let why = data.as_ref().ok().and_then(why).map(|why| shown(&why));
            return Err(Fault::Refused(
                why.unwrap_or_else(|| format!("HTTP {status}")),
            ));
        }
        // Made, even when what it answered cannot be read.
        let data = match data {
            Err(_) if method != "GET" => Value::Null,
            data => data?,
        };
        Ok(Answer {
            data,
            text: String::new(),
        })
    }

    fn url<'a>(&self, path: &str, field: &dyn Fn(&str) -> &'a str) -> Result<Url, Fault> {
        let base = address(&self.api.at)?;
        let (path, query) = path.split_once('?').unwrap_or((path, ""));
        let mut url = base.clone();
        {
            let mut parts = url.path_segments_mut().map_err(|()| Fault::BadAddress)?;
            parts.pop_if_empty();
            for part in path.trim_start_matches('/').split('/') {
                // "owner/name" is two parts; none may climb out of the API.
                for part in fill::string(part, field).split('/') {
                    if part.is_empty() || part.chars().all(|c| c == '.') {
                        return Err(Fault::BadAnswer);
                    }
                    parts.push(part);
                }
            }
        }
        for (key, value) in url::form_urlencoded::parse(query.as_bytes()) {
            let value = fill::string(&value, field);
            url.query_pairs_mut().append_pair(&key, &value);
        }
        Ok(url)
    }
}

/// Why it said no, where these APIs say it.
fn why(data: &Value) -> Option<String> {
    let first = &data["errors"][0];
    [
        &first["message"],
        &data["message"],
        &data["error"],
        &data["error"]["message"],
    ]
    .iter()
    .find_map(|said| said.as_str())
    .map(str::to_string)
}
