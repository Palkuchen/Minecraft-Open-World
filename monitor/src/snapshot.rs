//! Everything the page shows about one moment.

use serde::Serialize;

use crate::{deaths::FigureBook, level_report::TickTimes};

#[derive(Debug, Clone, Serialize)]
pub struct Snapshot {
    pub at: u64,
    pub sample_seconds: u64,
    pub machine: MachineState,
    /// Missing while the proxy does not answer.
    pub players: Option<u32>,
    pub services: Vec<ServiceState>,
    /// Missing if there is no database, as in a test world without figures.
    pub figures: Option<FigureBook>,
    /// Mean since the start of the monitor, because a single sample is too short to measure it.
    pub own_cpu_cores: f64,
    pub problems: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct MachineState {
    pub cores: usize,
    pub cpu_share: f64,
    pub stolen_share: f64,
    pub memory_total_mib: f64,
    pub memory_available_mib: f64,
    pub disk_free_gib: f64,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ServiceState {
    pub name: String,
    pub label: String,
    pub is_level: bool,
    pub is_running: bool,
    pub started_at: Option<u64>,
    /// A level that has just started has no report yet, and that is fine.
    pub is_starting: bool,
    /// Used cores, so 0.5 is half of one core.
    pub cpu_cores: Option<f64>,
    pub memory_mib: Option<f64>,
    /// Whether the service itself answers. Missing if nothing asks it.
    pub answers: Option<bool>,
    pub answer_ms: Option<f64>,
    pub ticks: Option<TickTimes>,
    pub players: Vec<String>,
}
