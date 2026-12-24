use crate::geometry::Direction;

/// The movement keys a player holds right now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MoveKeys {
    pub forward: bool,
    pub backward: bool,
    pub left: bool,
    pub right: bool,
}

impl MoveKeys {
    /// Without a pressed key the figure jumps back, away from what it looks at.
    pub fn direction(self, yaw: f64) -> Direction {
        let forward = Direction::from_yaw(yaw);
        let left = forward.left();
        let ahead = axis(self.forward, self.backward);
        let aside = axis(self.left, self.right);
        Direction::normalized(
            forward.x * ahead + left.x * aside,
            forward.z * ahead + left.z * aside,
        )
        .unwrap_or(Direction {
            x: -forward.x,
            z: -forward.z,
        })
    }
}

/// The push a figure gets, in blocks per tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dash {
    pub speed: f64,
    pub lift: f64,
}

fn axis(positive: bool, negative: bool) -> f64 {
    f64::from(i8::from(positive) - i8::from(negative))
}
