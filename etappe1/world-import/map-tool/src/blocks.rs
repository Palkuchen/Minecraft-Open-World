use std::collections::BTreeSet;

use dump_format::{CHUNK_WIDTH, ChunkDump};
use eyre::{Result, ensure};

use crate::{catalog::DefaultStates, original::Chunk, pack::is_in_mix};

const AIR: &str = "minecraft:air";

#[derive(Default)]
pub struct BlockResult {
    pub compared: usize,
    pub solid: usize,
    pub states: BTreeSet<String>,
    pub differences: Vec<String>,
    pub differences_in_mix: Vec<String>,
}

pub fn compare(
    original: &Chunk,
    defaults: &DefaultStates,
    dump: &ChunkDump,
    result: &mut BlockResult,
) -> Result<()> {
    let count = dump.blocks.iter().map(|(_, run)| *run as usize).sum();
    let expected = original.blocks(defaults, dump.min_y, count)?;
    let actual = dump.blocks.iter().flat_map(|(index, run)| {
        std::iter::repeat_n(&dump.palette[*index as usize], *run as usize)
    });
    ensure!(count > 0, "chunk {} {} is empty", dump.x, dump.z);
    for (index, (expected, actual)) in expected.iter().zip(actual).enumerate() {
        result.compared += 1;
        if expected != AIR {
            result.solid += 1;
            if !result.states.contains(expected) {
                result.states.insert(expected.clone());
            }
        }
        if expected != actual {
            let place = position(dump, index);
            let (x, y, z) = place;
            let differences = if is_in_mix(place) {
                &mut result.differences_in_mix
            } else {
                &mut result.differences
            };
            differences.push(format!("{x} {y} {z}: original {expected}, server {actual}"));
        }
    }
    Ok(())
}

fn position(dump: &ChunkDump, index: usize) -> (i32, i32, i32) {
    let width = CHUNK_WIDTH as i32;
    let index = index as i32;
    (
        dump.x * width + index % width,
        dump.min_y + index / (width * width),
        dump.z * width + index / width % width,
    )
}
