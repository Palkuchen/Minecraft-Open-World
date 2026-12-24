use std::{
    collections::BTreeMap,
    fs::File,
    io::{BufRead as _, BufReader},
    path::Path,
};

use dump_format::ChunkDump;
use eyre::{Result, ensure};

type Place = (i32, i32);

/// Compares the blocks of two dumps of the same server, for example before and after a restart.
pub fn run(before: &Path, after: &Path) -> Result<bool> {
    let (before, after) = (read(before)?, read(after)?);
    ensure!(!before.is_empty(), "the first dump is empty");
    ensure!(
        before.keys().eq(after.keys()),
        "the dumps hold different chunks"
    );
    let mut compared = 0;
    let mut different = 0;
    for (old, new) in before.values().zip(after.values()) {
        ensure!(old.len() == new.len(), "the chunks have different heights");
        compared += old.len();
        different += old.iter().zip(new).filter(|(old, new)| old != new).count();
    }
    println!("blocks: {compared} compared, {different} deviations");
    Ok(different == 0)
}

fn read(dump: &Path) -> Result<BTreeMap<Place, Vec<String>>> {
    BufReader::new(File::open(dump)?)
        .lines()
        .map(|line| {
            let chunk: ChunkDump = serde_json::from_str(&line?)?;
            Ok(((chunk.x, chunk.z), blocks(&chunk)))
        })
        .collect()
}

fn blocks(chunk: &ChunkDump) -> Vec<String> {
    chunk
        .blocks
        .iter()
        .flat_map(|(index, run)| {
            std::iter::repeat_n(chunk.palette[*index as usize].clone(), *run as usize)
        })
        .collect()
}
