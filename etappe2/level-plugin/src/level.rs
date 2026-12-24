use std::{env, str::FromStr};

use figures::state::Place;
use pumpkin_plugin_api::Result;

pub const FLOOR_Y: i32 = 63;
pub const STANDING_Y: f64 = 64.0;
pub const GATE_HALF_WIDTH: i32 = 1;
pub const GATE_HEIGHT: i32 = 3;
const BLOCK_CENTER: f64 = 0.5;

pub struct Level {
    pub name: String,
    pub target: String,
    pub keeper_address: String,
    pub gate_z: i32,
    pub arrival_z: f64,
    /// Nobody may build, break or change anything in the world.
    pub is_locked: bool,
    pub tokens_in_kit: u8,
}

pub struct Spot {
    pub position: (f64, f64, f64),
    pub yaw: f32,
    pub pitch: f32,
}

impl Level {
    pub fn from_environment() -> Result<Self> {
        Ok(Self {
            name: variable("LEVEL_NAME")?,
            target: variable("LEVEL_TARGET")?,
            keeper_address: variable("KEEPER_ADDRESS")?,
            gate_z: number("GATE_Z")?,
            arrival_z: number("ARRIVAL_Z")?,
            is_locked: number("WORLD_LOCKED")?,
            tokens_in_kit: number("TOKENS_IN_KIT")?,
        })
    }

    pub fn is_in_gate(&self, (x, y, z): (f64, f64, f64)) -> bool {
        let floor = |value: f64| value.floor() as i32;
        (-GATE_HALF_WIDTH..=GATE_HALF_WIDTH).contains(&floor(x))
            && (FLOOR_Y + 1..=FLOOR_Y + GATE_HEIGHT).contains(&floor(y))
            && floor(z) == self.gate_z
    }

    /// Pumpkin picks a different spawn for every new world, so new figures get a fixed one.
    pub const fn start_spot() -> Spot {
        Spot {
            position: (BLOCK_CENTER, STANDING_Y, BLOCK_CENTER),
            yaw: 0.0,
            pitch: 0.0,
        }
    }

    pub fn gate_spot(&self, offset_x: f64, yaw: f32, pitch: f32) -> Spot {
        Spot {
            position: (offset_x, STANDING_Y, self.arrival_z),
            yaw,
            pitch,
        }
    }

    pub fn spot(&self, place: &Place) -> Spot {
        match place {
            Place::Gate {
                offset_x,
                yaw,
                pitch,
            } => self.gate_spot(*offset_x, *yaw, *pitch),
            Place::At {
                x,
                y,
                z,
                yaw,
                pitch,
            } => Spot {
                position: (*x, *y, *z),
                yaw: *yaw,
                pitch: *pitch,
            },
        }
    }
}

fn variable(name: &str) -> Result<String> {
    env::var(name).map_err(|error| format!("{name}: {error}"))
}

fn number<T: FromStr>(name: &str) -> Result<T> {
    let text = variable(name)?;
    text.parse()
        .map_err(|_| format!("{name}: {text:?} is not valid"))
}
