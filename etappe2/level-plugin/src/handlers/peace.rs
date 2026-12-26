//! Players cannot hurt each other. Pumpkin's own setting would also protect every enemy from them.

use std::sync::Arc;

use pumpkin_plugin_api::{
    EntityType, Server,
    events::{EntityDamageByEntityEvent, EventHandler, EventRef, PlayerInteractEntityEvent},
    events_wit::EntityInteractionAction,
    world::{Entity, World},
};

use crate::Hub;

pub struct Peace(pub Arc<Hub>);

impl EventHandler<PlayerInteractEntityEvent> for Peace {
    async fn handle(&self, server: Server, event: EventRef<'_, PlayerInteractEntityEvent>) {
        let Ok(mut attack) = event.get() else { return };
        if !matches!(attack.action, EntityInteractionAction::Attack) {
            return;
        }
        let Ok(world) = self.0.world(&server) else {
            return;
        };
        if is_figure(&world, attack.entity_id) {
            attack.cancelled = true;
            let _ = event.set(attack);
        }
    }
}

/// Also covers everybody who only stands next to the target of a strike.
impl EventHandler<EntityDamageByEntityEvent> for Peace {
    async fn handle(&self, _server: Server, event: EventRef<'_, EntityDamageByEntityEvent>) {
        let Ok(mut damage) = event.get() else { return };
        let world = &damage.target_world;
        let shooter = damage
            .shooter_uuid
            .and_then(|id| world.get_entity_by_uuid(id));
        let is_from_player =
            shooter.is_some_and(|entity| is_player(&entity)) || is_figure(world, damage.damager_id);
        if is_from_player && is_figure(world, damage.entity_id) {
            damage.cancelled = true;
            let _ = event.set(damage);
        }
    }
}

/// A player, or the stand-in of one whose connection broke.
fn is_figure(world: &World, entity_id: i32) -> bool {
    let entity = world.get_entity_by_id(entity_id);
    entity.is_some_and(|entity| is_player(&entity) || entity.get_type() == EntityType::Mannequin)
}

fn is_player(entity: &Entity) -> bool {
    entity.get_type() == EntityType::Player
}
