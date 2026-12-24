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
}

/// An upright cylinder. A figure is inside when the centre of its feet is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub center: Point,
    pub radius: f64,
    pub half_height: f64,
}

impl Area {
    pub fn contains(&self, point: Point) -> bool {
        self.center.horizontal_distance(point) <= self.radius
            && (self.center.y - point.y).abs() <= self.half_height
    }
}
