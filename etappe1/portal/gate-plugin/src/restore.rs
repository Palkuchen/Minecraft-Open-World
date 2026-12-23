use handover::snapshot::{Experience, SlotItem, Snapshot, Vitals};
use pumpkin_plugin_api::{ItemStack, Player};

use crate::{
    capture::{ENDER_CHEST_SLOTS, INVENTORY_SLOTS},
    effects::restore_effect,
    items::restore_item,
};

/// An item this server cannot read must not vanish, so nothing is applied until all are readable.
pub struct ReadyItems {
    inventory: Vec<Option<ItemStack>>,
    ender_chest: Vec<Option<ItemStack>>,
}

pub fn prepare_items(snapshot: &Snapshot) -> Result<ReadyItems, String> {
    Ok(ReadyItems {
        inventory: read_slots(&snapshot.inventory, INVENTORY_SLOTS)?,
        ender_chest: read_slots(&snapshot.ender_chest, ENDER_CHEST_SLOTS)?,
    })
}

pub async fn restore(player: &Player, snapshot: &Snapshot, items: ReadyItems) {
    for (slot, item) in (0u8..).zip(items.inventory) {
        player.set_inventory_item(slot, item).await;
    }
    for (slot, item) in (0u8..).zip(items.ender_chest) {
        player.set_ender_chest_item(slot, item).await;
    }
    player
        .get_inventory()
        .set_selected_slot(snapshot.selected_slot);
    player.clear_effects();
    for effect in snapshot.effects.iter().filter_map(restore_effect) {
        player.add_effect(effect).await;
    }
    restore_vitals(player, &snapshot.vitals).await;
    restore_experience(player, &snapshot.experience).await;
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
