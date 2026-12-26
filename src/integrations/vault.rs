//! The sign-ins to the apps, in the encrypted store (its key in the system keychain), like
//! AI's keys. Blocking: never on the main thread.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use nimbra_core::store::Store;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::api::Api;
use super::mcp::{Answer, Client};
use super::signin::Grant;
use super::{App, Connect, Fault};
use crate::ai::providers::Key;

/// What is kept for an app.
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Kept {
    /// Signed in through the browser.
    Grant(Grant),
    /// A token the person pasted, for the server at `server` and no other.
    Token { server: String, token: Key },
    /// A webhook's address: whoever has it can post there, so it is kept as a secret too.
    Address(Key),
    /// A server that asks for no sign-in.
    Nothing,
}

/// What the panel remembers, beside the sign-ins.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Habits {
    /// The app last used: the one with a button.
    pub last: Option<String>,
    /// What was last picked in each app, by the choices' ids.
    pub picked: BTreeMap<String, BTreeMap<String, String>>,
    /// The apps added by their address, by id, each as a file of `integrations/` has it. A
    /// webhook's address is not in it: it is kept as a sign-in.
    pub added: BTreeMap<String, Value>,
    /// Whether the apps are never asked what they know about an email's sender.
    pub no_senders: bool,
}

/// Where the habits are kept. No app is called this: ids are files' names or `added-…`. The
/// store takes letters, digits, `-` and `_` alone.
const HABITS: &str = "_habits";

/// An app being asked for things, either way it is.
pub enum Session {
    Mcp(Client),
    Api(Api),
}

impl Session {
    /// The first of `tools` it has, called with `with`; `field` fills in an API's path.
    pub fn call<'a>(
        &mut self,
        tools: &[String],
        with: Value,
        field: &dyn Fn(&str) -> &'a str,
    ) -> Result<Answer, Fault> {
        match self {
            Session::Mcp(client) => {
                // One name needs no list: the server says it when it has no such tool.
                let tool = match tools {
                    [only] => only.clone(),
                    _ => client.first_of(tools)?,
                };
                client.call(&tool, with)
            }
            Session::Api(api) => api.call(tools.first().ok_or(Fault::NoTool)?, with, field),
        }
    }
}

pub struct Vault {
    store: Arc<Store>,
    /// Held while a sign-in is renewed: a refresh token works once, for one renewal.
    renewing: Mutex<()>,
    /// Held while a sign-in is written or forgotten.
    writing: Mutex<()>,
    /// Held while the habits are changed.
    changing: Mutex<()>,
}

impl Vault {
    #[cfg_attr(test, allow(dead_code))]
    pub fn open() -> Result<Self, Fault> {
        let store = Store::open_shared("integrations").map_err(|_| Fault::NotKept)?;
        Ok(Self::on(Arc::new(store)))
    }

    pub fn on(store: Arc<Store>) -> Self {
        Self {
            store,
            renewing: Mutex::new(()),
            writing: Mutex::new(()),
            changing: Mutex::new(()),
        }
    }

    pub fn has(&self, app: &str) -> bool {
        self.kept(app).is_some()
    }

    pub fn keep_grant(&self, app: &str, grant: Grant) -> Result<(), Fault> {
        self.keep(app, &Kept::Grant(grant))
    }

    pub fn keep_token(&self, app: &str, server: &str, token: Key) -> Result<(), Fault> {
        let server = server.to_string();
        self.keep(app, &Kept::Token { server, token })
    }

    pub fn keep_address(&self, app: &str, address: &str) -> Result<(), Fault> {
        self.keep(app, &Kept::Address(Key::new(address)))
    }

    pub fn keep_open(&self, app: &str) -> Result<(), Fault> {
        self.keep(app, &Kept::Nothing)
    }

    pub fn forget(&self, app: &str) {
        let _one = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        self.store.remove(app);
    }

    /// Signs out of `app` for good: nothing of it is kept.
    pub fn leave(&self, app: &str) -> Result<(), Fault> {
        self.forget(app);
        self.change(|habits| {
            habits.picked.remove(app);
            habits.added.remove(app);
            if habits.last.as_deref() == Some(app) {
                habits.last = None;
            }
        })
    }

    pub fn habits(&self) -> Habits {
        self.store.load(HABITS).unwrap_or_default()
    }

