//! The state of a figure as it travels between two level servers.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    pub place: Place,
    pub vitals: Vitals,
    pub experience: Experience,
    pub selected_slot: u8,
    pub inventory: Vec<SlotItem>,
    pub ender_chest: Vec<SlotItem>,
    pub effects: Vec<Effect>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Place {
    At {
        level: String,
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Experience {
    pub level: i32,
    pub progress: f32,
    pub points: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SlotItem {
    pub slot: u8,
    pub item: Nbt,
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

/// A flat NBT tree. Child tags are indices into `tags`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Nbt {
    pub root: u32,
    pub tags: Vec<NbtTag>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum NbtTag {
    Byte(i8),
    Short(i16),
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    ByteArray(Vec<i8>),
    String(String),
    List(Vec<u32>),
    Compound(Vec<(String, u32)>),
    IntArray(Vec<i32>),
    LongArray(Vec<i64>),
}
