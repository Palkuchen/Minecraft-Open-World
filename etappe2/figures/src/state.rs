//! The saved state of a figure: what it owns and where its body is.

use serde::{Deserialize, Serialize};

use crate::item::{Nbt, SlotItem};

pub type FigureId = i64;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FigureState {
    pub belongings: Belongings,
    pub body: Body,
}

/// Saved at every checkpoint, even in combat, so that handing over an item never duplicates it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Belongings {
    pub money: u64,
    pub experience: Experience,
    pub selected_slot: u8,
    pub inventory: Vec<SlotItem>,
    pub storage: Vec<SlotItem>,
    /// Items without a slot, for example one held by the mouse cursor.
    pub loose: Vec<Nbt>,
}

/// Saved only outside of combat, so that a crash never returns a figure to a losing fight.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Body {
    pub place: Place,
    pub vitals: Vitals,
    pub effects: Vec<Effect>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Place {
    At {
        x: f64,
        y: f64,
        z: f64,
        yaw: f32,
        pitch: f32,
    },
    Gate {
        offset_x: f64,
        yaw: f32,
        pitch: f32,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Vitals {
    pub health: f32,
    pub max_health: f32,
    pub absorption: f32,
    pub food: u8,
    pub saturation: f32,
    pub exhaustion: f32,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Experience {
    pub level: i32,
    pub progress: f32,
    pub points: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Effect {
    pub kind: String,
    pub duration: u32,
    pub amplifier: u8,
    pub ambient: bool,
    pub show_particles: bool,
    pub show_icon: bool,
}
