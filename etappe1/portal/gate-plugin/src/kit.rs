//! Gives new figures a fixed state, so a test can recognise every lost or changed value.

use pumpkin_plugin_api::{Enchantment, ItemStack, ItemStackExt, Player, TextComponent};

const HEALTH: f32 = 13.0;
/// Below the level at which natural healing starts.
const FOOD: u8 = 17;
const EXPERIENCE_LEVEL: i32 = 3;
const SWORD_SLOT: u8 = 0;
const BREAD_SLOT: u8 = 4;
const BOOTS_SLOT: u8 = 36;
const SHIELD_SLOT: u8 = 40;
const SWORD_DAMAGE: i32 = 7;
const SHARPNESS: u32 = 2;
const BREAD_COUNT: u8 = 5;

pub async fn equip(player: &Player) {
    let sword = ItemStack::of("iron_sword", 1);
    sword.set_damage(SWORD_DAMAGE).await;
    sword
        .add_enchantment(Enchantment::Sharpness, SHARPNESS)
        .await;
    sword
        .set_custom_name(Some(TextComponent::text("Testklinge")))
        .await;
    let items = [
        (SWORD_SLOT, sword),
        (BREAD_SLOT, ItemStack::of("bread", BREAD_COUNT)),
        (BOOTS_SLOT, ItemStack::of("leather_boots", 1)),
        (SHIELD_SLOT, ItemStack::of("shield", 1)),
    ];
    for (slot, item) in items {
        player.set_inventory_item(slot, Some(item)).await;
    }
    player.set_health(HEALTH);
    player.set_food_level(FOOD).await;
    player.set_experience_level(EXPERIENCE_LEVEL).await;
    player.send_health();
}
