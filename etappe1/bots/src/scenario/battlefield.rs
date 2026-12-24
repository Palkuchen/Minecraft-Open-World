use std::{fs, path::Path};

use azalea::{BlockPos, Vec3};
use eyre::{Result, WrapErr as _};
use serde::Deserialize;

const FLAT: &str = include_str!("../../arenas/flat.json");

/** Where the bots fight and change levels. host/measure.py reads the same file. */
#[derive(Clone, Deserialize)]
pub struct Battlefield {
    center: [f64; 3],
    portal_a: [i32; 3],
    portal_b: [i32; 3],
}

impl Battlefield {
    /** Without a file it is the flat test world. */
    pub fn load(file: Option<&Path>) -> Result<Self> {
        let text = match file {
            None => FLAT.to_owned(),
            Some(file) => fs::read_to_string(file)
                .wrap_err_with(|| format!("no arena at {}", file.display()))?,
        };
        Ok(serde_json::from_str(&text)?)
    }

    pub fn center(&self) -> Vec3 {
        let [x, y, z] = self.center;
        Vec3::new(x, y, z)
    }

    pub fn portal_a(&self) -> BlockPos {
        block(self.portal_a)
    }

    pub fn portal_b(&self) -> BlockPos {
        block(self.portal_b)
    }
}

fn block([x, y, z]: [i32; 3]) -> BlockPos {
    BlockPos::new(x, y, z)
}
