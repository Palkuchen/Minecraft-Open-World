#![cfg(target_family = "wasm")]

mod adoption;
mod arena;
mod effects;
mod keeper;
mod warning;

use std::sync::Arc;

use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, Result, register_plugin, scheduler::schedule_repeating_task,
};

use crate::keeper::EnemyKeeper;

const EVERY_TICK: u64 = 1;

struct EnemyPlugin;

impl Plugin for EnemyPlugin {
    fn new() -> Self {
        Self
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "enemy-plugin".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            authors: vec!["Palkuchen".into()],
            description: "Technical test enemy that announces an area attack".into(),
            dependencies: Vec::new(),
            permissions: Vec::new(),
        }
    }

    async fn on_load(&self, _context: Context) -> Result<()> {
        let keeper = Arc::new(EnemyKeeper::default());
        // Custom AI goals never start in Pumpkin 0.3.0 (its host always answers "cannot start"),
        // so the enemies are driven from a task instead.
        schedule_repeating_task(EVERY_TICK, EVERY_TICK, move |server| {
            let keeper = Arc::clone(&keeper);
            async move { keeper.tick(&server).await }
        });
        Ok(())
    }
}

register_plugin!(EnemyPlugin);
