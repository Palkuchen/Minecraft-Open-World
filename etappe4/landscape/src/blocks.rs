use crate::volume::{HEIGHT, Volume, columns};

const SIDES: [(&str, i32, i32); 4] = [
    ("east", 1, 0),
    ("north", 0, -1),
    ("south", 0, 1),
    ("west", -1, 0),
];

pub fn stairs(name: &str, facing: &str) -> String {
    format!("{name}[facing={facing},half=bottom,shape=straight,waterlogged=false]")
}

pub fn slab(name: &str, half: &str) -> String {
    format!("{name}[type={half},waterlogged=false]")
}

pub fn log(name: &str, axis: &str) -> String {
    format!("{name}[axis={axis}]")
}

pub fn leaves(name: &str) -> String {
    format!("{name}[distance=1,persistent=true,waterlogged=false]")
}

pub fn lantern(hanging: bool) -> String {
    format!("lantern[hanging={hanging},waterlogged=false]")
}

pub fn chain() -> String {
    "iron_chain[axis=y,waterlogged=false]".to_owned()
}

/// Water that falls straight down.
pub const FALLING_WATER: &str = "water[level=8]";
pub const WATER: &str = "water[level=0]";

/// Fences and panes are saved with their connections, and nothing works them out later.
pub fn connect_fences(volume: &mut Volume) {
    let mut changes = Vec::new();
    columns(|x, z| {
        for y in 0..HEIGHT {
            let kind = volume.kind(x, y, z);
            if !joins(kind) {
                continue;
            }
            let sides: Vec<String> = SIDES
                .iter()
                .map(|(side, dx, dz)| {
                    let neighbour = volume.kind(x + dx, y, z + dz);
                    format!("{side}={}", joins(neighbour) || is_solid(neighbour))
                })
                .collect();
            changes.push((
                x,
                y,
                z,
                format!("{kind}[{},waterlogged=false]", sides.join(",")),
            ));
        }
    });
    for (x, y, z, state) in changes {
        volume.set(x, y, z, &state);
    }
}

fn joins(kind: &str) -> bool {
    kind.ends_with("_fence") || kind.ends_with("glass_pane") || kind == "iron_bars"
}

pub fn is_solid(kind: &str) -> bool {
    const SOLID_ENDINGS: [&str; 10] = [
        "planks",
        "_log",
        "_wood",
        "bricks",
        "stone",
        "terracotta",
        "concrete",
        "calcite",
        "dirt",
        "_block",
    ];
    SOLID_ENDINGS.iter().any(|ending| kind.ends_with(ending))
}
