use azalea::prelude::*;

/// Everything about a figure that must survive a crossing.
#[derive(Clone, PartialEq)]
pub struct Figure {
    health: f32,
    food: u32,
    saturation: f32,
    experience: String,
    selected_slot: u8,
    inventory: String,
}

impl Figure {
    pub fn of(bot: &Client) -> eyre::Result<Self> {
        let hunger = bot.hunger()?;
        Ok(Self {
            health: bot.health()?,
            food: hunger.food,
            saturation: hunger.saturation,
            experience: format!("{:?}", bot.experience()?),
            selected_slot: bot.selected_hotbar_slot()?,
            inventory: format!("{:?}", bot.menu()?),
        })
    }

    pub fn with_slot(&self, selected_slot: u8) -> Self {
        Self {
            selected_slot,
            ..self.clone()
        }
    }

    pub fn is_equipped(&self) -> bool {
        self.inventory.contains("Bread") && self.inventory.contains("IronSword")
    }

    pub fn differences(&self, other: &Self) -> Vec<String> {
        let mut found = Vec::new();
        let mut compare = |name: &str, before: String, after: String| {
            if before != after {
                found.push(format!("{name}: {before} became {after}"));
            }
        };
        compare("health", self.health.to_string(), other.health.to_string());
        compare("food", self.food.to_string(), other.food.to_string());
        compare(
            "saturation",
            self.saturation.to_string(),
            other.saturation.to_string(),
        );
        compare(
            "experience",
            self.experience.clone(),
            other.experience.clone(),
        );
        compare(
            "selected slot",
            self.selected_slot.to_string(),
            other.selected_slot.to_string(),
        );
        compare("inventory", self.inventory.clone(), other.inventory.clone());
        found
    }
}
