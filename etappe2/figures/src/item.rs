//! Items as the game server describes them. Everything unknown to us survives unchanged.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SlotItem {
    pub slot: u8,
    pub item: Nbt,
}

/// An item lying in the world of a level. `key` stays the same as long as the item lies there.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GroundItem {
    pub key: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub item: Nbt,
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
