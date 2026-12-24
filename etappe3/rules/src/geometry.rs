use std::f64::consts::TAU;

use serde::Deserialize;

const HALF_HEIGHT: f64 = 2.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Point {
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    pub fn horizontal_distance(self, other: Self) -> f64 {
        (self.x - other.x).hypot(self.z - other.z)
    }

    pub fn moved(self, direction: Direction, distance: f64) -> Self {
        Self::new(
            self.x + direction.x * distance,
            self.y,
            self.z + direction.z * distance,
        )
    }
}

/// A horizontal unit vector.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Direction {
    pub x: f64,
    pub z: f64,
}

impl Direction {
    pub const SOUTH: Self = Self { x: 0.0, z: 1.0 };

    /// Minecraft yaw: 0 looks south, 90 looks west.
    pub fn from_yaw(degrees: f64) -> Self {
        let (sin, cos) = degrees.to_radians().sin_cos();
        Self { x: -sin, z: cos }
    }

    /// Returns nothing when both points share the same column.
    pub fn between(from: Point, to: Point) -> Option<Self> {
        Self::normalized(to.x - from.x, to.z - from.z)
    }

    pub(crate) fn normalized(x: f64, z: f64) -> Option<Self> {
        let length = x.hypot(z);
        (length > f64::EPSILON).then(|| Self {
            x: x / length,
            z: z / length,
        })
    }

    pub const fn left(self) -> Self {
        Self {
            x: self.z,
            z: -self.x,
        }
    }

    pub(crate) fn turned(self, radians: f64) -> Self {
        let (sin, cos) = radians.sin_cos();
        let left = self.left();
        Self {
            x: self.x * cos + left.x * sin,
            z: self.z * cos + left.z * sin,
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "snake_case",
    deny_unknown_fields
)]
pub enum Shape {
    Circle { radius: f64 },
    Cone { length: f64, degrees: f64 },
    Lane { length: f64, width: f64 },
}

impl Shape {
    pub(crate) fn is_valid(&self) -> bool {
        match *self {
            Self::Circle { radius } => radius > 0.0,
            Self::Cone { length, degrees } => length > 0.0 && degrees > 0.0 && degrees <= 180.0,
            Self::Lane { length, width } => length > 0.0 && width > 0.0,
        }
    }
}

/// A marked part of the floor. A figure is inside when the centre of its feet is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub shape: Shape,
    pub origin: Point,
    pub facing: Direction,
}

impl Area {
    pub fn contains(&self, point: Point) -> bool {
        if (self.origin.y - point.y).abs() > HALF_HEIGHT {
            return false;
        }
        let (x, z) = (point.x - self.origin.x, point.z - self.origin.z);
        let ahead = x * self.facing.x + z * self.facing.z;
        let left = self.facing.left();
        let aside = (x * left.x + z * left.z).abs();
        match self.shape {
            Shape::Circle { radius } => x.hypot(z) <= radius,
            Shape::Cone { length, degrees } => {
                x.hypot(z) <= length && aside.atan2(ahead) <= degrees.to_radians() / 2.0
            }
            Shape::Lane { length, width } => {
                (0.0..=length).contains(&ahead) && aside <= width / 2.0
            }
        }
    }

    /// The border as a closed chain of points, for drawing.
    pub fn outline(&self) -> Vec<Point> {
        match self.shape {
            Shape::Circle { radius } => self.arc(radius, 0.0, TAU, CIRCLE_PARTS)[1..].to_vec(),
            Shape::Cone { length, degrees } => {
                let half = degrees.to_radians() / 2.0;
                let arc = self.arc(length, -half, half, CONE_ARC_PARTS);
                let right = halfway(self.origin, arc[0]);
                let left = halfway(self.origin, arc[arc.len() - 1]);
                let mut border = vec![self.origin, right];
                border.extend(arc);
                border.push(left);
                border
            }
            Shape::Lane { length, width } => {
                let left = self.facing.left();
                let along = |step: u32| length * f64::from(step) / f64::from(LANE_SIDE_PARTS);
                let on_side = |step, side: f64| {
                    self.origin
                        .moved(self.facing, along(step))
                        .moved(left, side * width / 2.0)
                };
                (0..=LANE_SIDE_PARTS)
                    .map(|step| on_side(step, -1.0))
                    .chain((0..=LANE_SIDE_PARTS).rev().map(|step| on_side(step, 1.0)))
                    .collect()
            }
        }
    }

    fn arc(&self, radius: f64, from: f64, to: f64, parts: u32) -> Vec<Point> {
        (0..=parts)
            .map(|part| {
                let angle = from + (to - from) * f64::from(part) / f64::from(parts);
                self.origin.moved(self.facing.turned(angle), radius)
            })
            .collect()
    }
}

const CIRCLE_PARTS: u32 = 16;
const CONE_ARC_PARTS: u32 = 6;
const LANE_SIDE_PARTS: u32 = 4;

fn halfway(from: Point, to: Point) -> Point {
    Point::new(
        f64::midpoint(from.x, to.x),
        f64::midpoint(from.y, to.y),
        f64::midpoint(from.z, to.z),
    )
}
