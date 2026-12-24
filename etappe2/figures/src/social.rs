//! Chat and groups across all levels.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Channel {
    Everyone,
    Group,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GroupAction {
    Invite { name: String },
    Accept,
    Leave,
    Show,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Message {
    pub audience: Audience,
    pub line: Line,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Audience {
    Everyone,
    Accounts(Vec<String>),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Line {
    Chat {
        channel: Channel,
        author: String,
        text: String,
    },
    Notice(String),
}

/// Where a level stopped reading. A restarted keeper begins a new `era`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cursor {
    pub era: u64,
    pub next: u64,
}

impl Audience {
    #[must_use]
    pub fn includes(&self, account: &str) -> bool {
        match self {
            Self::Everyone => true,
            Self::Accounts(accounts) => accounts.iter().any(|member| member == account),
        }
    }
}
