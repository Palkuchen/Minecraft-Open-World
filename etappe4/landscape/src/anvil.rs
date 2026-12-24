use std::{collections::BTreeMap, fs, io::Write as _, path::Path};

use eyre::{Result, ensure};
use fastnbt::{LongArray, Value};
use flate2::{Compression, write::ZlibEncoder};
use serde::Serialize;

use crate::volume::{HALF, HEIGHT, Volume};

/// Minecraft 26.4
const DATA_VERSION: i32 = 5136;
const SECTOR: usize = 4096;
const ZLIB: u8 = 2;
const CHUNK: i32 = 16;
const CHUNKS_PER_REGION: i32 = 32;
const LOWEST_SECTION: i32 = -4;
const HIGHEST_SECTION: i32 = 19;
const MIN_BITS: u32 = 4;
const BIOME_CELL: i32 = 4;

#[derive(Serialize)]
struct Chunk {
    #[serde(rename = "DataVersion")]
    data_version: i32,
    #[serde(rename = "xPos")]
    x: i32,
    #[serde(rename = "yPos")]
    y: i32,
    #[serde(rename = "zPos")]
    z: i32,
    status: &'static str,
    #[serde(rename = "LastUpdate")]
    last_update: i64,
    #[serde(rename = "InhabitedTime")]
    inhabited_time: i64,
    sections: Vec<Section>,
    block_entities: Vec<Value>,
}

#[derive(Serialize)]
struct Section {
    #[serde(rename = "Y")]
    y: i8,
    block_states: Palette,
    biomes: Palette,
}

#[derive(Serialize)]
struct Palette {
    palette: Vec<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    data: Option<LongArray>,
}

/// Writes the piece in the format of Minecraft 26.4, without light. The server works that out.
pub fn write(
    volume: &Volume,
    biome: impl Fn(i32, i32) -> &'static str,
    folder: &Path,
) -> Result<()> {
    fs::create_dir_all(folder)?;
    let regions = HALF / CHUNK / CHUNKS_PER_REGION + 1;
    for region_z in -regions..regions {
        for region_x in -regions..regions {
            let path = folder.join(format!("r.{region_x}.{region_z}.mca"));
            write_region(volume, &biome, (region_x, region_z), &path)?;
        }
    }
    Ok(())
}

fn write_region(
    volume: &Volume,
    biome: &impl Fn(i32, i32) -> &'static str,
    region: (i32, i32),
    path: &Path,
) -> Result<()> {
    let limit = HALF / CHUNK;
    let (mut offsets, mut body) = (Vec::new(), Vec::new());
    for index in 0..CHUNKS_PER_REGION * CHUNKS_PER_REGION {
        let x = region.0 * CHUNKS_PER_REGION + index % CHUNKS_PER_REGION;
        let z = region.1 * CHUNKS_PER_REGION + index / CHUNKS_PER_REGION;
        if !(-limit..limit).contains(&x) || !(-limit..limit).contains(&z) {
            offsets.extend([0; 4]);
            continue;
        }
        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(&fastnbt::to_bytes(&chunk(volume, biome, x, z))?)?;
        let packed = encoder.finish()?;
        let first = 2 + body.len() / SECTOR;
        body.extend(u32::try_from(packed.len() + 1)?.to_be_bytes());
        body.push(ZLIB);
        body.extend(packed);
        body.resize(body.len().next_multiple_of(SECTOR), 0);
        let sectors = 2 + body.len() / SECTOR - first;
        ensure!(sectors <= usize::from(u8::MAX), "a chunk is too large");
        offsets.extend(u32::try_from(first << 8 | sectors)?.to_be_bytes());
    }
    if !body.is_empty() {
        fs::write(path, [offsets, vec![0; SECTOR], body].concat())?;
    }
    Ok(())
}

fn chunk(volume: &Volume, biome: &impl Fn(i32, i32) -> &'static str, x: i32, z: i32) -> Chunk {
    let sections = (LOWEST_SECTION..=HIGHEST_SECTION)
        .map(|y| Section {
            y: y as i8,
            block_states: blocks(volume, x * CHUNK, y * CHUNK, z * CHUNK),
            biomes: biomes(biome, x * CHUNK, z * CHUNK),
        })
        .collect();
    Chunk {
        data_version: DATA_VERSION,
        x,
        y: LOWEST_SECTION,
        z,
        status: "minecraft:full",
        last_update: 0,
        inhabited_time: 0,
        sections,
        block_entities: Vec::new(),
    }
}

fn blocks(volume: &Volume, x: i32, y: i32, z: i32) -> Palette {
    let mut cells = Vec::with_capacity((CHUNK * CHUNK * CHUNK) as usize);
    for dy in 0..CHUNK {
        for dz in 0..CHUNK {
            for dx in 0..CHUNK {
                cells.push(match y + dy {
                    height if height == LOWEST_SECTION * CHUNK => "bedrock",
                    height if height < 0 => "stone",
                    height if height >= HEIGHT => "air",
                    height => volume.get(x + dx, height, z + dz),
                });
            }
        }
    }
    pack(&cells, MIN_BITS, block_entry)
}

fn biomes(biome: &impl Fn(i32, i32) -> &'static str, x: i32, z: i32) -> Palette {
    let per_side = CHUNK / BIOME_CELL;
    let cells: Vec<&str> = (0..per_side * per_side * per_side)
        .map(|index| {
            let (dx, dz) = (index % per_side, index / per_side % per_side);
            biome(x + dx * BIOME_CELL + 2, z + dz * BIOME_CELL + 2)
        })
        .collect();
    pack(&cells, 1, |name| Value::String(format!("minecraft:{name}")))
}

/// Minecraft wraps a bare name in a compound with an empty key when others carry properties.
fn block_entry(state: &str) -> Value {
    let text = |value: &str| Value::String(value.to_owned());
    let Some((name, properties)) = state.split_once('[') else {
        return Value::Compound([(String::new(), text(&format!("minecraft:{state}")))].into());
    };
    let properties = properties
        .trim_end_matches(']')
        .split(',')
        .filter_map(|property| property.split_once('='))
        .map(|(key, value)| (key.to_owned(), text(value)))
        .collect();
    Value::Compound(
        [
            ("id".to_owned(), text(&format!("minecraft:{name}"))),
            ("properties".to_owned(), Value::Compound(properties)),
        ]
        .into(),
    )
}

/// Indices never cross the border between two longs.
fn pack(cells: &[&str], min_bits: u32, entry: impl Fn(&str) -> Value) -> Palette {
    let mut known = BTreeMap::new();
    let mut palette = Vec::new();
    let indices: Vec<u64> = cells
        .iter()
        .map(|cell| {
            *known.entry(*cell).or_insert_with(|| {
                palette.push(entry(cell));
                palette.len() as u64 - 1
            })
        })
        .collect();
    if palette.len() == 1 {
        return Palette {
            palette,
            data: None,
        };
    }
    let bits = palette
        .len()
        .next_power_of_two()
        .trailing_zeros()
        .max(min_bits);
    let data = indices
        .chunks((u64::BITS / bits) as usize)
        .map(|part| {
            let word = part
                .iter()
                .rev()
                .fold(0, |word, index| word << bits | index);
            word.cast_signed()
        })
        .collect();
    Palette {
        palette,
        data: Some(LongArray::new(data)),
    }
}
