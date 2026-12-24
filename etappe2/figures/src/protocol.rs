//! One JSON request per line, answered by one JSON response per line, in order.

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{
    checkpoint::Checkpoint,
    custody::CustodyError,
    death::Heritage,
    item::GroundItem,
    social::{Channel, Cursor, GroupAction, Message},
    state::{FigureId, FigureState},
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Request {
    LevelStarted { level: String },
    Act { seat: Seat, action: Action },
}

/// Proves that a request comes from the current run of a level, not from an earlier one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Seat {
    pub level: String,
    pub session: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Action {
    Enter {
        account: String,
        name: String,
    },
    Save(Box<Checkpoint>),
    TurnBack {
        figure: FigureId,
    },
    Say {
        account: String,
        channel: Channel,
        text: String,
    },
    Group {
        account: String,
        action: GroupAction,
    },
    Listen {
        cursor: Cursor,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Response {
    Done,
    Started {
        session: i64,
        ground: Vec<GroundItem>,
    },
    Entered {
        figure: FigureId,
        origin: Box<Origin>,
    },
    Elsewhere {
        level: String,
    },
    News {
        cursor: Cursor,
        messages: Vec<Message>,
    },
    Refused(Refusal),
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Origin {
    New(Heritage),
    Known(FigureState),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Error)]
pub enum Refusal {
    #[error("the figure is unknown or dead")]
    UnknownFigure,
    #[error("this level was started again in the meantime")]
    OldSession,
    #[error("checkpoint {got} does not follow {last}")]
    WrongSequence { last: u64, got: u64 },
    #[error("the figure has never been saved with a body")]
    NoBody,
    #[error(transparent)]
    Custody(#[from] CustodyError),
}
