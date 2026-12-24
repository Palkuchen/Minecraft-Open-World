use std::env;

use pumpkin_plugin_api::Result;

const VARIABLE: &str = "DUMP_CHUNKS";

/// A square of chunks that starts at chunk 0, 0.
#[derive(Clone, Copy)]
pub struct ChunkArea {
    size: i32,
}

impl ChunkArea {
    pub fn from_environment() -> Result<Self> {
        let text = env::var(VARIABLE).map_err(|error| format!("{VARIABLE}: {error}"))?;
        let size = text
            .parse()
            .map_err(|_| format!("{VARIABLE}: {text:?} is not a number"))?;
        Ok(Self { size })
    }

    pub fn chunks(self) -> impl Iterator<Item = (i32, i32)> {
        (0..self.size).flat_map(move |z| (0..self.size).map(move |x| (x, z)))
    }
}
