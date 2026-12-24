use combat_rules::fighter::Weapon;
use pumpkin_plugin_api::{
    Attribute, AttributeModifier, AttributeModifierSlot, ItemAttributeModifier, ItemStack,
    ItemStackExt, ModifierOperation, PersistentDataHolder, Player, TextComponent, common::Hand,
    text::NamedColor,
};

const NAMESPACE: &str = "combat";
const WEAPON_KEY: &str = "weapon";
const DODGE_HINTS: [&str; 2] = [
    "Nebenhand-Taste (F): Abstoß in Laufrichtung.",
    "Ein Treffer, der beim Abstoß ins Leere geht, öffnet einen Konter.",
];
const TICKS_PER_SECOND: f64 = 20.0;
/// What a player has without any item.
const BARE_ATTACK_SPEED: f64 = 4.0;
const BARE_REACH: f64 = 3.0;
/// The only name under which Pumpkin counts the attack speed of an item.
const SPEED_MODIFIER: &str = "minecraft:base_attack_speed";
const REACH_MODIFIER: &str = "combat:reach";

pub async fn create(key: &str, weapon: &Weapon) -> ItemStack {
    let item = ItemStack::of(&weapon.look, 1);
    let name = TextComponent::text(&weapon.name)
        .color_named(NamedColor::Gold)
        .italic(false);
    item.set_custom_name(Some(name)).await;
    let hints = std::iter::once(weapon.hint.as_str()).chain(DODGE_HINTS);
    item.set_lore(hints.map(TextComponent::text).collect())
        .await;
    item.set_unbreakable(true).await;
    // The client draws the charge at the crosshair and limits the reach with these two.
    item.clear_attribute_modifiers().await;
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
