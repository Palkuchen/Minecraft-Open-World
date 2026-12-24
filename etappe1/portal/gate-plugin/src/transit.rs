//! Sends a figure to the target level: freeze, release, then ask the proxy to connect.

use std::sync::Arc;

use handover::{
    protocol::Request,
    snapshot::{Place, Snapshot},
};
use pumpkin_plugin_api::{Player, TextComponent, scheduler::schedule_delayed_task};

use crate::{Gate, capture::capture, figures::FigureState};

const PROXY_CHANNEL: &str = "bungeecord:main";
const CONNECT_COMMAND: &str = "Connect";
const ABORT_TICKS: u64 = 120;
const GATE_CLOSED: &str = "Das Tor antwortet nicht. Versuche es gleich noch einmal.";

pub async fn send_through_gate(gate: Arc<Gate>, player: Player, figure: String) {
    if !gate
        .figures
        .begin_transit(&figure, player.as_entity().get_id())
    {
        return;
    }
    freeze(&player, true);
    if let Err(error) = release(&gate, &player, &figure).await {
        tracing::warn!("figure {figure} could not leave: {error}");
        reopen(&gate, &player, &figure).await;
        return;
    }
    request_connection(&player, &gate.level.target).await;
    schedule_delayed_task(ABORT_TICKS, move |server| async move {
        let still_here =
            pumpkin_plugin_api::uuid::parse(&figure).and_then(|id| server.get_player_by_uuid(id));
        if let Some(player) = still_here {
            abort(&gate, &player, &figure).await;
        }
    });
}

async fn release(gate: &Gate, player: &Player, figure: &str) -> Result<(), String> {
    player.close_inventory().await;
    let snapshot: Box<Snapshot> = capture(player, gate_place(gate, player)).await?;
    gate.client.expect_done(&Request::Release {
        figure: figure.to_owned(),
        from: gate.level.name.clone(),
        to: gate.level.target.clone(),
        snapshot,
    })
}

async fn abort(gate: &Gate, player: &Player, figure: &str) {
    if !gate.figures.is_in_transit(figure) {
        return;
    }
    let request = Request::Abort {
        figure: figure.to_owned(),
        from: gate.level.name.clone(),
    };
    match gate.client.expect_done(&request) {
        Ok(()) => reopen(gate, player, figure).await,
        Err(error) => tracing::warn!("figure {figure} stays frozen: {error}"),
    }
}

async fn reopen(gate: &Gate, player: &Player, figure: &str) {
    let spot = gate.level.gate_spot(
        gate.level.offset_x(player.get_position().0),
        player.get_yaw(),
        player.get_pitch(),
    );
    player
        .teleport(
            spot.position,
            Some(spot.yaw),
            Some(spot.pitch),
            player.get_world(),
        )
        .await;
    freeze(player, false);
    gate.figures.set(figure, FigureState::Active);
    player.send_system_message(TextComponent::text(GATE_CLOSED), false);
}

fn freeze(player: &Player, frozen: bool) {
    player.set_movement_locked(frozen);
    player.set_invulnerable(frozen);
}

fn gate_place(gate: &Gate, player: &Player) -> Place {
    Place::Gate {
        offset_x: gate.level.offset_x(player.get_position().0),
        yaw: player.get_yaw(),
        pitch: player.get_pitch(),
    }
}

async fn request_connection(player: &Player, target: &str) {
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
