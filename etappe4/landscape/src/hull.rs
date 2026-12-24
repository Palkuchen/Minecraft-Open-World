use crate::{
    blocks::{log, slab},
    volume::Volume,
};

const END_TAPER: i32 = 4;
const ROUNDNESS: f64 = 2.2;
const SHEER: f64 = 2.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    X,
    Z,
}

/// A boat hull. Upside down it is the roof of a house in Fährlicht.
#[derive(Clone, Copy)]
pub struct Hull {
    pub center: (i32, i32),
    pub base: i32,
    pub half_length: i32,
    pub half_width: f64,
    pub height: f64,
    pub axis: Axis,
    pub planks: &'static str,
    pub slabs: &'static str,
    pub keel: &'static str,
}

impl Hull {
    fn place(&self, along: i32, across: i32) -> (i32, i32) {
        match self.axis {
            Axis::X => (self.center.0 + along, self.center.1 + across),
            Axis::Z => (self.center.0 + across, self.center.1 + along),
        }
    }

    fn half_width_at(&self, along: i32) -> f64 {
        let t = f64::from(along) / f64::from(self.half_length);
        self.half_width * (1.0 - t.powi(END_TAPER)).max(0.0).sqrt() + 0.35
    }

    /// Distance of the shell from the open side, highest at the keel.
    fn shell(&self, along: i32, across: i32) -> Option<f64> {
        let part = f64::from(across.abs()) / self.half_width_at(along);
        (part <= 1.0).then(|| self.height * (1.0 - part.powf(ROUNDNESS)).sqrt())
    }

    fn each_shell(&self, mut visit: impl FnMut(i32, i32, f64, f64)) {
        let reach = self.half_width.ceil() as i32 + 1;
        for along in -self.half_length..=self.half_length {
            for across in -reach..=reach {
                if let Some(top) = self.shell(along, across) {
                    let outside = self.shell(along, across.abs() + 1).unwrap_or(0.0);
                    visit(along, across, top, outside);
                }
            }
        }
    }

    pub fn upside_down(&self, volume: &mut Volume) {
        self.each_shell(|along, across, top, outside| {
            let (x, z) = self.place(along, across);
            let full = top.floor() as i32;
            for y in (outside.floor() as i32).min(full)..full {
                volume.set(x, self.base + y, z, self.planks);
            }
            let cap = if top.fract() < 0.5 {
                slab(self.slabs, "bottom")
            } else {
                self.planks.to_owned()
            };
            volume.set(x, self.base + full, z, &cap);
        });
        self.build_keel(volume);
    }

    fn build_keel(&self, volume: &mut Volume) {
        let along_axis = if self.axis == Axis::X { "x" } else { "z" };
        let top = self.base + self.height.floor() as i32 + 1;
        for along in -self.half_length..=self.half_length {
            let (x, z) = self.place(along, 0);
            volume.set(x, top, z, &log(self.keel, along_axis));
            if along.abs() == self.half_length {
                volume.set(x, top - 1, z, &log(self.keel, "y"));
                volume.set(x, top + 1, z, &log(self.keel, "y"));
            }
        }
    }

    /// An open boat. `base` is the keel, bow and stern rise a little.
    pub fn upright(&self, volume: &mut Volume) {
        self.each_shell(|along, across, top, outside| {
            let (x, z) = self.place(along, across);
            let end = f64::from(along) / f64::from(self.half_length);
            let rim = (self.height + SHEER * end.powi(4)).round() as i32;
            let bottom = (self.height - top).round() as i32;
            let is_rim = f64::from(across.abs() + 1) > self.half_width_at(along);
            let outer = if is_rim {
                rim
            } else {
                (self.height - outside).round() as i32
            };
            for y in bottom..=outer.max(bottom) {
                volume.set(x, self.base + y, z, self.planks);
            }
            for y in outer.max(bottom) + 1..=rim {
                volume.set(x, self.base + y, z, "air");
            }
        });
    }
}
