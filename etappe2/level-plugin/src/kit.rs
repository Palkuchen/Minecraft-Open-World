//! What a new figure starts with. The odd values help tests to recognise every lost or changed one.

use figures::death::Heritage;
use pumpkin_plugin_api::{Enchantment, ItemStack, ItemStackExt, Player, TextComponent};

use crate::convert::restore::restore_item;

const HEALTH: f32 = 20.0;
/// Below the level at which natural healing starts.
const FOOD: u8 = 17;
const EXPERIENCE_LEVEL: i32 = 3;
const SWORD_SLOT: u8 = 0;
const FIRST_TOKEN_SLOT: u8 = 1;
const BREAD_SLOT: u8 = 8;
const BOOTS_SLOT: u8 = 36;
const SHIELD_SLOT: u8 = 40;
const SWORD_DAMAGE: i32 = 7;
const SHARPNESS: u32 = 2;
const BREAD_COUNT: u8 = 5;

pub async fn equip(player: &Player, figure: i64, tokens: u8, heritage: &Heritage) {
    let sword = ItemStack::of("iron_sword", 1);
    sword.set_damage(SWORD_DAMAGE).await;
    sword
        .add_enchantment(Enchantment::Sharpness, SHARPNESS)
        .await;
    let mut items = vec![
        (SWORD_SLOT, sword),
        (BREAD_SLOT, ItemStack::of("bread", BREAD_COUNT)),
        (BOOTS_SLOT, ItemStack::of("leather_boots", 1)),
        (SHIELD_SLOT, ItemStack::of("shield", 1)),
    ];
    for number in 0..tokens {
        items.push((FIRST_TOKEN_SLOT + number, token(figure, number).await));
    }
    for (slot, item) in items {
        player.set_inventory_item(slot, Some(item)).await;
    }
    for entry in &heritage.storage {
        player
            .set_ender_chest_item(entry.slot, restore_item(&entry.item))
            .await;
    }
    player.set_health(HEALTH);
    player.set_food_level(FOOD).await;
    player.set_experience_level(EXPERIENCE_LEVEL).await;
    player.send_health();
}

/// Exists only once in all levels, so a test can find every lost or doubled one.
async fn token(figure: i64, number: u8) -> ItemStack {
    let token = ItemStack::of("paper", 1);
    let name = TextComponent::text(&format!("Marke {figure}-{number}"));
    token.set_custom_name(Some(name)).await;
    token
}
