use std::{collections::HashMap, fs, path::Path};

use eyre::{Result, ensure};
use fastnbt::Value;

use crate::region::{Region, region_files};

const DIMENSIONS: &str = "dimensions/minecraft";
const REGION_FOLDER: &str = "region";
/// Start of a chunk: a compound with an empty name.
const ROOT: [u8; 3] = [10, 0, 0];
const STRING_TAG: u8 = 8;
const NEW_KEY: &str = "status";
const OLD_KEY: &str = "Status";

/// Copies a world and makes its chunks readable for Pumpkin 0.3.0.
///
/// Minecraft 26.4 saves the state of a chunk as `status`. Pumpkin 0.3.0 only looks for `Status`,
/// takes every chunk for empty and generates it again, which destroys whatever was built there.
/// The copy carries both names. Everything else stays byte for byte the same.
pub fn run(source: &Path, target: &Path) -> Result<()> {
    ensure!(!target.exists(), "{} already exists", target.display());
    copy_folder(source, target)?;
    let mut patched = 0;
    for dimension in fs::read_dir(target.join(DIMENSIONS))? {
        let folder = dimension?.path().join(REGION_FOLDER);
        if !folder.is_dir() {
            continue;
        }
        for path in region_files(&folder)? {
            let mut region = Region::read(&path)?;
            for chunk in region.chunks.iter_mut().flatten() {
                patched += usize::from(add_old_status(chunk)?);
            }
            region.write(&path)?;
        }
    }
    println!("{patched} chunks prepared");
    Ok(())
}

fn add_old_status(chunk: &mut Vec<u8>) -> Result<bool> {
    ensure!(
        chunk.starts_with(&ROOT),
        "a chunk does not start as expected"
    );
    let fields: HashMap<String, Value> = fastnbt::from_bytes(chunk)?;
    let (None, Some(Value::String(status))) = (fields.get(OLD_KEY), fields.get(NEW_KEY)) else {
        return Ok(false);
    };
    let mut tag = vec![STRING_TAG];
    for text in [OLD_KEY, status] {
        tag.extend(u16::try_from(text.len())?.to_be_bytes());
        tag.extend(text.as_bytes());
    }
    chunk.splice(ROOT.len()..ROOT.len(), tag);
    Ok(true)
}

fn copy_folder(source: &Path, target: &Path) -> Result<()> {
    fs::create_dir_all(target)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let destination = target.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_folder(&entry.path(), &destination)?;
        } else {
            fs::copy(entry.path(), destination)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chunk(fields: &[(&str, &str)]) -> Vec<u8> {
        let fields: HashMap<&str, &str> = fields.iter().copied().collect();
        fastnbt::to_bytes(&fields).unwrap()
    }

    #[test]
    fn adds_the_old_name_and_keeps_the_rest() {
        let original = chunk(&[("status", "minecraft:full")]);
        let mut patched = original.clone();
        assert!(add_old_status(&mut patched).unwrap());
        let fields: HashMap<String, String> = fastnbt::from_bytes(&patched).unwrap();
        assert_eq!(fields["status"], "minecraft:full");
        assert_eq!(fields["Status"], "minecraft:full");
        assert!(patched.ends_with(&original[ROOT.len()..]));
    }

    #[test]
    fn leaves_chunks_with_the_old_name_alone() {
        let original = chunk(&[("Status", "minecraft:full")]);
        let mut patched = original.clone();
        assert!(!add_old_status(&mut patched).unwrap());
        assert_eq!(patched, original);
    }
}
