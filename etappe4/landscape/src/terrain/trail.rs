use super::route::{Route, smoothed};

const SMOOTHING: usize = 26;
const DECK_ABOVE_WATER: f64 = 2.0;

const MAIN: &[(f64, f64)] = &[
    (133.0, 74.0),
    (112.0, 66.0),
    (92.0, 50.0),
    (72.0, 34.0),
    (50.0, 16.0),
    (28.0, 6.0),
    (4.0, 2.0),
    (-20.0, 6.0),
    (-44.0, 18.0),
    (-68.0, 18.0),
    (-92.0, 16.0),
    (-112.0, 22.0),
    (-128.0, 26.0),
    (-139.0, 18.0),
    (-141.0, 4.0),
    (-146.0, -14.0),
    (-158.0, -34.0),
    (-172.0, -52.0),
    (-186.0, -62.0),
];
const TO_WATERFALL: &[(f64, f64)] = &[
    (28.0, 6.0),
    (32.0, -12.0),
    (37.0, -30.0),
    (41.0, -43.0),
    (43.0, -51.0),
];
const TO_LANTERN_TREE: &[(f64, f64)] = &[
    (-44.0, 18.0),
    (-50.0, 38.0),
    (-62.0, 58.0),
    (-58.0, 80.0),
    (-66.0, 100.0),
    (-70.0, 118.0),
];
const TO_WINDMILL: &[(f64, f64)] = &[(4.0, 2.0), (2.0, 20.0), (-2.0, 36.0), (0.0, 50.0)];
const TO_GATE: &[(f64, f64)] = &[
    (-128.0, 26.0),
    (-148.0, 32.0),
    (-170.0, 30.0),
    (-186.0, 33.0),
    (-196.0, 34.0),
];

/// A footpath with the height it should have at every sample.
pub struct Trail {
    pub route: Route,
    pub profile: Vec<f64>,
}

impl Trail {
    pub fn all(
        ground: impl Fn(f64, f64) -> f64,
        water: impl Fn(f64, f64) -> Option<i32>,
    ) -> Vec<Self> {
        [MAIN, TO_WATERFALL, TO_LANTERN_TREE, TO_WINDMILL, TO_GATE]
            .into_iter()
            .map(|points| {
                let route = Route::through(points);
                let heights: Vec<f64> = route
                    .samples
                    .iter()
                    .map(|(x, z)| match water(*x, *z) {
                        Some(level) => f64::from(level) + DECK_ABOVE_WATER,
                        None => ground(*x, *z),
                    })
                    .collect();
                let profile = smoothed(&heights, SMOOTHING);
                Self { route, profile }
            })
            .collect()
    }
}