    /// Whether the apps may be asked about senders: not when what was chosen is there but
    /// cannot be read.
    pub fn asks_senders(&self) -> bool {
        match self.store.load::<Habits>(HABITS) {
            Some(habits) => !habits.no_senders,
            None => !self.store.names(HABITS).iter().any(|name| name == HABITS),
        }
    }

    pub fn change(&self, change: impl FnOnce(&mut Habits)) -> Result<(), Fault> {
        let _one = self.changing.lock().unwrap_or_else(PoisonError::into_inner);
        let mut habits = self.habits();
        change(&mut habits);
        self.store.save(HABITS, &habits).map_err(|_| Fault::NotKept)
    }

    /// The apps there are: Nimbra's, then the ones added here.
    pub fn apps(&self) -> Vec<Arc<App>> {
        let mut apps = super::apps();
        let added = self.habits().added;
        apps.extend(
            added
                .iter()
                .filter_map(|(id, app)| super::read(id, &app.to_string()).ok())
                .map(Arc::new),
        );
        apps
    }

    /// Whether `app` can be sent an email now: one reached by a link always can.
    pub fn ready(&self, app: &App) -> bool {
        app.is_local() || self.has(&app.id)
    }

    pub fn address(&self, app: &str) -> Result<Option<String>, Fault> {
        Ok(match self.kept(app) {
            Some(Kept::Address(address)) => Some(address.expose().to_string()),
            _ => None,
        })
    }

    /// The app, open to be asked for things with its sign-in.
    pub fn session(&self, app: &App) -> Result<Session, Fault> {
        match &app.connect {
            Connect::Mcp(server) => self.client(&app.id, server).map(Session::Mcp),
            Connect::Api(api) => match self.kept(&app.id) {
                Some(Kept::Token { server, token }) if server == api.at => {
                    Ok(Session::Api(Api::new(api, token)))
                }
                _ => Err(Fault::SignedOut),
            },
            _ => Err(Fault::NoTool),
        }
    }

    /// The app's server, open with its sign-in, renewed when it has run out.
    pub fn client(&self, app: &str, server: &str) -> Result<Client, Fault> {
        match self.kept(app).ok_or(Fault::SignedOut)? {
            Kept::Nothing => Client::open(server, None),
            Kept::Token { server: of, token } if of == server => Client::open(server, Some(token)),
            Kept::Grant(grant) if grant.is_for(server) => {
                let grant = if grant.has_run_out() {
                    self.renew(app, &grant)?
                } else {
                    grant
                };
                match Client::open(server, Some(grant.access())) {
                    // Ended before its time.
                    Err(Fault::SignedOut) => {
                        let grant = self.renew(app, &grant)?;
                        Client::open(server, Some(grant.access()))
                    }
                    opened => opened,
                }
            }
            // For another server than the one the app has now.
            _ => Err(Fault::SignedOut),
        }
    }

    fn renew(&self, app: &str, old: &Grant) -> Result<Grant, Fault> {
        let _one = self.renewing.lock().unwrap_or_else(PoisonError::into_inner);
        // Renewed meanwhile, by another save.
        match self.kept(app) {
            Some(Kept::Grant(now)) if now != *old => return Ok(now),
            Some(Kept::Grant(_)) => {}
            _ => return Err(Fault::SignedOut),
        }
        match old.renewed() {
            Ok(new) => {
                self.replace(app, old, Some(&new))?;
                Ok(new)
            }
            Err(Fault::SignedOut) => {
                self.replace(app, old, None)?;
                Err(Fault::SignedOut)
            }
            Err(other) => Err(other),
        }
    }

    /// Puts what a renewal gave in place of `old`, unless the person signed out, or in again,
    /// while it was under way.
    pub(super) fn replace(&self, app: &str, old: &Grant, new: Option<&Grant>) -> Result<(), Fault> {
        let _one = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        if !matches!(self.kept(app), Some(Kept::Grant(now)) if now == *old) {
            return Err(Fault::SignedOut);
        }
        match new {
            Some(new) => self
                .store
                .save(app, &Kept::Grant(new.clone()))
                .map_err(|_| Fault::NotKept),
            None => {
                self.store.remove(app);
                Ok(())
            }
        }
    }

    pub(super) fn kept(&self, app: &str) -> Option<Kept> {
        self.store.load(app)
    }

    fn keep(&self, app: &str, kept: &Kept) -> Result<(), Fault> {
        let _one = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        self.store.save(app, kept).map_err(|_| Fault::NotKept)
    }
}
