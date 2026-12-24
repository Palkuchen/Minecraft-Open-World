use pumpkin_plugin_api::{
    ItemStack, ItemStackExt, PersistentDataHolder, Player, TextComponent, common::Hand,
    text::NamedColor,
};

const NAMESPACE: &str = "combat";
const WEAPON_KEY: &str = "weapon";
const KEEL_BLADE: &str = "keel_blade";
const KEEL_BLADE_LOOK: &str = "iron_sword";
const KEEL_BLADE_NAME: &str = "Kielklinge";
const HINTS: [&str; 3] = [
    "Dreimal im Takt zuschlagen, der dritte Schlag ist der stärkste.",
    "Nebenhand-Taste (F): Abstoß in Laufrichtung.",
    "Ein Treffer, der beim Abstoß ins Leere geht, öffnet einen Konter.",
];

pub async fn create() -> ItemStack {
    let item = ItemStack::of(KEEL_BLADE_LOOK, 1);
    let name = TextComponent::text(KEEL_BLADE_NAME)
        .color_named(NamedColor::Gold)
        .italic(false);
    item.set_custom_name(Some(name)).await;
    item.set_lore(HINTS.iter().map(|hint| TextComponent::text(hint)).collect())
        .await;
    item.set_unbreakable(true).await;
    item.set_string(NAMESPACE, WEAPON_KEY, KEEL_BLADE).await;
    item
}

pub async fn is_held_by(player: &Player) -> bool {
    match player.get_item_in_hand(Hand::Right) {
        Some(item) => item.get_string(NAMESPACE, WEAPON_KEY).await.as_deref() == Some(KEEL_BLADE),
        None => false,
    }
}
