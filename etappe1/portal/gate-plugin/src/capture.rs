use handover::snapshot::{Experience, Place, SlotItem, Snapshot, Vitals};
use pumpkin_plugin_api::Player;

use crate::{effects::capture_effect, items::capture_item};

pub const INVENTORY_SLOTS: u8 = 41;
pub const ENDER_CHEST_SLOTS: u8 = 27;

pub async fn capture(player: &Player, place: Place) -> Result<Box<Snapshot>, String> {
    Ok(Box::new(Snapshot {
        place,
        vitals: capture_vitals(player),
        experience: Experience {
            level: player.get_experience_level(),
            progress: player.get_experience_progress(),
            points: player.get_experience_points(),
        },
        selected_slot: player.get_selected_slot(),
        inventory: capture_inventory(player).await?,
        ender_chest: capture_ender_chest(player).await?,
        effects: player
            .get_active_effects()
            .iter()
            .map(capture_effect)
            .collect(),
    }))
}

pub fn current_place(player: &Player, level: &str) -> Place {
    let (x, y, z) = player.get_position();
    Place::At {
        level: level.to_owned(),
        x,
        y,
        z,
        yaw: player.get_yaw(),
        pitch: player.get_pitch(),
    }
}

fn capture_vitals(player: &Player) -> Vitals {
    Vitals {
        health: player.get_health(),
        max_health: player.get_max_health(),
        absorption: player.get_absorption(),
        food: player.get_food_level(),
        saturation: player.get_saturation(),
        exhaustion: player.get_exhaustion(),
    }
}

async fn capture_inventory(player: &Player) -> Result<Vec<SlotItem>, String> {
    let mut items = Vec::new();
    for slot in 0..INVENTORY_SLOTS {
        if let Some(item) = player.get_inventory_item(slot) {
            items.extend(capture_item(slot, item).await?);
        }
    }
    Ok(items)
}

async fn capture_ender_chest(player: &Player) -> Result<Vec<SlotItem>, String> {
    let mut items = Vec::new();
    for slot in 0..ENDER_CHEST_SLOTS {
        if let Some(item) = player.get_ender_chest_item(slot) {
            items.extend(capture_item(slot, item).await?);
        }
    }
    Ok(items)
}
