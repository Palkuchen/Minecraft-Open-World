//! One JSON request per line, answered by one JSON response per line.

use serde::{Deserialize, Serialize};

use crate::{custody::CustodyError, snapshot::Snapshot};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Request {
    LevelStarted {
        level: String,
    },
    Claim {
        figure: String,
        level: String,
    },
    Release {
        figure: String,
        from: String,
        to: String,
        snapshot: Box<Snapshot>,
    },
    Abort {
        figure: String,
        from: String,
    },
    Save {
        figure: String,
        level: String,
        snapshot: Box<Snapshot>,
    },
    Leave {
        figure: String,
        level: String,
        snapshot: Option<Box<Snapshot>>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Response {
    Done,
    Claimed { snapshot: Option<Box<Snapshot>> },
    Refused(CustodyError),
    Failed(String),
}
