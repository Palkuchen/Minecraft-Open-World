//! What a server holds in memory for one chunk, one JSON object per line.

use serde::{Deserialize, Serialize};

pub const CHUNK_WIDTH: usize = 16;

#[derive(Debug, Serialize, Deserialize)]
pub struct ChunkDump {
    pub x: i32,
    pub z: i32,
    pub min_y: i32,
    pub palette: Vec<String>,
    /// (palette index, run length), from the lowest block up, then by z, then by x.
    pub blocks: Vec<(u32, u32)>,
    pub block_entities: Vec<BlockEntityDump>,
    pub entities: Vec<EntityDump>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BlockEntityDump {
    pub pos: (i32, i32, i32),
    /// Unnamed root compound in the format of a Minecraft packet. Missing if the server lost it.
    pub nbt: Option<Vec<u8>>,
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct EntityDump {
    pub kind: String,
    pub pos: (f64, f64, f64),
}

/// The same notation that commands use, with sorted properties.
pub fn state_name(name: &str, mut properties: Vec<(String, String)>) -> String {
    if properties.is_empty() {
        return name.to_owned();
    }
    properties.sort();
    let list: Vec<String> = properties
        .iter()
        .map(|(key, value)| format!("{key}={value}"))
        .collect();
    format!("{name}[{}]", list.join(","))
}

/// Collects blocks in order and joins equal neighbours.
#[derive(Default)]
pub struct Runs(Vec<(u32, u32)>);

impl Runs {
    pub fn push(&mut self, index: u32) {
        match self.0.last_mut() {
            Some((last, count)) if *last == index => *count += 1,
            _ => self.0.push((index, 1)),
        }
    }

    pub fn finish(self) -> Vec<(u32, u32)> {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_properties() {
        let properties = vec![
            ("half".into(), "top".into()),
            ("facing".into(), "east".into()),
        ];
        assert_eq!(state_name("a:b", properties), "a:b[facing=east,half=top]");
        assert_eq!(state_name("a:b", Vec::new()), "a:b");
    }

    #[test]
    fn joins_equal_neighbours() {
        let mut runs = Runs::default();
        [3, 3, 1, 3].into_iter().for_each(|index| runs.push(index));
        assert_eq!(runs.finish(), [(3, 2), (1, 1), (3, 1)]);
    }
}
