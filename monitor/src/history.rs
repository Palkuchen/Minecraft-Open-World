//! Keeps the last hour in full and the last day by the minute, in a fixed amount of memory.

use std::collections::VecDeque;

use serde::Serialize;

use crate::snapshot::Snapshot;

const HOUR_SECONDS: u64 = 60 * 60;
const MINUTE_SECONDS: u64 = 60;
const DAY_MINUTES: usize = 24 * 60;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Point {
    pub at: u64,
    pub players: Option<u32>,
    /// In the order of the services in the snapshot.
    pub cpu: Vec<Option<f32>>,
    pub memory: Vec<Option<f32>>,
    pub tick: Vec<Option<f32>>,
}

pub struct History {
    fine: VecDeque<Point>,
    fine_capacity: usize,
    coarse: VecDeque<Point>,
}

impl From<&Snapshot> for Point {
    fn from(snapshot: &Snapshot) -> Self {
        let services = &snapshot.services;
        let column = |value: fn(&crate::snapshot::ServiceState) -> Option<f64>| {
            services
                .iter()
                .map(|service| value(service).map(|value| value as f32))
                .collect()
        };
        Self {
            at: snapshot.at,
            players: snapshot.players,
            cpu: column(|service| service.cpu_cores),
            memory: column(|service| service.memory_mib),
            tick: column(|service| service.ticks.map(|ticks| ticks.mean_ms)),
        }
    }
}

impl Point {
    /// Keeps the higher value of both, so a short peak stays visible.
    fn raise_to(&mut self, other: &Self) {
        self.players = self.players.max(other.players);
        for (mine, theirs) in [
            (&mut self.cpu, &other.cpu),
            (&mut self.memory, &other.memory),
            (&mut self.tick, &other.tick),
        ] {
            for (mine, theirs) in mine.iter_mut().zip(theirs) {
                *mine = match (*mine, *theirs) {
                    (Some(a), Some(b)) => Some(a.max(b)),
                    (a, b) => a.or(b),
                };
            }
        }
    }
}

impl History {
    #[must_use]
    pub fn new(sample_seconds: u64) -> Self {
        Self {
            fine: VecDeque::new(),
            fine_capacity: (HOUR_SECONDS / sample_seconds).max(1) as usize,
            coarse: VecDeque::new(),
        }
    }

    pub fn push(&mut self, point: Point) {
        match self.coarse.back_mut() {
            Some(last) if last.at / MINUTE_SECONDS == point.at / MINUTE_SECONDS => {
                last.raise_to(&point);
            }
            _ => push_bounded(&mut self.coarse, point.clone(), DAY_MINUTES),
        }
        push_bounded(&mut self.fine, point, self.fine_capacity);
    }

    pub fn hour_since(&self, at: u64) -> impl Iterator<Item = &Point> {
        self.fine.iter().filter(move |point| point.at > at)
    }

    /// The last minute is still open, so it is sent again until it is complete.
    pub fn day_since(&self, at: u64) -> impl Iterator<Item = &Point> {
        self.coarse.iter().filter(move |point| point.at >= at)
    }
}

fn push_bounded(points: &mut VecDeque<Point>, point: Point, capacity: usize) {
    if points.len() == capacity {
        points.pop_front();
    }
    points.push_back(point);
}
