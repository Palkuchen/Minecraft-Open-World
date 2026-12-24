use std::collections::HashMap;

use dump_format::state_name;
use pumpkin_plugin_api::world::{block_state_to_info, get_block_state_by_id};

const NO_BLOCK_ENTITY: u16 = u16::MAX;

#[derive(Clone)]
pub struct StateInfo {
    pub name: String,
    pub has_block_entity: bool,
}

/// Looks every block state up once, because each question to the server costs time.
#[derive(Default)]
pub struct StateNames(HashMap<u16, StateInfo>);

impl StateNames {
    pub fn get(&mut self, id: u16) -> &StateInfo {
        self.0.entry(id).or_insert_with(|| look_up(id))
    }
}

fn look_up(id: u16) -> StateInfo {
    let name = block_state_to_info(id).map_or_else(
        || format!("unknown:{id}"),
        |info| state_name(&info.name, info.properties),
    );
    let has_block_entity =
        get_block_state_by_id(id).is_some_and(|state| state.block_entity_type != NO_BLOCK_ENTITY);
    StateInfo {
        name,
        has_block_entity,
    }
}
