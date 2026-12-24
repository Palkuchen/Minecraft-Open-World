use std::{
    collections::{BTreeMap, HashMap},
    fs,
    path::Path,
};

use dump_format::state_name;
use eyre::{OptionExt as _, Result};
use serde::Deserialize;

pub type Properties = BTreeMap<String, String>;

#[derive(Deserialize)]
struct Block {
    states: Vec<State>,
}

#[derive(Deserialize)]
struct State {
    #[serde(default)]
    properties: Properties,
    #[serde(default)]
    default: bool,
}

/// Every block state of the game, read from the report that Minecraft itself generates.
pub fn all_states(report: &Path) -> Result<Vec<String>> {
    Ok(read(report)?
        .into_iter()
        .flat_map(|(name, block)| {
            block
                .states
                .into_iter()
                .map(move |state| state_name(&name, state.properties.into_iter().collect()))
        })
        .collect())
}

/// Saved worlds leave default properties out. This puts them back.
pub struct DefaultStates(HashMap<String, Properties>);

impl DefaultStates {
    pub fn read(report: &Path) -> Result<Self> {
        let defaults = read(report)?.into_iter().filter_map(|(name, block)| {
            let default = block.states.into_iter().find(|state| state.default)?;
            Some((name, default.properties))
        });
        Ok(Self(defaults.collect()))
    }

    pub fn complete(&self, name: &str, given: &Properties) -> Result<String> {
        let defaults = self
            .0
            .get(name)
            .ok_or_eyre(format!("{name} is not a block of this version"))?;
        let mut properties = defaults.clone();
        properties.extend(given.clone());
        Ok(state_name(name, properties.into_iter().collect()))
    }
}

fn read(report: &Path) -> Result<BTreeMap<String, Block>> {
    Ok(serde_json::from_slice(&fs::read(report)?)?)
}
