use std::collections::{BTreeMap, HashMap};

use dump_format::ChunkDump;
use eyre::Result;
use fastnbt::{DeOpts, Value};

use crate::original::Chunk;

/// Place and bookkeeping. They are compared separately or mean nothing to players.
const IGNORED_FIELDS: [&str; 4] = ["x", "y", "z", "keepPacked"];

type Fields = BTreeMap<String, Value>;

#[derive(Default)]
pub struct BlockEntityResult {
    pub compared: usize,
    pub differences: Vec<String>,
    pub by_field: BTreeMap<(String, String), usize>,
}

pub fn compare(original: &Chunk, dump: &ChunkDump, result: &mut BlockEntityResult) -> Result<()> {
    let mut actual = HashMap::new();
    for entity in &dump.block_entities {
        if let Some(nbt) = &entity.nbt {
            let fields: Fields = fastnbt::from_bytes_with_opts(nbt, DeOpts::network_nbt())?;
            actual.insert(entity.pos, fields);
        }
    }
    for expected in &original.block_entities {
        result.compared += 1;
        let place = position(expected);
        let kind = match expected.get("id") {
            Some(Value::String(kind)) => kind.as_str(),
            _ => "unknown",
        };
        let mut count = |field: &str| {
            let key = (kind.to_owned(), field.to_owned());
            *result.by_field.entry(key).or_default() += 1;
        };
        let Some(found) = place.and_then(|place| actual.get(&place)) else {
            count("everything");
            result
                .differences
                .push(format!("{place:?} {kind}: missing on the server"));
            continue;
        };
        for (field, value) in expected {
            if IGNORED_FIELDS.contains(&field.as_str()) || is_same(value, found.get(field)) {
                continue;
            }
            count(field);
            result.differences.push(format!(
                "{place:?} {kind} {field}: original {value:?}, server {:?}",
                found.get(field)
            ));
        }
    }
    Ok(())
}

/// Minecraft reads a missing field as zero or empty, and a bare string as a text without style.
fn is_same(expected: &Value, actual: Option<&Value>) -> bool {
    let Some(actual) = actual else {
        return is_default(expected);
    };
    match (expected, actual) {
        (Value::Compound(expected), Value::Compound(actual)) => {
            let fields = expected.keys().chain(actual.keys());
            fields
                .into_iter()
                .all(|field| match (expected.get(field), actual.get(field)) {
                    (Some(left), right) => is_same(left, right),
                    (None, Some(right)) => is_default(right),
                    (None, None) => true,
                })
        }
        (Value::List(expected), Value::List(actual)) => {
            expected.len() == actual.len()
                && expected
                    .iter()
                    .zip(actual)
                    .all(|(left, right)| is_same(left, Some(right)))
        }
        (Value::String(text), Value::Compound(fields))
        | (Value::Compound(fields), Value::String(text)) => {
            fields.len() == 1 && fields.get("text") == Some(&Value::String(text.clone()))
        }
        _ => expected == actual,
    }
}

fn is_default(value: &Value) -> bool {
    match value {
        Value::Compound(fields) => fields.is_empty(),
        Value::List(items) => items.is_empty(),
        Value::String(text) => text.is_empty(),
        Value::Byte(number) => *number == 0,
        Value::Short(number) => *number == 0,
        Value::Int(number) => *number == 0,
        Value::Long(number) => *number == 0,
        _ => false,
    }
}

fn position(fields: &Fields) -> Option<(i32, i32, i32)> {
    let coordinate = |name: &str| match fields.get(name) {
        Some(Value::Int(number)) => Some(*number),
        _ => None,
    };
    Some((coordinate("x")?, coordinate("y")?, coordinate("z")?))
}
