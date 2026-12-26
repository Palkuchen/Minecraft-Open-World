//! Saves the whole level at the end of a tick, while nothing on it moves.

use std::{
    io,
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
};

use figures::{
    checkpoint::{Checkpoint, Fate, FigureEntry, SparedDeath},
    protocol::{Action, Response},
    state::Body,
};
use pumpkin_plugin_api::{Player, Server, uuid};

use crate::{
    Hub,
    convert::capture::{capture_belongings, capture_body, place_of},
    outcome,
    roster::{Phase, Resident},
};

const INTERVAL_TICKS: u64 = 200;
const RETRY_TICKS: u64 = 20;

#[derive(Default)]
pub struct Saving {
    due: AtomicBool,
    next_try: AtomicU64,
    sequence: AtomicU64,
    /// Sent, but nobody knows whether it arrived. It is repeated unchanged until there is an answer.
    unanswered: Mutex<Option<Checkpoint>>,
    spared: Mutex<Vec<SparedDeath>>,
}

struct Plan {
    account: String,
    fate: Fate,
    needs_body: bool,
}

impl Saving {
    pub fn request(&self) {
        self.due.store(true, Ordering::Relaxed);
    }

    /// Does not wait for the pause after a failure.
    pub fn request_now(&self) {
        self.next_try.store(0, Ordering::Relaxed);
        self.request();
    }

    pub fn spare(&self, death: SparedDeath) {
        self.lock_spared().push(death);
        self.request();
    }

    pub fn is_stuck(&self) -> bool {
        self.lock_unanswered().is_some()
    }

    fn is_due(&self, now: u64) -> bool {
        now >= self.next_try.load(Ordering::Relaxed)
            && (self.due.load(Ordering::Relaxed)
                || self.is_stuck()
                || now.is_multiple_of(INTERVAL_TICKS))
    }

    fn lock_unanswered(&self) -> std::sync::MutexGuard<'_, Option<Checkpoint>> {
        self.unanswered
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn lock_spared(&self) -> std::sync::MutexGuard<'_, Vec<SparedDeath>> {
        self.spared.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The caller holds `Hub::exclusive`, so nobody arrives or returns in between.
pub async fn save_if_due(hub: &Arc<Hub>, server: &Server) {
    let saving = &hub.saving;
    if !saving.is_due(hub.clock.now()) {
        return;
    }
    let unanswered = saving.lock_unanswered().take();
    let checkpoint = match unanswered {
        Some(checkpoint) => checkpoint,
        None => match take_checkpoint(hub, server).await {
            Ok(checkpoint) => checkpoint,
            Err(reason) => {
                tracing::debug!("level not saved in this tick: {reason}");
                saving.request();
                return;
            }
        },
    };
    let sent = hub.keeper.act(Action::Save(Box::new(checkpoint.clone())));
    settle(hub, server, checkpoint, sent).await;
}

async fn settle(
    hub: &Arc<Hub>,
    server: &Server,
    checkpoint: Checkpoint,
    answer: io::Result<Response>,
) {
    let saving = &hub.saving;
    match answer {
        Ok(Response::Done) => {
            saving
                .sequence
                .store(checkpoint.sequence, Ordering::Relaxed);
            outcome::apply(hub, server, checkpoint).await;
            return;
        }
        Ok(refused) => {
            tracing::error!("the keeper did not save this level: {refused:?}");
            saving.lock_spared().extend(checkpoint.spared);
            saving.request();
        }
        Err(error) => {
            tracing::error!("the keeper does not answer: {error}");
            *saving.lock_unanswered() = Some(checkpoint);
        }
    }
    saving
        .next_try
        .store(hub.clock.now() + RETRY_TICKS, Ordering::Relaxed);
}

async fn take_checkpoint(hub: &Hub, server: &Server) -> Result<Checkpoint, String> {
    hub.saving.due.store(false, Ordering::Relaxed);
    let mut figures = Vec::new();
    for plan in plans(hub) {
        figures.push(entry(hub, server, &plan).await?);
    }
    let world = hub.world(server)?;
    let ground = hub.ground.capture(&world).await?;
    hub.item_chunks
        .hold_exactly(&world, &hub.ground.chunks_in_use(&ground));
    Ok(Checkpoint {
        sequence: hub.saving.sequence.load(Ordering::Relaxed) + 1,
        figures,
        ground,
        spared: std::mem::take(&mut *hub.saving.lock_spared()),
    })
}

fn plans(hub: &Hub) -> Vec<Plan> {
    let now = hub.clock.now();
    let presence = hub.roster.lock();
    let plan = |(account, resident): (&String, &Resident)| {
        let is_fighting = resident.combat.is_fighting(now, hub.combat);
        let (fate, is_safe) = match &resident.phase {
            Phase::Arriving(_) if resident.stored.is_none() => return None,
            Phase::Travelling => return None,
            Phase::Arriving(_) | Phase::Active => (Fate::Stays, !is_fighting),
            Phase::Lingering { .. } | Phase::Reviving => (Fate::Stays, false),
            Phase::Leaving => (Fate::Leaves, true),
            Phase::Dying { report, .. } => (Fate::Dies(report.clone()), false),
            Phase::AtGate => {
                let to = hub.level.target.clone();
                (Fate::Travels { to }, true)
            }
        };
        Some(Plan {
            account: account.clone(),
            fate,
            needs_body: is_safe || resident.safe_body.is_none(),
        })
    };
    presence.residents.iter().filter_map(plan).collect()
}

async fn entry(hub: &Hub, server: &Server, plan: &Plan) -> Result<FigureEntry, String> {
    let (figure, stored) = {
        let presence = hub.roster.lock();
        let resident = presence
            .residents
            .get(&plan.account)
            .ok_or("a figure left in the meantime")?;
        (resident.figure, resident.stored.clone())
    };
    let (belongings, body) = match stored {
        Some(state) => (state.belongings, state.body),
        None => {
            let player = online_player(server, &plan.account)
                .ok_or("a player is gone, but has not said goodbye yet")?;
            let body = current_body(hub, &player, &plan.fate);
            (capture_belongings(&player).await?, body)
        }
    };
    Ok(FigureEntry {
        figure,
        belongings,
        body: plan.needs_body.then_some(body),
        fate: plan.fate.clone(),
    })
}

fn current_body(hub: &Hub, player: &Player, fate: &Fate) -> Body {
    let place = match fate {
        Fate::Travels { .. } => hub.level.gate.departure(player),
        _ => place_of(player),
    };
    capture_body(player, place)
}

pub fn online_player(server: &Server, account: &str) -> Option<Player> {
    uuid::parse(account).and_then(|id| server.get_player_by_uuid(id))
}
