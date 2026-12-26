//! Writes down who hits whom, for the death log and to know who is fighting.

use std::sync::Arc;

use figures::rules::combat::HitTaken;
use pumpkin_plugin_api::{
    EntityType, Server,
    events::{EntityDamageByEntityEvent, EntityDamageEvent, EventHandler, EventRef},
    world::Entity,
};

use crate::Hub;

pub struct HitLog(pub Arc<Hub>);
pub struct AttackerLog(pub Arc<Hub>);

impl EventHandler<EntityDamageEvent> for HitLog {
    async fn handle(&self, _server: Server, event: EventRef<'_, EntityDamageEvent>) {
        let Ok(damage) = event.get() else { return };
        let mut presence = self.0.roster.lock();
        let Some(resident) = presence.by_entity(damage.entity_id) else {
            return;
        };
        let victim = damage.target_world.get_entity_by_id(damage.entity_id);
        let living = victim.and_then(|entity| entity.as_living());
        resident.combat.hit_taken(HitTaken {
            tick: self.0.clock.now(),
            damage: damage.damage,
            health_before: living.map_or(0.0, |living| living.get_health()),
            kind: format!("{:?}", damage.damage_type),
            attacker: self.0.attackers.take(damage.entity_id, self.0.clock.now()),
        });
    }
}

impl EventHandler<EntityDamageByEntityEvent> for AttackerLog {
    async fn handle(&self, _server: Server, event: EventRef<'_, EntityDamageByEntityEvent>) {
        let Ok(damage) = event.get() else { return };
        if damage.cancelled {
            return;
        }
        let world = &damage.target_world;
        let shooter = damage
            .shooter_uuid
            .and_then(|id| world.get_entity_by_uuid(id));
        let Some(attacker) = shooter.or_else(|| world.get_entity_by_id(damage.damager_id)) else {
            return;
        };
        let mut presence = self.0.roster.lock();
        if let Some(victim) = presence.by_entity(damage.entity_id) {
            victim.combat.name_attacker(name_of(&attacker));
        }
        if let Some(fighter) = presence.by_entity(attacker.get_id().cast_signed()) {
            fighter.combat.hit_given(self.0.clock.now());
        }
    }
}

fn name_of(entity: &Entity) -> String {
    match entity.get_custom_name() {
        Some(name) => name.get_text(),
        None if entity.get_type() == EntityType::Player => entity.get_name().get_text(),
        None => format!("{:?}", entity.get_type()),
    }
}
