use std::{collections::HashMap, sync::Arc};

use combat_rules::fighter::Weapon;

macro_rules! weapon_file {
    ($name:literal) => {
        (
            $name,
            include_str!(concat!("../../../weapons/", $name, ".toml")),
        )
    };
}

const FILES: [(&str, &str); 3] = [
    weapon_file!("kielklinge"),
    weapon_file!("netzmesser"),
    weapon_file!("ankerbeil"),
];

/// All weapons this plugin knows, by the name of their file. The first one is for beginners.
pub struct Armory {
    weapons: HashMap<&'static str, Arc<Weapon>>,
    first: Arc<Weapon>,
}

impl Armory {
    pub const KEYS: [&str; FILES.len()] = [FILES[0].0, FILES[1].0, FILES[2].0];

    pub fn load() -> Result<Self, String> {
        let weapons = FILES
            .iter()
            .map(|(key, text)| match Weapon::parse(text) {
                Ok(weapon) => Ok((*key, Arc::new(weapon))),
                Err(error) => Err(format!("{key}: {error}")),
            })
            .collect::<Result<HashMap<_, _>, _>>()?;
        let first = Arc::clone(&weapons[Self::KEYS[0]]);
        Ok(Self { weapons, first })
    }

    pub fn find(&self, key: &str) -> Option<&Arc<Weapon>> {
        self.weapons.get(key)
    }

    /// The Minecraft items that lend the weapons their looks.
    pub fn looks(&self) -> impl Iterator<Item = &str> {
        self.weapons.values().map(|weapon| weapon.look.as_str())
    }

    pub const fn first(&self) -> &Arc<Weapon> {
        &self.first
    }
}
