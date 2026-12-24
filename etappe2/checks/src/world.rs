//! The test levels as described in `etappe1/SCHNITTSTELLE.md`, and the kit of new figures.

use azalea::BlockPos;

pub const PROXY_ADDRESS: &str = "127.0.0.1:25565";
pub const TOKEN_PREFIX: &str = "Marke ";
pub const TOKENS_IN_KIT: u8 = 6;
pub const FIRST_TOKEN_SLOT: u8 = 1;
/// The other items of the kit. No bot eats or breaks them, so their number never changes.
pub const COMMON_KIT: [(&str, i32); 4] = [
    ("minecraft:iron_sword", 1),
    ("minecraft:leather_boots", 1),
    ("minecraft:shield", 1),
    ("minecraft:bread", 5),
];
const STANDING_Y: i32 = 64;
const GATE_Z: i32 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    A,
    B,
}

impl Side {
    pub const BOTH: [Self; 2] = [Self::A, Self::B];

    pub const fn level(self) -> &'static str {
        match self {
            Self::A => "level-a",
            Self::B => "level-b",
        }
    }

    pub const fn gate(self) -> BlockPos {
        match self {
            Self::A => BlockPos::new(0, STANDING_Y, GATE_Z),
            Self::B => BlockPos::new(0, STANDING_Y, -GATE_Z),
        }
    }
}

pub fn token(figure: i64, number: u8) -> String {
    format!("{TOKEN_PREFIX}{figure}-{number}")
}
