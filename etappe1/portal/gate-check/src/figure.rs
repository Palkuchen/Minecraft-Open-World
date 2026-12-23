use azalea::{
    prelude::*,
    registry::{builtin::ItemKind, item::ItemStack},
};

const KIT_HEALTH: f32 = 13.0;
const KIT_FOOD: u32 = 17;
const KIT_ITEMS: [(ItemKind, i32); 4] = [
    (ItemKind::IronSword, 1),
    (ItemKind::Bread, 5),
    (ItemKind::LeatherBoots, 1),
    (ItemKind::Shield, 1),
];

/// Everything about a figure that must survive a crossing.
#[derive(Clone, PartialEq)]
pub struct Figure {
    health: f32,
    food: u32,
    saturation: f32,
    experience: String,
    selected_slot: u8,
    inventory: Vec<ItemStack>,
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
            inventory: bot.menu()?.slots(),
        })
    }

    pub fn with_slot(&self, selected_slot: u8) -> Self {
        Self {
            selected_slot,
            ..self.clone()
        }
    }

    pub fn is_equipped(&self) -> bool {
        [ItemKind::IronSword, ItemKind::Bread]
            .iter()
            .all(|kind| self.inventory.iter().any(|item| item.kind() == *kind))
    }

    /// Names what differs from the kit every new figure starts with.
    pub fn kit_problem(&self) -> Option<String> {
        let total: i32 = self.inventory.iter().map(ItemStack::count).sum();
        let kit_total: i32 = KIT_ITEMS.iter().map(|(_, count)| count).sum();
        let has_items = KIT_ITEMS.iter().all(|(kind, count)| {
            let owned = self.inventory.iter().filter(|item| item.kind() == *kind);
            owned.map(ItemStack::count).sum::<i32>() == *count
        });
        let is_untouched = has_items
            && total == kit_total
            && self.food == KIT_FOOD
            && (self.health - KIT_HEALTH).abs() < f32::EPSILON;
        (!is_untouched).then(|| {
            format!(
                "not the test kit: {} health, {} food, {total} items",
                self.health, self.food
            )
        })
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
        for (slot, (before, after)) in self.inventory.iter().zip(&other.inventory).enumerate() {
            if before != after {
                found.push(format!("slot {slot}: {before:?} became {after:?}"));
            }
        }
        found
    }
}
