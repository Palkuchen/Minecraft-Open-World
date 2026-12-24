use std::{
    fs,
    io::{Read, Write as _},
    path::{Path, PathBuf},
};

use eyre::{OptionExt as _, Result, WrapErr as _, bail, ensure};
use fastnbt::Value;
use flate2::{
    Compression,
    read::{GzDecoder, ZlibDecoder},
    write::ZlibEncoder,
};
use serde::de::DeserializeOwned;

const SECTOR: usize = 4096;
const TABLE_ENTRY: usize = 4;
const CHUNKS_PER_REGION: usize = SECTOR / TABLE_ENTRY;
/// Offsets, then timestamps.
const TABLES: usize = 2 * SECTOR;
const LENGTH_FIELD: usize = 4;
const MAX_SECTORS_PER_CHUNK: usize = 255;
const GZIP: u8 = 1;
const ZLIB: u8 = 2;
const UNCOMPRESSED: u8 = 3;

/// One `.mca` file with its chunks as plain NBT. Written without Pumpkin code on purpose, so that
/// a mistake there cannot hide itself.
pub struct Region {
    pub chunks: Vec<Option<Vec<u8>>>,
    timestamps: Vec<u8>,
}

impl Region {
    pub fn read(path: &Path) -> Result<Self> {
        let data = fs::read(path)?;
        if data.is_empty() {
            return Ok(Self {
                chunks: vec![None; CHUNKS_PER_REGION],
                timestamps: vec![0; SECTOR],
            });
        }
        let chunks = (0..CHUNKS_PER_REGION)
            .map(|index| unpack_chunk(&data, index))
            .collect::<Result<_>>()
            .wrap_err_with(|| path.display().to_string())?;
        let timestamps = data
            .get(SECTOR..TABLES)
            .ok_or_eyre("the region file is cut off")?;
        Ok(Self {
            chunks,
            timestamps: timestamps.to_vec(),
        })
    }

    pub fn write(&self, path: &Path) -> Result<()> {
        let mut offsets = Vec::with_capacity(SECTOR);
        let mut body = Vec::new();
        for chunk in &self.chunks {
            let Some(nbt) = chunk else {
                offsets.extend([0; TABLE_ENTRY]);
                continue;
            };
            let first = (TABLES + body.len()) / SECTOR;
            let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
            encoder.write_all(nbt)?;
            let packed = encoder.finish()?;
            body.extend(u32::try_from(packed.len() + 1)?.to_be_bytes());
            body.push(ZLIB);
            body.extend(packed);
            body.resize(body.len().next_multiple_of(SECTOR), 0);
            let sectors = (TABLES + body.len()) / SECTOR - first;
            ensure!(sectors <= MAX_SECTORS_PER_CHUNK, "a chunk is too large");
            offsets.extend(u32::try_from(first << 8 | sectors)?.to_be_bytes());
        }
        fs::write(path, [offsets, self.timestamps.clone(), body].concat())?;
        Ok(())
    }
}

fn unpack_chunk(region: &[u8], index: usize) -> Result<Option<Vec<u8>>> {
    let entry = read_u32(region, index * TABLE_ENTRY)?;
    if entry == 0 {
        return Ok(None);
    }
    let start = (entry >> 8) as usize * SECTOR;
    let length = read_u32(region, start)? as usize;
    let stored = region
        .get(start + LENGTH_FIELD..start + LENGTH_FIELD + length)
        .ok_or_eyre("a chunk is cut off")?;
    let (compression, body) = stored.split_first().ok_or_eyre("a chunk is empty")?;
    let mut nbt = Vec::new();
    match *compression {
        GZIP => GzDecoder::new(body).read_to_end(&mut nbt)?,
        ZLIB => ZlibDecoder::new(body).read_to_end(&mut nbt)?,
        UNCOMPRESSED => Read::read_to_end(&mut &*body, &mut nbt)?,
        other => bail!("chunk compression {other} is not supported"),
    };
    Ok(Some(nbt))
}

fn read_u32(data: &[u8], start: usize) -> Result<u32> {
    let bytes = data
        .get(start..start + 4)
        .ok_or_eyre("the region file is cut off")?;
    Ok(u32::from_be_bytes(bytes.try_into()?))
}

pub fn region_files(folder: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(folder).wrap_err_with(|| folder.display().to_string())? {
        let path = entry?.path();
        if path.extension().is_some_and(|extension| extension == "mca") {
            files.push(path);
        }
    }
    Ok(files)
}

pub fn read_folder<T: DeserializeOwned>(folder: &Path) -> Result<Vec<T>> {
    let mut chunks = Vec::new();
    for path in region_files(folder)? {
        for nbt in Region::read(&path)?.chunks.into_iter().flatten() {
            chunks.push(fastnbt::from_bytes(&nbt)?);
        }
    }
    Ok(chunks)
}

pub fn as_f64(value: &Value) -> Option<f64> {
    match value {
        Value::Double(number) => Some(*number),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn written_regions_read_back_the_same() {
        let mut chunks = vec![None; CHUNKS_PER_REGION];
        chunks[0] = Some(vec![1; 10]);
        chunks[1023] = Some((0..50_000u32).flat_map(u32::to_be_bytes).collect());
        let region = Region {
            chunks,
            timestamps: vec![7; SECTOR],
        };
        let path = std::env::temp_dir().join(format!("region-{}.mca", std::process::id()));
        region.write(&path).unwrap();
        let read = Region::read(&path).unwrap();
        fs::remove_file(&path).unwrap();
        assert_eq!(read.chunks, region.chunks);
        assert_eq!(read.timestamps, region.timestamps);
    }
}
