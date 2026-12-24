use super::route::{Route, smoothed};

pub const SEA_LEVEL: i32 = 62;

/// A place where the river drops. The water runs west here, so the edge is a line along z.
pub struct Step {
    pub x: i32,
    pub z: i32,
    pub above: i32,
    pub below: i32,
}

pub const WATERFALL: Step = Step {
    x: 50,
    z: -66,
    above: 96,
    below: 82,
};
pub const WEIR: Step = Step {
    x: -22,
    z: -30,
    above: 82,
    below: 74,
};
pub const OLD_LOCK: Step = Step {
    x: -90,
    z: -4,
    above: 74,
    below: 68,
};
pub const LAST_WEIR: Step = Step {
    x: -162,
    z: 12,
    above: 68,
    below: SEA_LEVEL,
};
pub const STEPS: [&Step; 4] = [&WATERFALL, &WEIR, &OLD_LOCK, &LAST_WEIR];

const COURSE: [(f64, f64); 24] = [
    (104.0, -78.0),
    (92.0, -72.0),
    (72.0, -66.5),
    (60.0, -66.0),
    (50.0, -66.0),
    (40.0, -66.0),
    (30.0, -62.0),
    (20.0, -48.0),
    (8.0, -34.0),
    (-8.0, -30.0),
    (-22.0, -30.0),
    (-34.0, -30.0),
    (-46.0, -24.0),
    (-58.0, -10.0),
    (-74.0, -4.0),
    (-90.0, -4.0),
    (-104.0, -4.0),
    (-118.0, 0.0),
    (-132.0, 9.0),
    (-148.0, 12.0),
    (-162.0, 12.0),
    (-176.0, 12.0),
    (-205.0, 11.0),
    (-256.0, 10.0),
];

/// Centre, radius: where the river widens.
const POOLS: [(f64, f64, f64); 5] = [
    (100.0, -76.0, 20.0),
    (39.0, -65.0, 11.0),
    (-54.0, -14.0, 16.0),
    (-128.0, 6.0, 8.0),
    (-222.0, 11.0, 20.0),
];
const WIDTH: f64 = 4.0;
const VALLEY_SMOOTHING: usize = 36;

/// How a column lies relative to the river.
#[derive(Clone, Copy)]
pub struct Reach {
    /// Blocks to the water's edge, negative in the water.
    pub shore: f64,
    pub level: i32,
    /// Level without the hard steps, for the valley floor.
    pub valley_level: f64,
    /// 0 at the source, 1 at the sea.
    pub progress: f64,
}

pub struct River {
    route: Route,
    valley: Vec<f64>,
}

impl River {
    pub fn new() -> Self {
        let route = Route::through(&COURSE);
        let levels: Vec<f64> = route
            .samples
            .iter()
            .map(|(x, _)| f64::from(level_at(*x)))
            .collect();
        let valley = smoothed(&levels, VALLEY_SMOOTHING);
        Self { route, valley }
    }

    pub fn reach(&self, x: i32, z: i32) -> Reach {
        let (px, pz) = (f64::from(x), f64::from(z));
        let (index, distance) = self.route.nearest(px, pz);
        let pool = POOLS
            .iter()
            .map(|(cx, cz, radius)| (px - cx).hypot(pz - cz) - radius)
            .fold(f64::INFINITY, f64::min);
        Reach {
            shore: (distance - WIDTH).min(pool),
            level: level_at(px),
            valley_level: self.valley[index],
            progress: index as f64 / self.route.samples.len() as f64,
        }
    }
}

/// The river only ever runs west, so its level depends on x alone.
fn level_at(x: f64) -> i32 {
    STEPS
        .iter()
        .rev()
        .find(|step| x < f64::from(step.x))
        .map_or(WATERFALL.above, |step| step.below)
}
