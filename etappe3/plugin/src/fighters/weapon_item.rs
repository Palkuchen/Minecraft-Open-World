use combat_rules::fighter::Weapon;
use pumpkin_plugin_api::{
    Attribute, AttributeModifier, AttributeModifierSlot, ItemAttributeModifier, ItemStack,
    ItemStackExt, ModifierOperation, PersistentDataHolder, Player, common::Hand,
    host::data_components::DataComponent,
};

use super::weapon_text;

const NAMESPACE: &str = "combat";
const WEAPON_KEY: &str = "weapon";
const TICKS_PER_SECOND: f64 = 20.0;
/// What a player has without any item.
const BARE_ATTACK_SPEED: f64 = 4.0;
const BARE_REACH: f64 = 3.0;
/// The only name under which Pumpkin counts the attack speed of an item.
const SPEED_MODIFIER: &str = "minecraft:base_attack_speed";
/// Minecraft's own lines about a weapon, in the format of the network protocol: split lines, show
/// the tooltip, hide two components, unbreakable (4) and attribute modifiers (16).
const HIDDEN_LINES: [u8; 5] = [1, 0, 2, 4, 16];
const REACH_MODIFIER: &str = "combat:reach";

pub async fn create(key: &str, weapon: &Weapon) -> ItemStack {
    let item = ItemStack::of(&weapon.look, 1);
    item.set_custom_name(Some(weapon_text::name(weapon))).await;
    item.set_lore(weapon_text::description(weapon)).await;
    item.set_unbreakable(true).await;
    // The client draws the charge at the crosshair and limits the reach with these two.
    for attribute in [Attribute::AttackDamage, Attribute::AttackSpeed] {
        item.remove_attribute_modifiers(attribute).await;
    }
    let speed = TICKS_PER_SECOND / weapon.recovery as f64 - BARE_ATTACK_SPEED;
    item.add_attribute_modifier(in_hand(Attribute::AttackSpeed, SPEED_MODIFIER, speed))
        .await;
    let reach = weapon.reach - BARE_REACH;
    item.add_attribute_modifier(in_hand(
        Attribute::EntityInteractionRange,
        REACH_MODIFIER,
        reach,
    ))
    .await;
    item.set_component(DataComponent::TooltipDisplay, HIDDEN_LINES.into())
        .await;
    item.set_string(NAMESPACE, WEAPON_KEY, key).await;
    item
}

/// The key of the weapon in the main hand.
pub async fn held_by(player: &Player) -> Option<String> {
    let item = player.get_item_in_hand(Hand::Right)?;
    item.get_string(NAMESPACE, WEAPON_KEY).await
}

fn in_hand(attribute: Attribute, id: &str, amount: f64) -> ItemAttributeModifier {
    ItemAttributeModifier {
        attribute,
        modifier: AttributeModifier {
            id: id.into(),
            amount,
            operation: ModifierOperation::Add,
        },
        slot: AttributeModifierSlot::MainHand,
    }
}
