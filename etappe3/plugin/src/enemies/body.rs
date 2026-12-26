use std::sync::Arc;

use combat_rules::{enemy::Description, geometry::Point};
use pumpkin_plugin_api::{
    Attribute, LivingEntity, Server, TextComponent,
    server::CommandSender,
    world::{Entity, World},
};

use super::library::Library;
use crate::{
    convert::entity_id,
    fighters::{EMPTY_PART, FULL_PART, bar},
};

const ENEMY_TAG_PREFIX: &str = "enemy.";
/// Marks bodies that already have their health, so a restart of the server does not heal them.
const PREPARED_TAG: &str = "enemy_prepared";
const HEALTH_PARTS: f32 = 10.0;

/// Works like `/summon` with the tag of the enemy, so tests and players use the same way.
pub async fn summon(server: &Server, library: &Library, key: &str, place: Point) -> bool {
    summon_marked(server, library, key, place, None).await
}

/// The mark is another tag, by which the caller finds the enemy again.
pub async fn summon_marked(
    server: &Server,
    library: &Library,
    key: &str,
    place: Point,
    mark: Option<&str>,
) -> bool {
    let Some(description) = library.find(key) else {
        return false;
    };
    let mark = mark.map_or_else(String::new, |mark| format!(",\"{mark}\""));
    let command = format!(
        "summon minecraft:{} {} {} {} {{Tags:[\"{ENEMY_TAG_PREFIX}{key}\"{mark}],IsBaby:0b}}",
        description.body, place.x, place.y, place.z
    );
    server
        .execute_command(command, CommandSender::Console)
        .await;
    true
}

/// Takes over every mob with an enemy tag that is not known yet.
pub async fn adopt_new(
    world: &World,
    library: &Library,
    is_known: impl Fn(i32) -> bool,
) -> Vec<(i32, Arc<Description>)> {
    let mut adopted = Vec::new();
    for entity in world.get_entities() {
        let id = entity_id(&entity);
        if is_known(id) {
            continue;
        }
        let Some(description) = description_of(&entity, library) else {
            continue;
        };
        let Some(mob) = entity.as_mob() else { continue };
        mob.clear_ai_goals().await;
        if entity.add_scoreboard_tag(PREPARED_TAG) {
            let living = mob.as_living();
            living.set_attribute_base(Attribute::Armor, 0.0);
            set_full_health(&living, description.health);
            living.set_health(description.health as f32);
        }
        entity.set_custom_name_visible(true);
        adopted.push((id, description));
    }
    adopted
}

pub fn set_full_health(living: &LivingEntity, health: f64) {
    living.set_max_health(health as f32);
}

pub fn show_health(entity: &Entity, name: &str, share: f32) {
    let filled = (share * HEALTH_PARTS).ceil() as usize;
    let health = bar(FULL_PART, EMPTY_PART, filled, HEALTH_PARTS as usize);
    entity.set_custom_name(TextComponent::text(&format!("{name} {health}")));
}

fn description_of(entity: &Entity, library: &Library) -> Option<Arc<Description>> {
    entity
        .get_scoreboard_tags()
        .iter()
        .filter_map(|tag| tag.strip_prefix(ENEMY_TAG_PREFIX))
        .find_map(|key| library.find(key))
}
