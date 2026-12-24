use std::{collections::HashMap, sync::Arc};

use combat_rules::enemy::Description;

macro_rules! enemy_file {
    ($name:literal) => {
        (
            $name,
            include_str!(concat!("../../../enemies/", $name, ".toml")),
        )
    };
}

const FILES: [(&str, &str); 4] = [
    enemy_file!("schlicklaeufer"),
    enemy_file!("tranwerfer"),
    enemy_file!("pollerknecht"),
    enemy_file!("testboss"),
];

/// All enemies this plugin knows, by the name of their file.
pub struct Library(HashMap<&'static str, Arc<Description>>);

impl Library {
    pub fn load() -> Result<Self, String> {
        FILES
            .iter()
            .map(|(key, text)| match Description::parse(text) {
                Ok(description) => Ok((*key, Arc::new(description))),
                Err(error) => Err(format!("{key}: {error}")),
            })
            .collect::<Result<_, _>>()
            .map(Self)
    }

    pub fn find(&self, key: &str) -> Option<Arc<Description>> {
        self.0.get(key).map(Arc::clone)
    }
}
