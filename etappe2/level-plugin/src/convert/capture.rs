use figures::{
    item::{GroundItem, Nbt, SlotItem},
    state::{Belongings, Body, Experience, FigureState, Place, Vitals},
};
use pumpkin_plugin_api::{ItemStack, Player, uuid, world::Entity};

use super::{effects::capture_effect, items::capture_item};

pub const INVENTORY_SLOTS: u8 = 41;
pub const STORAGE_SLOTS: u8 = 27;

pub async fn capture(player: &Player) -> Result<FigureState, String> {
    Ok(FigureState {
        belongings: capture_belongings(player).await?,
        body: capture_body(player, place_of(player)),
    })
}

pub async fn capture_belongings(player: &Player) -> Result<Belongings, String> {
    let cursor = player.get_inventory().get_cursor_item();
    Ok(Belongings {
        money: 0,
        experience: Experience {
            level: player.get_experience_level(),
            progress: player.get_experience_progress(),
            points: player.get_experience_points(),
        },
        selected_slot: player.get_selected_slot(),
        inventory: capture_slots(INVENTORY_SLOTS, |slot| player.get_inventory_item(slot)).await?,
        storage: capture_slots(STORAGE_SLOTS, |slot| player.get_ender_chest_item(slot)).await?,
        loose: match cursor {
            Some(item) => capture_item(&item).await?.into_iter().collect(),
            None => Vec::new(),
        },
    })
}

pub fn capture_body(player: &Player, place: Place) -> Body {
    Body {
        place,
        vitals: Vitals {
            health: player.get_health(),
            max_health: player.get_max_health(),
            absorption: player.get_absorption(),
            food: player.get_food_level(),
            saturation: player.get_saturation(),
            exhaustion: player.get_exhaustion(),
        },
        effects: player
            .get_active_effects()
            .iter()
            .map(capture_effect)
            .collect(),
    }
}

pub fn place_of(player: &Player) -> Place {
    let (x, y, z) = player.get_position();
    Place::At {
        x,
        y,
        z,
        yaw: player.get_yaw(),
        pitch: player.get_pitch(),
    }
}

pub fn gate_place(player: &Player) -> Place {
    Place::Gate {
        offset_x: player.get_position().0,
        yaw: player.get_yaw(),
        pitch: player.get_pitch(),
    }
}

/// Returns nothing for entities that are not items.
pub async fn capture_ground_item(entity: &Entity) -> Result<Option<GroundItem>, String> {
    let Some(stack) = entity.get_item_stack() else {
        return Ok(None);
    };
    let (x, y, z) = entity.get_position();
    let item: Option<Nbt> = capture_item(&stack).await?;
    Ok(item.map(|item| GroundItem {
        key: uuid::to_string(entity.get_uuid()),
        x,
        y,
        z,
        item,
    }))
}

async fn capture_slots(
    count: u8,
    item_in: impl Fn(u8) -> Option<ItemStack>,
) -> Result<Vec<SlotItem>, String> {
    let mut items = Vec::new();
    for slot in 0..count {
        let Some(stack) = item_in(slot) else { continue };
        items.extend(
            capture_item(&stack)
                .await?
                .map(|item| SlotItem { slot, item }),
        );
    }
    Ok(items)
}
