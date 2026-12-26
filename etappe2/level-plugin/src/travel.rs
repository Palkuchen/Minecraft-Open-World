//! Asks the proxy to connect a player to another level, and takes back figures that did not leave.

use std::sync::Arc;

use figures::protocol::Action;
use pumpkin_plugin_api::{
    Player, TextComponent, player::JavaKickOptions, scheduler::schedule_delayed_task,
};

use crate::{Hub, arrival::place, roster::Phase, saving::online_player};

const PROXY_CHANNEL: &str = "bungeecord:main";
const CONNECT_COMMAND: &str = "Connect";
const PATIENCE_TICKS: u64 = 120;
const GATE_CLOSED: &str = "Das Tor antwortet nicht. Versuche es gleich noch einmal.";
const LEVEL_CLOSED: &str =
    "Deine Figur ist auf einer Ebene, die gerade nicht antwortet. Versuche es gleich noch einmal.";

pub fn step_into_gate(hub: &Hub, player: &Player, account: &str) {
    {
        let mut presence = hub.roster.lock();
        match presence.residents.get_mut(account) {
            Some(resident) if matches!(resident.phase, Phase::Active) => {
                resident.phase = Phase::AtGate;
            }
            _ => return,
        }
    }
    freeze(player, true);
    hub.saving.request();
}

pub fn turn_back_later(hub: &Arc<Hub>, account: String) {
    let hub = Arc::clone(hub);
    schedule_delayed_task(PATIENCE_TICKS, move |server| async move {
        if let Some(player) = online_player(&server, &account) {
            turn_back(&hub, &player, &account).await;
        }
    });
}

async fn turn_back(hub: &Hub, player: &Player, account: &str) {
    let figure = match hub.roster.lock().residents.get(account) {
        Some(resident) if matches!(resident.phase, Phase::Travelling) => resident.figure,
        _ => return,
    };
    if let Err(error) = hub.keeper.expect_done(Action::TurnBack { figure }) {
        tracing::warn!("figure {figure} stays frozen: {error}");
        return;
    }
    let gate = &hub.level.gate;
    let spot = gate.arrival_spot(gate.offset_of(player), player.get_yaw(), player.get_pitch());
    place(player, &spot).await;
    if let Some(resident) = hub.roster.lock().residents.get_mut(account) {
        resident.phase = Phase::Active;
    }
    freeze(player, false);
    player.send_system_message(TextComponent::text(GATE_CLOSED), false);
}

/// Sends a player on to the level where its figure is.
pub async fn forward(hub: &Arc<Hub>, player: &Player, account: String, level: String) {
    freeze(player, true);
    request_connection(player, &level).await;
    hub.roster.lock().guests.insert(account.clone(), level);
    let hub = Arc::clone(hub);
    schedule_delayed_task(PATIENCE_TICKS, move |server| async move {
        let is_waiting = hub.roster.lock().guests.contains_key(&account);
        if is_waiting && let Some(java) = online_player(&server, &account).and_then(|p| p.as_java())
        {
            java.kick(JavaKickOptions::new(TextComponent::text(LEVEL_CLOSED)))
                .await;
        }
    });
}

pub async fn request_connection(player: &Player, target: &str) {
    let mut message = Vec::new();
    for text in [CONNECT_COMMAND, target] {
        message.extend((text.len() as u16).to_be_bytes());
        message.extend(text.as_bytes());
    }
    if let Some(java) = player.as_java() {
        java.send_custom_payload(PROXY_CHANNEL.to_owned(), message)
            .await;
    }
}

pub fn freeze(player: &Player, frozen: bool) {
    player.set_movement_locked(frozen);
    player.set_invulnerable(frozen);
}
