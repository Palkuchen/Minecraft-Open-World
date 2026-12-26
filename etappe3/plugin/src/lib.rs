#![cfg(target_family = "wasm")]

mod convert;
mod enemies;
mod fighters;
mod handlers;
mod level_link;
mod probe;
mod room;
mod settings;

use std::sync::{Arc, OnceLock};

use plugin_messages::{COMBAT_PLUGIN, LEVEL_PLUGIN, ToCombat, decode};
use pumpkin_plugin_api::{
    Context, IpcMessage, Plugin, PluginId, PluginMetadata, Result, Server, register_plugin,
    scheduler::schedule_repeating_task, uuid,
};

use crate::{
    enemies::{Enemies, encounters::Encounters},
    fighters::Fighters,
    room::Room,
};

const EVERY_TICK: u64 = 1;

pub struct Combat {
    pub fighters: Fighters,
    pub enemies: Enemies,
    pub encounters: Encounters,
    pub room: Room,
}

struct CombatPlugin {
    running: OnceLock<Running>,
}

struct Running {
    combat: Arc<Combat>,
    server: Server,
}

impl Plugin for CombatPlugin {
    fn new() -> Self {
        Self {
            running: OnceLock::new(),
        }
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: COMBAT_PLUGIN.into(),
            version: env!("CARGO_PKG_VERSION").into(),
            authors: vec!["Palkuchen".into()],
            description: "Weapons, dodging and announced enemy attacks".into(),
            dependencies: Vec::new(),
            permissions: Vec::new(),
        }
    }

    async fn on_load(&self, context: Context) -> Result<()> {
        let enemies = Enemies::load()?;
        let combat = Arc::new(Combat {
            fighters: Fighters::load()?,
            encounters: Encounters::load(&enemies)?,
            enemies,
            room: Room::load()?,
        });
        let _ = self.running.set(Running {
            combat: Arc::clone(&combat),
            server: context.get_server(),
        });
        combat.room.prepare(&context.get_server()).await;
        handlers::register(&context, &combat);
        probe::register(&context, &combat).await?;
        // Custom AI goals never start in Pumpkin 0.3.0, so a task drives the enemies.
        schedule_repeating_task(EVERY_TICK, EVERY_TICK, move |server| {
            let combat = Arc::clone(&combat);
            async move {
                combat.fighters.tick(&server).await;
                combat.enemies.tick(&server, &combat.fighters).await;
                combat.encounters.tick(&server, &combat.enemies).await;
                combat.room.tick(&server, &combat).await;
            }
        });
        Ok(())
    }

    async fn handle_ipc_message(
        &self,
        sender: PluginId,
        message: IpcMessage,
    ) -> Result<IpcMessage> {
        if sender != LEVEL_PLUGIN {
            return Err(format!("{sender} has nothing to say here"));
        }
        let Running { combat, server } = self.running.get().ok_or("the combat is not ready")?;
        let ToCombat::Arm { account } = decode(&message)?;
        let player = uuid::parse(&account)
            .and_then(|id| server.get_player_by_uuid(id))
            .ok_or("this player is not here")?;
        combat.fighters.arm_fully(&player).await;
        Ok(IpcMessage::new())
    }
}

register_plugin!(CombatPlugin);
