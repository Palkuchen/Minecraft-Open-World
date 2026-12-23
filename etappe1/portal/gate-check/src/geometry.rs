//! The test levels as described in SCHNITTSTELLE.md.

use azalea::Vec3;

pub const GATE_DISTANCE: f64 = 10.0;
pub const ARRIVAL_DISTANCE: f64 = 7.5;
pub const POSITION_TOLERANCE: f64 = 0.3;
const YAW_TO_B: f32 = 0.0;
const YAW_TO_A: f32 = 180.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Side {
    A,
    B,
}

impl Side {
    #[must_use]
    pub const fn after(crossings: usize) -> Self {
        if crossings.is_multiple_of(2) {
            Self::A
        } else {
            Self::B
        }
    }

    #[must_use]
    pub const fn other(self) -> Self {
        match self {
            Self::A => Self::B,
            Self::B => Self::A,
        }
    }

    #[must_use]
    pub const fn yaw_to_gate(self) -> f32 {
        match self {
            Self::A => YAW_TO_B,
            Self::B => YAW_TO_A,
        }
    }

    #[must_use]
    pub fn is_in_gate(self, position: Vec3) -> bool {
        position.z.floor() == self.toward_gate(GATE_DISTANCE)
    }

    #[must_use]
    pub fn is_at_arrival(self, position: Vec3) -> bool {
        (position.z - self.toward_gate(ARRIVAL_DISTANCE)).abs() < POSITION_TOLERANCE
    }

    /// Blocks left until the figure stands in the gate, negative once it is inside.
    #[must_use]
    pub fn distance_to_gate(self, position: Vec3) -> f64 {
        match self {
            Self::A => GATE_DISTANCE - position.z,
            Self::B => position.z - (1.0 - GATE_DISTANCE),
        }
    }

    const fn toward_gate(self, distance: f64) -> f64 {
        match self {
            Self::A => distance,
            Self::B => -distance,
        }
    }
}
