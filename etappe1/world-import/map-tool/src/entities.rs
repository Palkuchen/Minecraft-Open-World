use std::{collections::BTreeMap, path::Path};

use dump_format::EntityDump;
use eyre::Result;
use fastnbt::Value;
use serde::Deserialize;

use crate::region::{as_f64, read_folder};

const POSITION_TOLERANCE: f64 = 0.01;
const NAMESPACE: &str = "minecraft:";

#[derive(Deserialize)]
struct EntityChunk {
    #[serde(rename = "Position")]
    position: fastnbt::IntArray,
    #[serde(rename = "Entities")]
    entities: Vec<SavedEntity>,
}

#[derive(Deserialize)]
struct SavedEntity {
    id: String,
    #[serde(rename = "Pos")]
    pos: Vec<Value>,
}

#[derive(Default)]
pub struct EntityResult {
    pub compared: usize,
    pub differences: Vec<String>,
}

pub fn read(folder: &Path) -> Result<BTreeMap<(i32, i32), Vec<EntityDump>>> {
    let chunks: Vec<EntityChunk> = read_folder(folder)?;
    Ok(chunks
        .into_iter()
        .map(|chunk| {
            let entities = chunk.entities.iter().map(to_dump).collect();
            ((chunk.position[0], chunk.position[1]), entities)
        })
        .collect())
}

pub fn compare(expected: Vec<EntityDump>, mut actual: Vec<EntityDump>, result: &mut EntityResult) {
    for entity in expected {
        result.compared += 1;
        match actual.iter().position(|found| is_same(&entity, found)) {
            Some(index) => {
                actual.swap_remove(index);
            }
            None => result
                .differences
                .push(format!("{entity:?}: missing on the server")),
        }
    }
    let extra = actual.iter();
    result
        .differences
        .extend(extra.map(|entity| format!("{entity:?}: not in the original")));
}

fn is_same(left: &EntityDump, right: &EntityDump) -> bool {
    let near = |a: f64, b: f64| (a - b).abs() <= POSITION_TOLERANCE;
    left.kind == right.kind
        && near(left.pos.0, right.pos.0)
        && near(left.pos.1, right.pos.1)
        && near(left.pos.2, right.pos.2)
}

/// The plugin API names entities without namespace and underscores.
fn to_dump(entity: &SavedEntity) -> EntityDump {
    let coordinate = |index: usize| entity.pos.get(index).and_then(as_f64).unwrap_or(f64::NAN);
    EntityDump {
        kind: entity.id.trim_start_matches(NAMESPACE).replace('_', ""),
        pos: (coordinate(0), coordinate(1), coordinate(2)),
    }
}
