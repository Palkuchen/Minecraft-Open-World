use std::collections::HashMap;

/// The piece reaches from -HALF to HALF - 1 on both axes.
pub const HALF: i32 = 256;
pub const SIZE: usize = 2 * HALF as usize;
/// Below y = 0 there is only stone, above HEIGHT only air.
pub const HEIGHT: i32 = 192;
pub const AIR: u16 = 0;

/// All blocks of the piece. A state is written like in commands: `oak_log[axis=x]`.
pub struct Volume {
    blocks: Vec<u16>,
    states: Vec<String>,
    ids: HashMap<String, u16>,
}

impl Volume {
    pub fn new() -> Self {
        Self {
            blocks: vec![AIR; SIZE * SIZE * HEIGHT as usize],
            states: vec!["air".to_owned()],
            ids: HashMap::from([("air".to_owned(), AIR)]),
        }
    }

    pub fn id(&mut self, state: &str) -> u16 {
        if let Some(id) = self.ids.get(state) {
            return *id;
        }
        let id = u16::try_from(self.states.len()).expect("too many block states");
        self.states.push(state.to_owned());
        self.ids.insert(state.to_owned(), id);
        id
    }

    pub fn state(&self, id: u16) -> &str {
        &self.states[id as usize]
    }

    pub fn state_count(&self) -> usize {
        self.states.len()
    }

    pub fn get_id(&self, x: i32, y: i32, z: i32) -> u16 {
        index(x, y, z).map_or(AIR, |index| self.blocks[index])
    }

    pub fn get(&self, x: i32, y: i32, z: i32) -> &str {
        self.state(self.get_id(x, y, z))
    }

    /// Name without properties.
    pub fn kind(&self, x: i32, y: i32, z: i32) -> &str {
        let state = self.get(x, y, z);
        state.split_once('[').map_or(state, |(name, _)| name)
    }

    pub fn is_air(&self, x: i32, y: i32, z: i32) -> bool {
        self.get_id(x, y, z) == AIR
    }

    pub fn set_id(&mut self, x: i32, y: i32, z: i32, id: u16) {
        if let Some(index) = index(x, y, z) {
            self.blocks[index] = id;
        }
    }

    pub fn set(&mut self, x: i32, y: i32, z: i32, state: &str) {
        let id = self.id(state);
        self.set_id(x, y, z, id);
    }

    pub fn set_if_air(&mut self, x: i32, y: i32, z: i32, state: &str) {
        if self.is_air(x, y, z) {
            self.set(x, y, z, state);
        }
    }

    /// Both corners are included.
    pub fn fill(&mut self, from: (i32, i32, i32), to: (i32, i32, i32), state: &str) {
        let id = self.id(state);
        for y in from.1..=to.1 {
            for z in from.2..=to.2 {
                for x in from.0..=to.0 {
                    self.set_id(x, y, z, id);
                }
            }
        }
    }
}

fn index(x: i32, y: i32, z: i32) -> Option<usize> {
    (contains(x, z) && (0..HEIGHT).contains(&y))
        .then(|| (y as usize * SIZE + (z + HALF) as usize) * SIZE + (x + HALF) as usize)
}

pub fn contains(x: i32, z: i32) -> bool {
    (-HALF..HALF).contains(&x) && (-HALF..HALF).contains(&z)
}

/// Calls `visit` for every column of the piece.
pub fn columns(mut visit: impl FnMut(i32, i32)) {
    for z in -HALF..HALF {
        for x in -HALF..HALF {
            visit(x, z);
        }
    }
}
