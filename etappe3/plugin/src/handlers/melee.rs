//! Pumpkin runs its own attack, so experience and credit for a kill still work. These handlers
//! only replace its numbers with those of the rules.

use pumpkin_plugin_api::{
    Server,
    events::{
        EntityDamageByEntityEvent, EntityKnockbackByEntityEvent, EntityKnockbackEvent,
        EventHandler, EventRef, PlayerInteractEntityEvent,
    },
    events_wit::EntityInteractionAction,
};

use super::Handler;
use crate::convert::age_of_world;

impl EventHandler<PlayerInteractEntityEvent> for Handler {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerInteractEntityEvent>) {
        let Ok(mut attack) = event.get() else { return };
        if attack.cancelled || !matches!(attack.action, EntityInteractionAction::Attack) {
            return;
        }
        let now = age_of_world(&attack.player);
        if !self.0.fighters.is_armed(&attack.player, now).await {
            self.0
                .fighters
                .with(&attack.player, |combatant| combatant.blow = None);
            return;
        }
        if !self
            .0
            .fighters
            .strike(&attack.player, attack.entity_id, now)
        {
            attack.cancelled = true;
            let _ = event.set(attack);
        }
    }
}

impl EventHandler<EntityDamageByEntityEvent> for Handler {
    async fn handle(&self, _server: Server, event: EventRef<'_, EntityDamageByEntityEvent>) {
        let Ok(mut hit) = event.get() else { return };
        let damage = self.0.fighters.blow_of(hit.damager_id, |blow| {
            (blow.target == hit.entity_id).then_some(blow.damage)
        });
        match damage {
            None => return,
            Some(Some(damage)) => {
                // Otherwise strikes of different players at one boss swallow each other.
                if let Some(living) = hit
                    .target_world
                    .get_entity_by_id(hit.entity_id)
                    .and_then(|entity| entity.as_living())
                {
                    living.set_no_damage_ticks(0);
                }
                hit.damage = damage;
            }
            // Minecraft's own sweep attack, which the rules do not know.
            Some(None) => hit.cancelled = true,
        }
        let _ = event.set(hit);
    }
}

/// A sprinting player pushes twice in Minecraft. Only the first push counts here.
impl EventHandler<EntityKnockbackByEntityEvent> for Handler {
    async fn handle(&self, _server: Server, event: EventRef<'_, EntityKnockbackByEntityEvent>) {
        let Ok(mut push) = event.get() else { return };
        let strength = self.0.fighters.blow_of(push.hit_by_id, |blow| {
            let is_first = !std::mem::replace(&mut blow.has_pushed, true);
            is_first.then_some(blow.knockback)
        });
        match strength {
            None => return,
            Some(Some(strength)) => {
                let strength = strength * self.0.enemies.push_share(push.entity_id);
                push.x *= strength;
                push.y *= strength.min(1.0);
                push.z *= strength;
            }
            Some(None) => push.cancelled = true,
        }
        let _ = event.set(push);
    }
}

/// Damage from a plugin has no attacker, so Pumpkin would push into a random direction.
impl EventHandler<EntityKnockbackEvent> for Handler {
    async fn handle(&self, _server: Server, event: EventRef<'_, EntityKnockbackEvent>) {
        let Ok(mut push) = event.get() else { return };
        if push.hit_by_id.is_none()
            && (self.0.fighters.is_being_hit(push.entity_id)
                || self.0.enemies.is_being_hit(push.entity_id))
        {
            push.cancelled = true;
            let _ = event.set(push);
        }
    }
}
