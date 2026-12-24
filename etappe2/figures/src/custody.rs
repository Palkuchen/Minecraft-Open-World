//! Ownership rules for one figure. At any time at most one level may change it.

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Custody {
    Online { level: String },
    Resting { level: String },
    Travelling { from: String, to: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Error)]
pub enum CustodyError {
    #[error("the figure is on {level}")]
    Elsewhere { level: String },
    #[error("the figure is not online on {level}")]
    NotOnline { level: String },
}

impl Custody {
    pub fn enter(&self, level: &str) -> Result<Self, CustodyError> {
        let home = match self {
            Self::Online { level } | Self::Resting { level } => level,
            Self::Travelling { from, .. } if from == level => from,
            Self::Travelling { to, .. } => to,
        };
        if home == level {
            Ok(online(level))
        } else {
            Err(CustodyError::Elsewhere {
                level: home.clone(),
            })
        }
    }

    pub fn travel(&self, from: &str, to: &str) -> Result<Self, CustodyError> {
        self.require_online(from)?;
        Ok(Self::Travelling {
            from: from.to_owned(),
            to: to.to_owned(),
        })
    }

    pub fn rest(&self, level: &str) -> Result<Self, CustodyError> {
        self.require_online(level)?;
        Ok(Self::Resting {
            level: level.to_owned(),
        })
    }

    pub fn turn_back(&self, level: &str) -> Result<Self, CustodyError> {
        match self {
            Self::Travelling { from, .. } if from == level => Ok(online(level)),
            _ => Err(not_online(level)),
        }
    }

    /// Frees a figure whose level restarted without saying goodbye.
    #[must_use]
    pub fn after_restart_of(&self, level: &str) -> Option<Self> {
        (*self == online(level)).then(|| Self::Resting {
            level: level.to_owned(),
        })
    }

    pub fn require_online(&self, level: &str) -> Result<(), CustodyError> {
        if *self == online(level) {
            Ok(())
        } else {
            Err(not_online(level))
        }
    }
}

fn online(level: &str) -> Custody {
    Custody::Online {
        level: level.to_owned(),
    }
}

fn not_online(level: &str) -> CustodyError {
    CustodyError::NotOnline {
        level: level.to_owned(),
    }
}
