//! Server functions with path parameters, for the client and the server
//! binaries to share. See README.md.

use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

/// Echoes the path segment back, as the handler received it.
#[get("/api/echo/:id")]
pub async fn echo(id: String) -> Result<String, ServerFnError> {
    Ok(id)
}

/// A type that works today: `Display` text and serde form agree.
#[get("/api/num/:n")]
pub async fn num(n: u32) -> Result<String, ServerFnError> {
    Ok(n.to_string())
}

/// A type whose `Display` text is not its serde form.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ItemId {
    pub key: String,
}

impl std::fmt::Display for ItemId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.key)
    }
}

#[get("/api/item/:id")]
pub async fn item(id: ItemId) -> Result<String, ServerFnError> {
    Ok(id.key)
}
