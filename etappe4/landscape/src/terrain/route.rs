use crate::noise::ramp;

const SAMPLES_PER_BLOCK: f64 = 2.0;

/// A smooth line through a few hand-picked points.
pub struct Route {
    pub samples: Vec<(f64, f64)>,
}

impl Route {
    /// Catmull-Rom spline, so the line runs through every point.
    pub fn through(points: &[(f64, f64)]) -> Self {
        let at = |index: isize| points[index.clamp(0, points.len() as isize - 1) as usize];
        let mut samples = Vec::new();
        for index in 0..points.len() as isize - 1 {
            let [a, b, c, d] = [at(index - 1), at(index), at(index + 1), at(index + 2)];
            let count = ((c.0 - b.0).hypot(c.1 - b.1) * SAMPLES_PER_BLOCK).ceil();
            for step in 0..count as i32 {
                let t = f64::from(step) / count;
                samples.push((
                    curve([a.0, b.0, c.0, d.0], t),
                    curve([a.1, b.1, c.1, d.1], t),
                ));
            }
        }
        samples.push(at(points.len() as isize - 1));
        Self { samples }
    }

    /// Index of the closest sample and the distance to it.
    pub fn nearest(&self, x: f64, z: f64) -> (usize, f64) {
        let mut best = (0, f64::INFINITY);
        for (index, sample) in self.samples.iter().enumerate() {
            let distance = (sample.0 - x).powi(2) + (sample.1 - z).powi(2);
            if distance < best.1 {
                best = (index, distance);
            }
        }
        (best.0, best.1.sqrt())
    }
}

fn curve([a, b, c, d]: [f64; 4], t: f64) -> f64 {
    let bend = 3.0 * (b - c) + d - a;
    0.5 * (2.0 * b + t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * bend)))
}

/// Averages each value with its neighbours, `reach` in samples.
pub fn smoothed(values: &[f64], reach: usize) -> Vec<f64> {
    (0..values.len())
        .map(|index| {
            let (mut sum, mut total) = (0.0, 0.0);
            let last = (index + reach).min(values.len() - 1);
            for (other, value) in values
                .iter()
                .enumerate()
                .take(last + 1)
                .skip(index.saturating_sub(reach))
            {
                let weight = 1.0 - ramp(index.abs_diff(other) as f64, 0.0, reach as f64 + 1.0);
                sum += value * weight;
                total += weight;
            }
            sum / total
        })
        .collect()
}
