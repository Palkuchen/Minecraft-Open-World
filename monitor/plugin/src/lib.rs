#![cfg(target_family = "wasm")]
//! Writes down how the level is doing. The monitor reads the file, so the level never waits for it.

use std::{fs, io};

use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, Result, Server, permissions, register_plugin,
    scheduler::schedule_repeating_task,
};
use serde_json::json;

/// Pumpkin remembers the duration of this many ticks, so no tick is missed.
const REPORT_TICKS: u64 = 100;
const REPORT_FILE: &str = "data/report.json";
const UNFINISHED_FILE: &str = "data/report.json.new";

struct MonitorPlugin;

impl Plugin for MonitorPlugin {
    fn new() -> Self {
        Self
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "monitor-plugin".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            authors: vec!["Palkuchen".into()],
            description: "Reports tick times and players to the monitor".into(),
            dependencies: Vec::new(),
            permissions: vec![permissions::FS_WRITE_DATA.into()],
        }
    }

    async fn on_load(&self, _context: Context) -> Result<()> {
        schedule_repeating_task(REPORT_TICKS, REPORT_TICKS, |server| async move {
            if let Err(error) = write_report(&server) {
                tracing::warn!("no report for the monitor: {error}");
            }
        });
        Ok(())
    }
}

/// Renames a finished file, so the monitor never reads half of one.
fn write_report(server: &Server) -> io::Result<()> {
    let players: Vec<String> = server
        .get_all_players()
        .iter()
        .map(|player| player.get_name())
        .collect();
    let report = json!({
        "players": players,
        "tick_nanos": server.get_tick_info().tick_times_nanos,
    });
    fs::write(UNFINISHED_FILE, report.to_string())?;
    fs::rename(UNFINISHED_FILE, REPORT_FILE)
}

register_plugin!(MonitorPlugin);
