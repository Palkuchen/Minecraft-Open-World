#![cfg(target_family = "wasm")]

mod convert;
mod enemies;
mod fighters;
mod handlers;
mod probe;

use std::sync::Arc;

use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, Result, register_plugin, scheduler::schedule_repeating_task,
};

use crate::{enemies::Enemies, fighters::Fighters};

const EVERY_TICK: u64 = 1;

pub struct Combat {
    pub fighters: Fighters,
    pub enemies: Enemies,
}

struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn new() -> Self {
        Self
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "combat-plugin".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            authors: vec!["Palkuchen".into()],
            description: "Weapons, dodging and announced enemy attacks".into(),
            dependencies: Vec::new(),
            permissions: Vec::new(),
        }
    }

    async fn on_load(&self, context: Context) -> Result<()> {
        let combat = Arc::new(Combat {
            fighters: Fighters::default(),
            enemies: Enemies::load()?,
        });
        handlers::register(&context, &combat);
        probe::register(&context, &combat).await?;
        // Custom AI goals never start in Pumpkin 0.3.0, so a task drives the enemies.
        schedule_repeating_task(EVERY_TICK, EVERY_TICK, move |server| {
            let combat = Arc::clone(&combat);
            async move {
                combat.fighters.tick(&server).await;
                combat.enemies.tick(&server, &combat.fighters).await;
            }
        });
        Ok(())
    }
}

register_plugin!(CombatPlugin);
