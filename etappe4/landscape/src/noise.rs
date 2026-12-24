const OCTAVE_GAIN: f64 = 0.5;
const OCTAVE_STEP: u64 = 0x9E37_79B9;

/// Same seed, same numbers. Every place asks with its own coordinates, so changing one part of the
/// landscape does not shuffle the others.
#[derive(Clone, Copy)]
pub struct Noise {
    seed: u64,
}

impl Noise {
    pub fn new(seed: u64) -> Self {
        Self { seed }
    }

    pub fn fork(self, salt: u64) -> Self {
        Self::new(mix(self.seed ^ mix(salt)))
    }

    /// Between 0 and 1, without any relation to its neighbours.
    pub fn chance(self, x: i32, z: i32) -> f64 {
        let key = u64::from(x.cast_unsigned()) << 32 | u64::from(z.cast_unsigned());
        (mix(self.seed ^ mix(key)) >> 11) as f64 / (1u64 << 53) as f64
    }

    pub fn between(self, x: i32, z: i32, low: i32, high: i32) -> i32 {
        low + (self.chance(x, z) * f64::from(high - low + 1)) as i32
    }

    /// About -1 to 1, changing smoothly over `scale` blocks.
    pub fn smooth(self, x: f64, z: f64, scale: f64) -> f64 {
        let (x, z) = (x / scale, z / scale);
        let (left, top) = (x.floor(), z.floor());
        let (dx, dz) = (x - left, z - top);
        let slope = |cx: f64, cz: f64| {
            let angle = self.chance((left + cx) as i32, (top + cz) as i32) * std::f64::consts::TAU;
            angle.cos() * (dx - cx) + angle.sin() * (dz - cz)
        };
        let (u, v) = (fade(dx), fade(dz));
        let near = lerp(slope(0.0, 0.0), slope(1.0, 0.0), u);
        let far = lerp(slope(0.0, 1.0), slope(1.0, 1.0), u);
        lerp(near, far, v) * std::f64::consts::SQRT_2
    }

    pub fn layered(self, x: f64, z: f64, scale: f64, octaves: u32) -> f64 {
        let (mut sum, mut weight, mut scale) = (0.0, 1.0, scale);
        for octave in 0..octaves {
            sum += self
                .fork(OCTAVE_STEP + u64::from(octave))
                .smooth(x, z, scale)
                * weight;
            weight *= OCTAVE_GAIN;
            scale *= OCTAVE_GAIN;
        }
        sum
    }
}

pub fn lerp(from: f64, to: f64, t: f64) -> f64 {
    from + (to - from) * t
}

/// 0 below `low`, 1 above `high`, smooth in between.
pub fn ramp(value: f64, low: f64, high: f64) -> f64 {
    let t = ((value - low) / (high - low)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// 1 at the centre, fading over about `radius`.
pub fn bump(x: f64, z: f64, center: (f64, f64), radius: (f64, f64)) -> f64 {
    (-((x - center.0) / radius.0).powi(2) - ((z - center.1) / radius.1).powi(2)).exp()
}

fn fade(t: f64) -> f64 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

fn mix(value: u64) -> u64 {
    let value = value.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    let value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    value ^ (value >> 31)
}
