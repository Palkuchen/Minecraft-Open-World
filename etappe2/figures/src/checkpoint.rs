//! One consistent moment of a whole level. It is saved completely or not at all.

use serde::{Deserialize, Serialize};

use crate::{
    death::DeathReport,
    item::GroundItem,
    state::{Belongings, Body, FigureId},
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Checkpoint {
    /// Counts up within a session. Sending the same number again changes nothing.
    pub sequence: u64,
    pub figures: Vec<FigureEntry>,
    pub ground: Vec<GroundItem>,
    pub spared: Vec<SparedDeath>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FigureEntry {
    pub figure: FigureId,
    pub belongings: Belongings,
    /// Missing while the figure fights. Its last safe body then stays valid.
    pub body: Option<Body>,
    pub fate: Fate,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Fate {
    Stays,
    Leaves,
    Travels { to: String },
    Dies(DeathReport),
}

/// A death that does not count, because the server was to blame.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SparedDeath {
    pub figure: FigureId,
    pub report: DeathReport,
}
