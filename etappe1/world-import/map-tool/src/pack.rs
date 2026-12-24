use std::{fs, path::Path};

use eyre::{Result, ensure};
use serde_json::json;

use crate::catalog::all_states;

const HOUSE: &str = include_str!("house.mcfunction");
const COMMANDS_PER_FUNCTION: usize = 20_000;
const MIN_FORMAT: u32 = 100;
const MAX_FORMAT: u32 = 999;

const CATALOG_COLUMNS: usize = 64;
const CATALOG_SPACING: usize = 2;
const CATALOG_LAYERS: usize = 12;

const MIX_ORIGIN: (i32, i32, i32) = (128, -64, 0);
const MIX_SIZE: usize = 32;
const MIX_SEED: u64 = 26;

/// Writes a data pack that builds the test map as soon as the world is opened.
pub fn write(report: &Path, world: &Path) -> Result<()> {
    let states = all_states(report)?;
    let commands: Vec<String> = catalog(&states)?
        .into_iter()
        .chain(mix(&states))
        .chain(HOUSE.lines().map(str::to_owned))
        .collect();
    let pack = world.join("datapacks/testmap");
    let functions = pack.join("data/testmap/function");
    let tags = pack.join("data/minecraft/tags/function");
    fs::create_dir_all(&functions)?;
    fs::create_dir_all(&tags)?;
    let description = json!({"pack": {
        "description": "Builds the test map",
        "min_format": MIN_FORMAT,
        "max_format": MAX_FORMAT,
    }});
    fs::write(pack.join("pack.mcmeta"), description.to_string())?;
    let entry = json!({"values": ["testmap:start"]});
    fs::write(tags.join("load.json"), entry.to_string())?;

    let parts: Vec<_> = commands.chunks(COMMANDS_PER_FUNCTION).collect();
    fs::write(functions.join("start.mcfunction"), start(parts.len()))?;
    for (index, part) in parts.iter().enumerate() {
        fs::write(
            functions.join(format!("part{index}.mcfunction")),
            part.join("\n"),
        )?;
    }
    fs::write(
        functions.join("done.mcfunction"),
        "forceload remove all\nsay testmap finished\n",
    )?;
    println!("{} block states, {} commands", states.len(), commands.len());
    Ok(())
}

/// Nothing may move or grow, so that the saved map stays as it was built.
fn start(parts: usize) -> String {
    let mut lines = vec![
        "gamerule minecraft:random_tick_speed 0".to_owned(),
        "gamerule minecraft:spawn_mobs false".to_owned(),
        "forceload add 0 0 159 159".to_owned(),
    ];
    for index in 0..parts {
        lines.push(format!(
            "schedule function testmap:part{index} {}s",
            5 + index
        ));
    }
    lines.push(format!("schedule function testmap:done {}s", 5 + parts));
    lines.join("\n")
}

/// Every block state once, with air around it.
fn catalog(states: &[String]) -> Result<Vec<String>> {
    let per_layer = CATALOG_COLUMNS * CATALOG_COLUMNS;
    ensure!(
        states.len() <= per_layer * CATALOG_LAYERS,
        "the catalog area is too small"
    );
    Ok(states
        .iter()
        .enumerate()
        .map(|(index, state)| {
            let x = index % CATALOG_COLUMNS * CATALOG_SPACING;
            let z = index / CATALOG_COLUMNS % CATALOG_COLUMNS * CATALOG_SPACING;
            let y = index / per_layer * CATALOG_SPACING;
            format!("setblock {x} {y} {z} {state} strict")
        })
        .collect())
}

/// A solid cube of random states. Its sections hold far more kinds than normal buildings.
fn mix(states: &[String]) -> Vec<String> {
    let mut random = MIX_SEED;
    let (origin_x, origin_y, origin_z) = MIX_ORIGIN;
    (0..MIX_SIZE.pow(3))
        .map(|index| {
            random = next_random(random);
            let state = &states[(random >> 32) as usize % states.len()];
            let x = origin_x + (index % MIX_SIZE) as i32;
            let z = origin_z + (index / MIX_SIZE % MIX_SIZE) as i32;
            let y = origin_y + (index / MIX_SIZE / MIX_SIZE) as i32;
            format!("setblock {x} {y} {z} {state} strict")
        })
        .collect()
}

/// Water and redstone never come to rest in there, neither in Minecraft nor in Pumpkin.
pub fn is_in_mix((x, y, z): (i32, i32, i32)) -> bool {
    let size = MIX_SIZE as i32;
    let near = |value: i32, origin: i32| (origin - 1..=origin + size).contains(&value);
    near(x, MIX_ORIGIN.0) && near(y, MIX_ORIGIN.1) && near(z, MIX_ORIGIN.2)
}

/// Knuth's MMIX generator: repeatable, and good enough to shuffle blocks.
const fn next_random(state: u64) -> u64 {
    state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407)
}
