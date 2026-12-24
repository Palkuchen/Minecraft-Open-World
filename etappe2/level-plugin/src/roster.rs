//! Everyone on this level, keyed by account. Never hold its lock across an await.

use std::{
    collections::{HashMap, HashSet},
    sync::{Mutex, MutexGuard, PoisonError},
};

use figures::{
    death::DeathReport,
    protocol::Origin,
    rules::combat::CombatLog,
    state::{Body, FigureId, FigureState},
};

pub enum Phase {
    /// Logged in, but not in its body yet.
    Arriving(Option<Box<Origin>>),
    Active,
    /// Stepped into the gate and waits for the next checkpoint.
    AtGate,
    /// Saved for the other level and waits for the proxy.
    Travelling,
    Leaving,
    /// The connection broke during a fight. A stand-in takes the hits.
    Lingering {
        until: u64,
        stand_in: Option<i32>,
    },
    Dying {
        report: DeathReport,
        respawned: bool,
    },
    /// Died because of the server and is about to get up again.
    Reviving,
}

pub struct Resident {
    pub figure: FigureId,
    pub name: String,
    pub entity_id: i32,
    pub phase: Phase,
    pub combat: CombatLog,
    /// The state to save while there is no player in the world to read it from.
    pub stored: Option<FigureState>,
    pub safe_body: Option<Body>,
}

#[derive(Default)]
pub struct Presence {
    pub residents: HashMap<String, Resident>,
    /// Accounts whose figure died here and that have not begun a new one yet.
    pub fallen: HashSet<String>,
    /// Accounts that only pass through, with the level they belong to.
    pub guests: HashMap<String, String>,
}

#[derive(Default)]
pub struct Roster(Mutex<Presence>);

impl Roster {
    pub fn lock(&self) -> MutexGuard<'_, Presence> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Only settled figures may touch items, fight or change the world.
    pub fn is_active(&self, account: &str) -> bool {
        self.lock()
            .residents
            .get(account)
            .is_some_and(|resident| matches!(resident.phase, Phase::Active))
    }
}

impl Presence {
    /// Finds a figure by its player or by its stand-in.
    pub fn by_entity(&mut self, entity: i32) -> Option<&mut Resident> {
        self.residents
            .values_mut()
            .find(|resident| resident.entity_id == entity || resident.stand_in() == Some(entity))
    }

    pub fn active_entity(&self, entity: i32) -> bool {
        self.residents
            .values()
            .any(|resident| resident.entity_id == entity && matches!(resident.phase, Phase::Active))
    }
}

impl Resident {
    pub fn new(figure: FigureId, name: String, entity_id: i32, origin: Origin) -> Self {
        let state = match &origin {
            Origin::Known(state) => Some(state.clone()),
            Origin::New(_) => None,
        };
        Self {
            figure,
            name,
            entity_id,
            phase: Phase::Arriving(Some(Box::new(origin))),
            combat: CombatLog::default(),
            safe_body: state.as_ref().map(|state| state.body.clone()),
            stored: state,
        }
    }

    pub const fn stand_in(&self) -> Option<i32> {
        match self.phase {
            Phase::Lingering { stand_in, .. } => stand_in,
            _ => None,
        }
    }
}
