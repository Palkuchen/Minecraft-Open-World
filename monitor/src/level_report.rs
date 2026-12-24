//! What the plugin in every level writes down once per 100 ticks.

use std::{fs, path::Path, time::SystemTime};

use serde::{Deserialize, Serialize};

use crate::error::Result;

const REPORT_FILE: &str = "plugins/data/monitor-plugin/report.json";
const NANOS_PER_MILLI: f64 = 1_000_000.0;
const HIGH_PERCENTILE: f64 = 0.95;

#[derive(Debug, Clone, Deserialize)]
pub struct LevelReport {
    pub players: Vec<String>,
    /// Entries are zero until the level has run for 100 ticks.
    pub tick_nanos: Vec<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct TickTimes {
    pub mean_ms: f64,
    pub p95_ms: f64,
    pub longest_ms: f64,
}

impl LevelReport {
    pub fn read(runtime: &Path, level: &str) -> Result<(Self, SystemTime)> {
        let file = runtime.join(level).join(REPORT_FILE);
        let written = fs::metadata(&file)?.modified()?;
        Ok((serde_json::from_slice(&fs::read(&file)?)?, written))
    }

    #[must_use]
    pub fn ticks(&self) -> Option<TickTimes> {
        let mut millis: Vec<f64> = self
            .tick_nanos
            .iter()
            .filter(|nanos| **nanos > 0)
            .map(|nanos| *nanos as f64 / NANOS_PER_MILLI)
            .collect();
        millis.sort_by(f64::total_cmp);
        let longest = *millis.last()?;
        let rank = (millis.len() as f64 * HIGH_PERCENTILE).ceil() as usize;
        Some(TickTimes {
            mean_ms: millis.iter().sum::<f64>() / millis.len() as f64,
            p95_ms: millis[rank.saturating_sub(1)],
            longest_ms: longest,
        })
    }
}
