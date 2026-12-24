use std::{collections::BTreeMap, path::Path};

use dump_format::CHUNK_WIDTH;
use eyre::{Result, ensure};
use fastnbt::{LongArray, Value};
use serde::Deserialize;

use crate::{
    catalog::{DefaultStates, Properties},
    region::read_folder,
};

const FULL: &str = "minecraft:full";
const SECTION_BLOCKS: usize = CHUNK_WIDTH * CHUNK_WIDTH * CHUNK_WIDTH;
const MIN_BITS: u32 = 4;
const AIR: &str = "minecraft:air";

#[derive(Deserialize)]
pub struct Chunk {
    #[serde(rename = "xPos")]
    pub x: i32,
    #[serde(rename = "zPos")]
    pub z: i32,
    #[serde(alias = "Status")]
    status: String,
    sections: Vec<Section>,
    #[serde(default)]
    pub block_entities: Vec<BTreeMap<String, Value>>,
}

#[derive(Deserialize)]
struct Section {
    #[serde(rename = "Y")]
    y: i8,
    block_states: Option<BlockStates>,
}

#[derive(Deserialize)]
struct BlockStates {
    palette: Vec<PaletteEntry>,
    data: Option<LongArray>,
}

/// A block in its default state is saved as a bare name. In a list that also holds other states,
/// Minecraft wraps the bare name in a compound with an empty key.
#[derive(Deserialize)]
#[serde(untagged)]
enum PaletteEntry {
    Bare(String),
    Wrapped {
        #[serde(rename = "")]
        name: String,
    },
    Full {
        id: String,
        #[serde(default)]
        properties: Properties,
    },
}

impl PaletteEntry {
    fn state_name(&self, defaults: &DefaultStates) -> Result<String> {
        match self {
            Self::Bare(name) | Self::Wrapped { name } => {
                defaults.complete(name, &Properties::new())
            }
            Self::Full { id, properties } => defaults.complete(id, properties),
        }
    }
}

pub type Chunks = BTreeMap<(i32, i32), Chunk>;

pub fn read(region_folder: &Path) -> Result<Chunks> {
    let chunks: Vec<Chunk> = read_folder(region_folder)?;
    Ok(chunks
        .into_iter()
        .filter(|chunk| chunk.status == FULL)
        .map(|chunk| ((chunk.x, chunk.z), chunk))
        .collect())
}

impl Chunk {
    /// All blocks from `min_y` up, then by z, then by x. Sections that are not stored are air.
    pub fn blocks(
        &self,
        defaults: &DefaultStates,
        min_y: i32,
        count: usize,
    ) -> Result<Vec<String>> {
        let mut blocks = vec![AIR.to_owned(); count];
        for section in &self.sections {
            let Some(states) = &section.block_states else {
                continue;
            };
            let offset = (i32::from(section.y) * CHUNK_WIDTH as i32 - min_y)
                * (CHUNK_WIDTH * CHUNK_WIDTH) as i32;
            ensure!(
                offset >= 0 && offset as usize + SECTION_BLOCKS <= count,
                "section {} of chunk {} {} is outside the world",
                section.y,
                self.x,
                self.z
            );
            for (index, name) in states.names(defaults)?.into_iter().enumerate() {
                blocks[offset as usize + index] = name;
            }
        }
        Ok(blocks)
    }
}

impl BlockStates {
    fn names(&self, defaults: &DefaultStates) -> Result<Vec<String>> {
        let palette: Vec<String> = self
            .palette
            .iter()
            .map(|entry| entry.state_name(defaults))
            .collect::<Result<_>>()?;
        let Some(data) = &self.data else {
            ensure!(palette.len() == 1, "blocks are missing");
            return Ok(vec![palette[0].clone(); SECTION_BLOCKS]);
        };
        Ok(unpack(data, palette.len())
            .into_iter()
            .map(|index| palette[index].clone())
            .collect())
    }
}

/// Indices never cross the border between two longs.
fn unpack(data: &[i64], palette_size: usize) -> Vec<usize> {
    let bits = palette_size
        .next_power_of_two()
        .trailing_zeros()
        .max(MIN_BITS);
    let per_long = (i64::BITS / bits) as usize;
    let mask = (1u64 << bits) - 1;
    (0..SECTION_BLOCKS)
        .map(|index| {
            let word = data[index / per_long].cast_unsigned();
            ((word >> ((index % per_long) as u32 * bits)) & mask) as usize
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unpacks_five_bit_indices_with_padding() {
        let mut data = vec![0i64; SECTION_BLOCKS.div_ceil(12)];
        data[0] = 16 << 55 | 3;
        data[1] = 7;
        let indices = unpack(&data, 17);
        assert_eq!((indices[0], indices[11], indices[12]), (3, 16, 7));
    }
}
