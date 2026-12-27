//! This Mac's Reminders. The system asks the person once whether Nimbra may use them.

use serde_json::Value;

use super::{Fault, Pick};

#[cfg(target_os = "macos")]
#[path = "reminders_macos.rs"]
mod system;

#[cfg(not(target_os = "macos"))]
mod system {
    use super::*;

    pub fn lists() -> Result<Vec<Pick>, Fault> {
        Err(Fault::NoTool)
    }

    pub fn add(_: &str, _: &str, _: &str) -> Result<(), Fault> {
        Err(Fault::NoTool)
    }
}

/// The lists a reminder can go in, the one new reminders go in first. Blocking.
pub fn lists() -> Result<Vec<Pick>, Fault> {
    system::lists()
}

/// Adds one, from a file's `with`: `title`, `notes` and `list`. Blocking.
pub fn add(with: &Value) -> Result<(), Fault> {
    let text = |key: &str| with[key].as_str().unwrap_or_default();
    system::add(text("title"), text("notes"), text("list"))
}
