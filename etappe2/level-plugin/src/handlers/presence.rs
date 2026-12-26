//! Players come, go and step into the gate.

use std::sync::Arc;

use figures::state::FigureState;
use pumpkin_plugin_api::{
    Player, Server, TextComponent,
    events::{
        EventHandler, EventRef, PlayerJoinEvent, PlayerLeaveEvent, PlayerLoginEvent,
        PlayerMoveEvent,
    },
};

use super::account_of;
use crate::{
    Hub,
    arrival::{self, Welcome},
    convert::capture::capture,
    deaths, linger,
    roster::{Phase, Resident},
    travel,
};

const REFUSED: &str = "Deine Figur wird gerade noch gespeichert. Versuche es gleich noch einmal.";

pub struct Login(pub Arc<Hub>);
pub struct Join(pub Arc<Hub>);
pub struct Leave(pub Arc<Hub>);
pub struct Gate(pub Arc<Hub>);

impl EventHandler<PlayerLoginEvent> for Login {
    async fn handle(&self, server: Server, event: EventRef<'_, PlayerLoginEvent>) {
        let Ok(mut login) = event.get() else { return };
        let account = account_of(&login.player);
        login.player.set_invulnerable(true);
        let hub = &self.0;
        let _turn = hub.exclusive.lock().await;
        let welcome = if hub.saving.is_stuck() {
            Err("the last checkpoint is still open".to_owned())
        } else {
            hub.roster.lock().fallen.remove(&account);
            take_over(hub, &server, &login.player, &account)
                .unwrap_or_else(|| arrival::enter(hub, &login.player, &account))
        };
        match welcome {
            Ok(Welcome::Figure) => show_selected_slot(hub, &login.player, &account),
            Ok(Welcome::Elsewhere(level)) => {
                hub.roster.lock().guests.insert(account, level);
            }
            Err(error) => {
                tracing::warn!("{account} refused: {error}");
                login.cancelled = true;
                login.kick_message = TextComponent::text(REFUSED);
                let _ = event.set(login);
            }
        }
    }
}

impl EventHandler<PlayerJoinEvent> for Join {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerJoinEvent>) {
        let Ok(join) = event.get() else { return };
        let account = account_of(&join.player);
        let guest_of = self.0.roster.lock().guests.get(&account).cloned();
        match guest_of {
            Some(level) => travel::forward(&self.0, &join.player, account, level).await,
            None => arrival::settle(&self.0, &join.player, &account).await,
        }
    }
}

impl EventHandler<PlayerLeaveEvent> for Leave {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerLeaveEvent>) {
        let Ok(leave) = event.get() else { return };
        let account = account_of(&leave.player);
        let state = match capture(&leave.player).await {
            Ok(state) => Some(state),
            Err(error) => {
                tracing::error!("{account} left and could not be read: {error}");
                None
            }
        };
        if farewell(&self.0, &leave.player, &account, state) {
            linger::replace_player(&self.0, &leave.player, &account).await;
        }
        self.0.saving.request();
    }
}

impl EventHandler<PlayerMoveEvent> for Gate {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerMoveEvent>) {
        let Ok(movement) = event.get() else { return };
        if self.0.level.gate.contains(movement.to_position) {
            let account = account_of(&movement.player);
            travel::step_into_gate(&self.0, &movement.player, &account);
        }
    }
}

/// Continues with a figure that has not left this level yet, instead of an older saved one.
fn take_over(
    hub: &Hub,
    server: &Server,
    player: &Player,
    account: &str,
) -> Option<Result<Welcome, String>> {
    let mut presence = hub.roster.lock();
    let resident = presence.residents.get_mut(account)?;
    let Some(state) = resident.stored.clone() else {
        return Some(Err("the figure is still in use".to_owned()));
    };
    if !matches!(
        resident.phase,
        Phase::Leaving | Phase::Lingering { .. } | Phase::Arriving(_)
    ) {
        return Some(Err("the figure is about to leave".to_owned()));
    }
    if let (Some(id), Ok(world)) = (resident.stand_in(), hub.world(server))
        && let Some(stand_in) = world.get_entity_by_id(id)
    {
        stand_in.remove();
    }
    resident.entity_id = player.as_entity().get_id().cast_signed();
    resident.phase = Phase::Arriving(Some(Box::new(figures::protocol::Origin::Known(state))));
    Some(Ok(Welcome::Figure))
}

/// Pumpkin tells the client its slot only while the figure spawns, right after the login.
fn show_selected_slot(hub: &Hub, player: &Player, account: &str) {
    let presence = hub.roster.lock();
    let resident = presence.residents.get(account);
    if let Some(state) = resident.and_then(|resident| resident.stored.as_ref()) {
        player
            .get_inventory()
            .set_selected_slot(state.belongings.selected_slot);
    }
}

/// Returns whether the figure has to stay for a while.
fn farewell(hub: &Hub, player: &Player, account: &str, state: Option<FigureState>) -> bool {
    let now = hub.clock.now();
    let mut presence = hub.roster.lock();
    presence.fallen.remove(account);
    presence.guests.remove(account);
    let Some(resident) = presence.residents.get_mut(account) else {
        return false;
    };
    let is_unreadable = state.is_none();
    match &resident.phase {
        Phase::Arriving(_) if resident.stored.is_some() => resident.phase = Phase::Leaving,
        Phase::Arriving(_) | Phase::Travelling => {
            presence.residents.remove(account);
        }
        Phase::Active | Phase::AtGate | Phase::Reviving if is_unreadable => {
            presence.residents.remove(account);
        }
        Phase::Active => {
            resident.stored = state;
            if resident.combat.is_fighting(now, hub.combat) {
                resident.phase = Phase::Lingering {
                    until: now + hub.combat.linger_ticks,
                    stand_in: None,
                };
                return true;
            }
            resident.phase = Phase::Leaving;
        }
        Phase::AtGate => {
            resident.stored = state.map(|mut state| {
                state.body.place = hub.level.gate.departure(player);
                state
            });
        }
        Phase::Dying { .. } => resident.stored = state,
        Phase::Reviving => revive_absent(resident, state),
        Phase::Leaving | Phase::Lingering { .. } => {}
    }
    false
}

fn revive_absent(resident: &mut Resident, state: Option<FigureState>) {
    resident.stored = state;
    deaths::rest_unharmed(resident);
}
