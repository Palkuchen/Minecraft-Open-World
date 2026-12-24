use std::sync::Arc;

use pumpkin_plugin_api::{
    Server, TextComponent,
    events::{EntityDeathEvent, EventHandler, EventRef, PlayerDeathEvent, PlayerRespawnEvent},
};

use super::account_of;
use crate::{
    Hub, arrival,
    deaths::{self, Verdict, judge},
    roster::Phase,
};

pub struct PlayerDeath(pub Arc<Hub>);
pub struct StandInDeath(pub Arc<Hub>);
pub struct Respawn(pub Arc<Hub>);

impl EventHandler<PlayerDeathEvent> for PlayerDeath {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerDeathEvent>) {
        let Ok(mut death) = event.get() else { return };
        let account = account_of(&death.player);
        let verdict = {
            let mut presence = self.0.roster.lock();
            let Some(resident) = presence.residents.get_mut(&account) else {
                return;
            };
            let place = death.player.get_position();
            judge(&self.0, resident, place, death.player.get_ping())
        };
        match verdict {
            Verdict::Counts(cause) => {
                death.death_message = TextComponent::text(&format!("Du bist gestorben: {cause}"));
            }
            Verdict::Spared => {
                death.cancelled = true;
                deaths::revive_later(&self.0, account);
            }
            Verdict::Nobody => return,
        }
        let _ = event.set(death);
    }
}

impl EventHandler<EntityDeathEvent> for StandInDeath {
    async fn handle(&self, server: Server, event: EventRef<'_, EntityDeathEvent>) {
        let Ok(death) = event.get() else { return };
        let mut presence = self.0.roster.lock();
        let Some(resident) = presence.by_entity(death.entity_id) else {
            return;
        };
        if resident.stand_in() != Some(death.entity_id) {
            return;
        }
        let Ok(world) = self.0.world(&server) else {
            return;
        };
        let Some(stand_in) = world.get_entity_by_id(death.entity_id) else {
            return;
        };
        // It only wore copies, so nothing of it may fall to the ground.
        if let Some(living) = stand_in.as_living() {
            living.clear_equipment();
        }
        let verdict = judge(&self.0, resident, stand_in.get_position(), 0);
        if matches!(verdict, Verdict::Spared) {
            deaths::rest_unharmed(resident);
        }
    }
}

impl EventHandler<PlayerRespawnEvent> for Respawn {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerRespawnEvent>) {
        let Ok(respawn) = event.get() else { return };
        let account = account_of(&respawn.player);
        let is_fallen = {
            let mut presence = self.0.roster.lock();
            if let Some(resident) = presence.residents.get_mut(&account)
                && let Phase::Dying { respawned, .. } = &mut resident.phase
            {
                *respawned = true;
            }
            presence.fallen.contains(&account)
        };
        if is_fallen {
            respawn.player.set_invulnerable(true);
            arrival::begin_new_life_later(&self.0, account);
        }
    }
}
