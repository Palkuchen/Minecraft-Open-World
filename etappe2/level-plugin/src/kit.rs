//! What a new figure starts with.

use figures::death::Heritage;
use plugin_messages::{COMBAT_PLUGIN, ToCombat, encode};
use pumpkin_plugin_api::{
    Enchantment, ItemStack, ItemStackExt, Player, TextComponent, ipc::send_ipc_message,
};

use crate::{convert::restore::restore_item, level::Kit};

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
const FULL_FOOD: u8 = 20;
/// Food is the only way to heal, and a dead figure is lost for good.
const PROVISIONS: u8 = 16;

pub async fn equip(player: &Player, account: &str, figure: i64, kit: Kit, heritage: &Heritage) {
    player.set_health(HEALTH);
    match kit {
        Kit::Test { tokens } => equip_for_test(player, figure, tokens).await,
        Kit::Combat => equip_for_combat(player, account).await,
    }
    for entry in &heritage.storage {
        player
            .set_ender_chest_item(entry.slot, restore_item(&entry.item))
            .await;
    }
    player.send_health();
}

async fn equip_for_combat(player: &Player, account: &str) {
    player
        .set_inventory_item(BREAD_SLOT, Some(ItemStack::of("bread", PROVISIONS)))
        .await;
    player.set_food_level(FULL_FOOD).await;
    let arm = ToCombat::Arm {
        account: account.to_owned(),
    };
    let answer = send_ipc_message(COMBAT_PLUGIN.to_owned(), encode(&arm)).await;
    if !matches!(answer, Ok(Ok(_))) {
        tracing::error!("{account} begins without weapons: {answer:?}");
    }
}

async fn equip_for_test(player: &Player, figure: i64, tokens: u8) {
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
    player.set_food_level(FOOD).await;
    player.set_experience_level(EXPERIENCE_LEVEL).await;
}

/// Exists only once in all levels, so a test can find every lost or doubled one.
async fn token(figure: i64, number: u8) -> ItemStack {
    let token = ItemStack::of("paper", 1);
    let name = TextComponent::text(&format!("Marke {figure}-{number}"));
    token.set_custom_name(Some(name)).await;
    token
}
