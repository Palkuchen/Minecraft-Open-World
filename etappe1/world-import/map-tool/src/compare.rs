use std::{
    fs::File,
    io::{BufRead as _, BufReader},
    path::Path,
};

use dump_format::ChunkDump;
use eyre::{OptionExt as _, Result};

use crate::{
    block_entities::{self, BlockEntityResult},
    blocks::{self, BlockResult},
    catalog::DefaultStates,
    entities::{self, EntityResult},
    original,
};

const REGION_FOLDER: &str = "dimensions/minecraft/overworld/region";
const ENTITY_FOLDER: &str = "dimensions/minecraft/overworld/entities";
const SHOWN_DIFFERENCES: usize = 20;

/// Compares the saved original with what the server held in memory.
pub fn run(report: &Path, world: &Path, dump: &Path) -> Result<bool> {
    let defaults = DefaultStates::read(report)?;
    let chunks = original::read(&world.join(REGION_FOLDER))?;
    let mut expected_entities = entities::read(&world.join(ENTITY_FOLDER))?;
    let mut block_result = BlockResult::default();
    let mut block_entity_result = BlockEntityResult::default();
    let mut entity_result = EntityResult::default();
    let mut chunk_count = 0;
    for line in BufReader::new(File::open(dump)?).lines() {
        let dumped: ChunkDump = serde_json::from_str(&line?)?;
        let place = (dumped.x, dumped.z);
        let original = chunks
            .get(&place)
            .ok_or_eyre("the original has no such chunk")?;
        blocks::compare(original, &defaults, &dumped, &mut block_result)?;
        block_entities::compare(original, &dumped, &mut block_entity_result)?;
        let expected = expected_entities.remove(&place).unwrap_or_default();
        entities::compare(expected, dumped.entities, &mut entity_result);
        chunk_count += 1;
    }
    println!("{chunk_count} chunks");
    println!(
        "blocks: {} compared, {} not air, {} different states, {} deviations outside the mixed cube, {} in it",
        block_result.compared,
        block_result.solid,
        block_result.states.len(),
        block_result.differences.len(),
        block_result.differences_in_mix.len()
    );
    show(&block_result.differences);
    show(&block_result.differences_in_mix);
    println!(
        "block entities: {} in the original, {} deviations",
        block_entity_result.compared,
        block_entity_result.differences.len()
    );
    for ((kind, field), count) in &block_entity_result.by_field {
        println!("  {kind} {field}: {count}");
    }
    show(&block_entity_result.differences);
    println!(
        "entities: {} in the original, {} deviations",
        entity_result.compared,
        entity_result.differences.len()
    );
    show(&entity_result.differences);
    Ok(block_result.solid > 0
        && block_result.differences.is_empty()
        && block_result.differences_in_mix.is_empty())
}

fn show(differences: &[String]) {
    for difference in differences.iter().take(SHOWN_DIFFERENCES) {
        println!("  {difference}");
    }
    if differences.len() > SHOWN_DIFFERENCES {
        println!("  ... {} more", differences.len() - SHOWN_DIFFERENCES);
    }
}
