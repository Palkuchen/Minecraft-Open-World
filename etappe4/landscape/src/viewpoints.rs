use std::{fmt::Write as _, fs, path::Path};

use eyre::Result;

use crate::{terrain::Terrain, volume::Volume};

const WEST: i32 = 90;
const HEADROOM: i32 = 2;

/// Where a player stands and looks. Without a height the feet are on the ground.
struct Viewpoint {
    name: &'static str,
    x: i32,
    feet: Option<i32>,
    z: i32,
    yaw: i32,
    pitch: i32,
}

const fn at(name: &'static str, x: i32, z: i32, yaw: i32, pitch: i32) -> Viewpoint {
    Viewpoint {
        name,
        x,
        feet: None,
        z,
        yaw,
        pitch,
    }
}

const fn above(name: &'static str, x: i32, feet: i32, z: i32, yaw: i32, pitch: i32) -> Viewpoint {
    Viewpoint {
        name,
        x,
        feet: Some(feet),
        z,
        yaw,
        pitch,
    }
}

const VIEWPOINTS: [Viewpoint; 14] = [
    above("01-ankunft", 222, 65, 73, WEST, -12),
    at("02-kai", 188, 50, 50, -14),
    at("03-gasse", 163, 97, 160, -6),
    above("04-talblick", 50, 97, -60, 80, 6),
    at("05-wasserfall", 34, -53, -127, -12),
    above("06-grotte", 53, 83, -61, -115, 4),
    at("07-windmuehle", 36, 52, 106, -16),
    at("08-wiesen", -32, 2, 85, -2),
    at("09-schleuse", -112, -8, -100, -6),
    at("10-laternenbaum", -54, 104, 38, -14),
    at("11-wald", -20, -139, 80, -4),
    above("12-horizonttor", -142, 72, 10, WEST, -2),
    at("13-bootsrast", -179, -59, 112, -6),
    above("14-am-feuer", -190, 91, -62, 96, 4),
];

/// One line per place: name, position and direction, as `tp` expects them.
pub fn write(terrain: &Terrain, volume: &Volume, file: &Path) -> Result<()> {
    let mut lines = String::new();
    for view in &VIEWPOINTS {
        let feet = view
            .feet
            .unwrap_or_else(|| terrain.ground(view.x, view.z) + 1);
        if (0..HEADROOM)
            .any(|lift| crate::blocks::is_solid(volume.kind(view.x, feet + lift, view.z)))
        {
            println!("{} is blocked", view.name);
        }
        writeln!(
            lines,
            "{} {}.5 {feet} {}.5 {} {}",
            view.name, view.x, view.z, view.yaw, view.pitch
        )?;
    }
    fs::write(file, lines)?;
    Ok(())
}
