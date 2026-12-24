//! Decides about a death: it counts, or the server was to blame and the figure gets up again.

use std::sync::Arc;

use figures::{checkpoint::SparedDeath, death::DeathReport, state::Body};
use pumpkin_plugin_api::{Server, TextComponent, scheduler::schedule_delayed_task};

use crate::{
    Hub, arrival, causes,
    convert::restore::restore_body,
    roster::{Phase, Resident},
    saving::online_player,
    travel::freeze,
};

const REVIVE_TICKS: u64 = 1;
const SPARED: &str =
    "Der Server hat gestockt. Dieser Tod zählt nicht, du stehst wieder am letzten sicheren Ort.";

pub enum Verdict {
    /// Counts, with the reason to show to the player.
    Counts(String),
    Spared,
    /// Nobody here has a figure that could die.
    Nobody,
}

/// A player died, or the stand-in of a player that lost its connection.
pub fn judge(hub: &Hub, resident: &mut Resident, place: (f64, f64, f64), ping_ms: u32) -> Verdict {
    let disconnected = match resident.phase {
        Phase::Active | Phase::AtGate => false,
        Phase::Lingering { .. } => true,
        _ => return Verdict::Nobody,
    };
    let report = report(hub, resident, place, ping_ms, disconnected);
    if report.ticks.lagging {
        hub.saving.spare(SparedDeath {
            figure: resident.figure,
            report,
        });
        resident.phase = Phase::Reviving;
        return Verdict::Spared;
    }
    let cause = report.cause.clone();
    resident.phase = Phase::Dying {
        report,
        respawned: false,
    };
    hub.saving.request();
    Verdict::Counts(cause)
}

pub fn revive_later(hub: &Arc<Hub>, account: String) {
    let hub = Arc::clone(hub);
    schedule_delayed_task(REVIVE_TICKS, move |server| async move {
        revive(&hub, &server, &account).await;
    });
}

/// A spared figure without a connection simply leaves, unharmed and at its last safe place.
pub fn rest_unharmed(resident: &mut Resident) {
    if let (Some(body), Some(state)) = (healed(resident), &mut resident.stored) {
        state.body = body;
    }
    resident.phase = Phase::Leaving;
}

async fn revive(hub: &Hub, server: &Server, account: &str) {
    let body = match hub.roster.lock().residents.get(account) {
        Some(resident) if matches!(resident.phase, Phase::Reviving) => healed(resident),
        _ => return,
    };
    let (Some(player), Some(body)) = (online_player(server, account), body) else {
        return;
    };
    player.respawn().await;
    arrival::place(&player, &hub.level.spot(&body.place)).await;
    restore_body(&player, &body).await;
    if let Some(resident) = hub.roster.lock().residents.get_mut(account) {
        resident.phase = Phase::Active;
    }
    freeze(&player, false);
    player.send_system_message(TextComponent::text(SPARED), false);
}

pub fn healed(resident: &Resident) -> Option<Body> {
    let mut body = resident.safe_body.clone()?;
    body.vitals.health = body.vitals.max_health;
    body.effects.clear();
    Some(body)
}

fn report(
    hub: &Hub,
    resident: &Resident,
    place: (f64, f64, f64),
    ping_ms: u32,
    disconnected: bool,
) -> DeathReport {
    let last = resident.combat.last_hit();
    let killer = last.and_then(|hit| hit.attacker.clone());
    let kind = last.map_or("", |hit| hit.kind.as_str());
    DeathReport {
        cause: causes::describe(kind, killer.as_deref()),
        killer,
        disconnected,
        ping_ms,
        ticks: hub.clock.report(),
        hits: resident.combat.hits_before(hub.clock.now()),
        place,
    }
}
