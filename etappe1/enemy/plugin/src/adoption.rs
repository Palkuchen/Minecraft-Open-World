use pumpkin_plugin_api::{
    text::TextComponent,
    world::{Entity, World},
};

use crate::warning::WARNING_TAG;

const ENEMY_TAG: &str = "test_enemy";
const ENEMY_NAME: &str = "Testgegner";

/// Takes over every mob with the enemy tag, so `/summon` and saved worlds both work.
pub async fn adopt_new(world: &World, is_known: impl Fn(i32) -> bool) -> Vec<i32> {
    let mut adopted = Vec::new();
    for entity in world.get_entities() {
        let id = entity_id(&entity);
        if is_known(id) || !entity.has_scoreboard_tag(ENEMY_TAG) {
            continue;
        }
        let Some(mob) = entity.as_mob() else { continue };
        mob.clear_ai_goals().await;
        entity.set_custom_name(TextComponent::text(ENEMY_NAME));
        entity.set_custom_name_visible(true);
        adopted.push(id);
    }
    adopted
}

/// A crash in the middle of an attack leaves the warning in the saved world.
pub fn remove_leftover_warnings(world: &World, is_known: impl Fn(i32) -> bool) {
    for entity in world.get_entities() {
        if entity.has_scoreboard_tag(WARNING_TAG) && !is_known(entity_id(&entity)) {
            entity.remove();
        }
    }
}

pub fn entity_id(entity: &Entity) -> i32 {
    entity.get_id().cast_signed()
}
