//! Ownership rules for one figure. At any time at most one level may change it.

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::snapshot::Snapshot;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Owner {
    Online { level: String },
    Offline { level: String },
    InTransit { from: String, to: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Error)]
pub enum CustodyError {
    #[error("the figure is unknown")]
    Unknown,
    #[error("the figure belongs to {0:?}")]
    OwnedBy(Owner),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Custody {
    pub owner: Owner,
    pub snapshot: Option<Box<Snapshot>>,
}

impl Custody {
    #[must_use]
    pub fn new(level: &str) -> Self {
        Self {
            owner: online(level),
            snapshot: None,
        }
    }

    pub fn claim(&mut self, level: &str) -> Result<(), CustodyError> {
        let allowed = match &self.owner {
            Owner::Online { level: current } => current == level,
            Owner::Offline { .. } => true,
            Owner::InTransit { from, to } => from == level || to == level,
        };
        self.require(allowed)?;
        self.owner = online(level);
        Ok(())
    }

    pub fn release(
        &mut self,
        from: &str,
        to: &str,
        snapshot: Box<Snapshot>,
    ) -> Result<(), CustodyError> {
        self.require_online(from)?;
        self.snapshot = Some(snapshot);
        self.owner = Owner::InTransit {
            from: from.to_owned(),
            to: to.to_owned(),
        };
        Ok(())
    }

    pub fn abort(&mut self, from: &str) -> Result<(), CustodyError> {
        let allowed =
            matches!(&self.owner, Owner::InTransit { from: origin, .. } if origin == from);
        self.require(allowed)?;
        self.owner = online(from);
        Ok(())
    }

    pub fn save(&mut self, level: &str, snapshot: Box<Snapshot>) -> Result<(), CustodyError> {
        self.require_online(level)?;
        self.snapshot = Some(snapshot);
        Ok(())
    }

    pub fn leave(
        &mut self,
        level: &str,
        snapshot: Option<Box<Snapshot>>,
    ) -> Result<(), CustodyError> {
        self.require_online(level)?;
        if snapshot.is_some() {
            self.snapshot = snapshot;
        }
        self.owner = offline(level);
        Ok(())
    }

    /// Frees a figure whose level restarted without saying goodbye.
    pub fn level_started(&mut self, level: &str) -> bool {
        let stranded = self.owner == online(level);
        if stranded {
            self.owner = offline(level);
        }
        stranded
    }

    fn require_online(&self, level: &str) -> Result<(), CustodyError> {
        self.require(self.owner == online(level))
    }

    fn require(&self, allowed: bool) -> Result<(), CustodyError> {
        if allowed {
            Ok(())
        } else {
            Err(CustodyError::OwnedBy(self.owner.clone()))
        }
    }
}

fn online(level: &str) -> Owner {
    Owner::Online {
        level: level.to_owned(),
    }
}

fn offline(level: &str) -> Owner {
    Owner::Offline {
        level: level.to_owned(),
    }
}
