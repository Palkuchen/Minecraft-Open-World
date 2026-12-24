use std::{
    sync::{
        Mutex, PoisonError,
        atomic::{AtomicU64, Ordering},
    },
    time::Instant,
};

use figures::rules::lag::{LagRules, TickReport, TickWatch};

/// Counts ticks and knows how well the server keeps up.
pub struct Clock {
    started: Instant,
    ticks: AtomicU64,
    watch: Mutex<TickWatch>,
}

impl Clock {
    pub fn new(rules: LagRules) -> Self {
        Self {
            started: Instant::now(),
            ticks: AtomicU64::new(0),
            watch: Mutex::new(TickWatch::new(rules)),
        }
    }

    pub fn tick_started(&self) {
        self.ticks.fetch_add(1, Ordering::Relaxed);
        self.watch
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .tick_started(self.started.elapsed());
    }

    pub fn now(&self) -> u64 {
        self.ticks.load(Ordering::Relaxed)
    }

    pub fn report(&self) -> TickReport {
        self.watch
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .report(self.started.elapsed())
    }
}
