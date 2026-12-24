use figures::{
    item::SlotItem,
    state::{Belongings, Body, Experience, Vitals},
};
use pumpkin_plugin_api::{ItemStack, Player};

use super::{
    capture::{INVENTORY_SLOTS, STORAGE_SLOTS},
    effects::restore_effect,
};

pub use super::items::restore_item;

/// An item this server cannot read must not vanish, so nothing is applied until all are readable.
pub struct ReadyItems {
    inventory: Vec<Option<ItemStack>>,
    storage: Vec<Option<ItemStack>>,
    loose: Vec<ItemStack>,
}

pub fn prepare_items(belongings: &Belongings) -> Result<ReadyItems, String> {
    let loose = belongings.loose.iter().map(restore_item);
    Ok(ReadyItems {
        inventory: read_slots(&belongings.inventory, INVENTORY_SLOTS)?,
        storage: read_slots(&belongings.storage, STORAGE_SLOTS)?,
        loose: loose
            .collect::<Option<_>>()
            .ok_or("unreadable loose item")?,
    })
}

pub async fn restore_belongings(player: &Player, belongings: &Belongings, items: ReadyItems) {
    for (slot, item) in (0u8..).zip(items.inventory) {
        player.set_inventory_item(slot, item).await;
    }
    for (slot, item) in (0u8..).zip(items.storage) {
        player.set_ender_chest_item(slot, item).await;
    }
    let inventory = player.get_inventory();
    inventory.set_cursor_item(None).await;
    for item in items.loose {
        inventory.give_item(item, true).await;
    }
    restore_experience(player, &belongings.experience).await;
}

pub async fn restore_body(player: &Player, body: &Body) {
    player.clear_effects();
    for effect in body.effects.iter().filter_map(restore_effect) {
        player.add_effect(effect).await;
    }
    restore_vitals(player, &body.vitals).await;
}

/// Takes everything away from a figure whose death is saved.
pub async fn strip(player: &Player) {
    let inventory = player.get_inventory();
    inventory.set_cursor_item(None).await;
    inventory.clear_all().await;
    player.get_ender_chest().clear().await;
    restore_experience(player, &Experience::default()).await;
}

fn read_slots(items: &[SlotItem], size: u8) -> Result<Vec<Option<ItemStack>>, String> {
    let mut slots: Vec<Option<ItemStack>> = (0..size).map(|_| None).collect();
    for entry in items {
        let slot = slots
            .get_mut(usize::from(entry.slot))
            .ok_or_else(|| format!("unknown slot {}", entry.slot))?;
        let item = restore_item(&entry.item)
            .ok_or_else(|| format!("unreadable item in slot {}", entry.slot))?;
        *slot = Some(item);
    }
    Ok(slots)
}

async fn restore_vitals(player: &Player, vitals: &Vitals) {
    if (player.get_max_health() - vitals.max_health).abs() > f32::EPSILON {
        player.set_max_health(vitals.max_health);
    }
    player.set_health(vitals.health);
    player.set_absorption(vitals.absorption);
    player.set_food_level(vitals.food).await;
    player.set_saturation(vitals.saturation);
    player.set_exhaustion(vitals.exhaustion);
    player.send_health();
}

async fn restore_experience(player: &Player, experience: &Experience) {
    player.set_experience_level(experience.level).await;
    player.set_experience_progress(experience.progress).await;
    player.set_experience_points(experience.points).await;
}
