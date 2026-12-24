use crate::{
    blocks::{leaves, log},
    noise::Noise,
    volume::Volume,
};

const RAGGED: f64 = 0.28;

/// A cloud of leaves with a ragged edge. Never replaces anything but air.
pub fn blob(
    volume: &mut Volume,
    noise: Noise,
    center: (f64, f64, f64),
    radius: (f64, f64),
    kinds: &[&str],
) {
    let (wide, tall) = radius;
    let (reach, lift) = (wide.ceil() as i32, tall.ceil() as i32);
    let (cx, cy, cz) = (
        center.0.round() as i32,
        center.1.round() as i32,
        center.2.round() as i32,
    );
    for dy in -lift..=lift {
        for dx in -reach..=reach {
            for dz in -reach..=reach {
                let distance = (f64::from(dx * dx + dz * dz) / (wide * wide)
                    + f64::from(dy * dy) / (tall * tall))
                    .sqrt();
                let (x, y, z) = (cx + dx, cy + dy, cz + dz);
                let grain = noise.chance(x * 131 + y, z);
                if distance < 1.0 - RAGGED * grain {
                    let kind = kinds[noise
                        .fork(1)
                        .between(x * 37 + y, z, 0, kinds.len() as i32 - 1)
                        as usize];
                    volume.set_if_air(x, y, z, &leaves(kind));
                }
            }
        }
    }
}

/// A straight piece of wood between two points.
pub fn limb(volume: &mut Volume, from: (f64, f64, f64), to: (f64, f64, f64), wood: &str) {
    let delta = (to.0 - from.0, to.1 - from.1, to.2 - from.2);
    let length = delta.0.abs().max(delta.1.abs()).max(delta.2.abs()).max(1.0);
    let axis = match () {
        () if delta.1.abs() >= delta.0.abs().max(delta.2.abs()) => "y",
        () if delta.0.abs() >= delta.2.abs() => "x",
        () => "z",
    };
    for step in 0..=length.ceil() as i32 {
        let t = (f64::from(step) / length).min(1.0);
        let point = [
            from.0 + delta.0 * t,
            from.1 + delta.1 * t,
            from.2 + delta.2 * t,
        ];
        let [x, y, z] = point.map(|value| value.round() as i32);
        volume.set(x, y, z, &log(wood, axis));
    }
}
