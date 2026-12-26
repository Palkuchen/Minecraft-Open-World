//! Where the gate of a level is, and where figures stand that come through it.

use figures::state::Place;
use pumpkin_plugin_api::{Player, Result, common::BlockPos};

use crate::level::Spot;

pub const GATE_HEIGHT: i32 = 3;
const BLOCK_CENTER: f64 = 0.5;

/// The direction in which the opening is wide.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    X,
    Z,
}

pub struct Gate {
    /// The middle block of the lowest row that a figure can step into.
    pub foot: (i32, i32, i32),
    pub axis: Axis,
    pub half_width: i32,
    /// Whether the plugin builds a frame. Some worlds bring their own gate.
    pub has_frame: bool,
    /// Where a figure stands that came through the middle.
    pub arrival: (f64, f64, f64),
}

impl Axis {
    pub fn parse(text: &str) -> Result<Self> {
        match text {
            "x" => Ok(Self::X),
            "z" => Ok(Self::Z),
            _ => Err(format!("the axis of a gate is x or z, not {text:?}")),
        }
    }
}

impl Gate {
    pub fn contains(&self, (x, y, z): (f64, f64, f64)) -> bool {
        let floor = |value: f64| value.floor() as i32;
        let (foot_x, foot_y, foot_z) = self.foot;
        let (aside, through) = match self.axis {
            Axis::X => (floor(x) - foot_x, floor(z) - foot_z),
            Axis::Z => (floor(z) - foot_z, floor(x) - foot_x),
        };
        aside.abs() <= self.half_width
            && through == 0
            && (foot_y..foot_y + GATE_HEIGHT).contains(&floor(y))
    }

    /// The place of a figure on its way. The next level puts it as far from the middle of its
    /// own gate.
    pub fn departure(&self, player: &Player) -> Place {
        Place::Gate {
            offset: self.offset_of(player),
            yaw: player.get_yaw(),
            pitch: player.get_pitch(),
        }
    }

    pub fn offset_of(&self, player: &Player) -> f64 {
        let (x, _, z) = player.get_position();
        let offset = match self.axis {
            Axis::X => x - f64::from(self.foot.0),
            Axis::Z => z - f64::from(self.foot.2),
        };
        offset - BLOCK_CENTER
    }

    /// The gates may differ in width, so nobody ends up inside a frame.
    pub fn arrival_spot(&self, offset: f64, yaw: f32, pitch: f32) -> Spot {
        let widest = f64::from(self.half_width);
        let offset = offset.clamp(-widest, widest);
        let (x, y, z) = self.arrival;
        Spot {
            position: match self.axis {
                Axis::X => (x + offset, y, z),
                Axis::Z => (x, y, z + offset),
            },
            yaw,
            pitch,
        }
    }

    /// A block of the plane of the gate, counted from the foot.
    pub const fn block(&self, aside: i32, up: i32) -> BlockPos {
        let (x, y, z) = self.foot;
        match self.axis {
            Axis::X => BlockPos {
                x: x + aside,
                y: y + up,
                z,
            },
            Axis::Z => BlockPos {
                x,
                y: y + up,
                z: z + aside,
            },
        }
    }
}
