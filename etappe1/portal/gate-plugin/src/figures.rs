use std::{
    collections::HashMap,
    sync::{Mutex, MutexGuard, PoisonError},
};

use handover::snapshot::Snapshot;

pub enum FigureState {
    Arriving(Option<Box<Snapshot>>),
    Active,
    InTransit { entity_id: u32 },
}

/// The figures on this level. Never hold its lock across an await.
#[derive(Default)]
pub struct Figures(Mutex<HashMap<String, FigureState>>);

impl Figures {
    pub fn set(&self, figure: &str, state: FigureState) {
        self.lock().insert(figure.to_owned(), state);
    }

    pub fn remove(&self, figure: &str) -> Option<FigureState> {
        self.lock().remove(figure)
    }

    pub fn take_arrival(&self, figure: &str) -> Option<Option<Box<Snapshot>>> {
        match self.lock().get_mut(figure) {
            Some(FigureState::Arriving(snapshot)) => Some(snapshot.take()),
            _ => None,
        }
    }

    pub fn begin_transit(&self, figure: &str, entity_id: u32) -> bool {
        match self.lock().get_mut(figure) {
            Some(state @ FigureState::Active) => {
                *state = FigureState::InTransit { entity_id };
                true
            }
            _ => false,
        }
    }

    pub fn is_active(&self, figure: &str) -> bool {
        matches!(self.lock().get(figure), Some(FigureState::Active))
    }

    pub fn is_in_transit(&self, figure: &str) -> bool {
        matches!(self.lock().get(figure), Some(FigureState::InTransit { .. }))
    }

    pub fn has_transit(&self) -> bool {
        self.lock()
            .values()
            .any(|state| matches!(state, FigureState::InTransit { .. }))
    }

    pub fn is_entity_in_transit(&self, entity: u32) -> bool {
        self.lock().values().any(
            |state| matches!(state, FigureState::InTransit { entity_id } if *entity_id == entity),
        )
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<String, FigureState>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
