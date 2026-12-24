use std::{env, str::FromStr};

use handover::snapshot::Place;
use pumpkin_plugin_api::Result;

pub const GATE_HALF_WIDTH: i32 = 1;
pub const GATE_HEIGHT: i32 = 3;
const BLOCK_CENTER: f64 = 0.5;

pub struct Level {
    pub name: String,
    pub target: String,
    pub handover_address: String,
    pub gate_x: i32,
    pub gate_z: i32,
    /// The blocks a figure stands in, right above the floor.
    pub ground_y: i32,
    pub arrival_z: f64,
    pub start_z: f64,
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
            handover_address: variable("HANDOVER_ADDRESS")?,
            gate_x: number("GATE_X")?,
            gate_z: number("GATE_Z")?,
            ground_y: number("GROUND_Y")?,
            arrival_z: number("ARRIVAL_Z")?,
            start_z: number("START_Z")?,
        })
    }

    pub fn is_in_gate(&self, (x, y, z): (f64, f64, f64)) -> bool {
        let floor = |value: f64| value.floor() as i32;
        (-GATE_HALF_WIDTH..=GATE_HALF_WIDTH).contains(&(floor(x) - self.gate_x))
            && (0..GATE_HEIGHT).contains(&(floor(y) - self.ground_y))
            && floor(z) == self.gate_z
    }

    /// Pumpkin picks a different spawn for every new world, so new figures get a fixed one.
    pub fn start_spot(&self) -> Spot {
        Spot {
            position: (self.center_x(), f64::from(self.ground_y), self.start_z),
            yaw: 0.0,
            pitch: 0.0,
        }
    }

    pub fn gate_spot(&self, offset_x: f64, yaw: f32, pitch: f32) -> Spot {
        Spot {
            position: (
                f64::from(self.gate_x) + offset_x,
                f64::from(self.ground_y),
                self.arrival_z,
            ),
            yaw,
            pitch,
        }
    }

    /// Counted from the gate, because the gate of the next level can be elsewhere.
    pub fn offset_x(&self, x: f64) -> f64 {
        x - f64::from(self.gate_x)
    }

    fn center_x(&self) -> f64 {
        f64::from(self.gate_x) + BLOCK_CENTER
    }

    pub fn spot(&self, place: &Place) -> Spot {
        match place {
            Place::Gate {
                offset_x,
                yaw,
                pitch,
            } => self.gate_spot(*offset_x, *yaw, *pitch),
            Place::At {
                level,
                x,
                y,
                z,
                yaw,
                pitch,
            } if *level == self.name => Spot {
                position: (*x, *y, *z),
                yaw: *yaw,
                pitch: *pitch,
            },
            Place::At { yaw, pitch, .. } => self.gate_spot(BLOCK_CENTER, *yaw, *pitch),
        }
    }
}

fn variable(name: &str) -> Result<String> {
    env::var(name).map_err(|error| format!("{name}: {error}").into())
}

fn number<T: FromStr>(name: &str) -> Result<T> {
    let text = variable(name)?;
    text.parse()
        .map_err(|_| format!("{name}: {text:?} is not a number").into())
}
