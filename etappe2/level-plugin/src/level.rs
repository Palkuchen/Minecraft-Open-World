use std::{env, str::FromStr};

use figures::state::Place;
use pumpkin_plugin_api::Result;

use crate::gate::{Axis, Gate};

pub struct Level {
    pub name: String,
    pub target: String,
    pub keeper_address: String,
    pub gate: Gate,
    /// Where new figures begin their life.
    pub start: Spot,
    /// Nobody gets further than this. Without it, the land goes on forever.
    pub border: Option<Border>,
    /// Nobody may build, break or change anything in the world.
    pub is_locked: bool,
    /// Endings of the names of blocks that may still be used in a locked world.
    pub usable_blocks: Vec<String>,
    pub kit: Kit,
}

/// What new figures get.
#[derive(Clone, Copy)]
pub enum Kit {
    /// Odd values and unique items, so tests recognise every lost or changed one.
    Test { tokens: u8 },
    /// Food, and the weapons of the combat plugin.
    Combat,
}

#[derive(Clone, Copy)]
pub struct Spot {
    pub position: (f64, f64, f64),
    pub yaw: f32,
    pub pitch: f32,
}

#[derive(Clone, Copy)]
pub struct Border {
    pub x: f64,
    pub z: f64,
    pub size: f64,
}

impl Level {
    pub fn from_environment() -> Result<Self> {
        let [x, y, z] = numbers("GATE")?;
        let [start_x, start_y, start_z, yaw] = numbers("START")?;
        Ok(Self {
            name: variable("LEVEL_NAME")?,
            target: variable("LEVEL_TARGET")?,
            keeper_address: variable("KEEPER_ADDRESS")?,
            gate: Gate {
                foot: (x, y, z),
                axis: Axis::parse(&variable("GATE_AXIS")?)?,
                half_width: number("GATE_HALF_WIDTH")?,
                has_frame: number("GATE_FRAME")?,
                arrival: numbers("ARRIVAL")?.into(),
            },
            start: Spot {
                position: (start_x, start_y, start_z),
                yaw: yaw as f32,
                pitch: 0.0,
            },
            border: border()?,
            is_locked: number("WORLD_LOCKED")?,
            usable_blocks: variable("USABLE_BLOCKS")?
                .split_whitespace()
                .map(str::to_owned)
                .collect(),
            kit: match variable("KIT")?.as_str() {
                "combat" => Kit::Combat,
                "test" => Kit::Test {
                    tokens: number("TOKENS_IN_KIT")?,
                },
                other => return Err(format!("KIT: {other:?} is not known")),
            },
        })
    }

    pub fn spot(&self, place: &Place) -> Spot {
        match place {
            Place::Gate { offset, yaw, pitch } => self.gate.arrival_spot(*offset, *yaw, *pitch),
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

fn border() -> Result<Option<Border>> {
    if variable("BORDER")?.is_empty() {
        return Ok(None);
    }
    let [x, z, size] = numbers("BORDER")?;
    Ok(Some(Border { x, z, size }))
}

fn variable(name: &str) -> Result<String> {
    env::var(name).map_err(|error| format!("{name}: {error}"))
}

fn number<T: FromStr>(name: &str) -> Result<T> {
    parse(name, &variable(name)?)
}

/// Several numbers with spaces between them.
fn numbers<T: FromStr, const COUNT: usize>(name: &str) -> Result<[T; COUNT]> {
    let text = variable(name)?;
    let values = text
        .split_whitespace()
        .map(|part| parse(name, part))
        .collect::<Result<Vec<T>>>()?;
    values
        .try_into()
        .map_err(|_| format!("{name}: {text:?} should have {COUNT} numbers"))
}

fn parse<T: FromStr>(name: &str, text: &str) -> Result<T> {
    text.parse()
        .map_err(|_| format!("{name}: {text:?} is not valid"))
}
