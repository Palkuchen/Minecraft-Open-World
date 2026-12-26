#![cfg(target_family = "wasm")]

mod arrival;
mod causes;
mod chunks;
mod clock;
mod commands;
mod convert;
mod deaths;
mod gate;
mod ground;
mod handlers;
mod hub;
mod incoming;
mod keeper_client;
mod kit;
mod level;
mod linger;
mod outcome;
mod registration;
mod roster;
mod saving;
mod social;
mod stage;
mod travel;

use std::{
    sync::{Arc, OnceLock},
    thread,
    time::Duration,
};

use figures::item::GroundItem;
use plugin_messages::{COMBAT_PLUGIN, LEVEL_PLUGIN, decode};
use pumpkin_plugin_api::{
    Context, IpcMessage, Plugin, PluginId, PluginMetadata, Result, permissions, register_plugin,
};

pub use hub::Hub;

use crate::{keeper_client::KeeperClient, level::Level};

const CONNECT_ATTEMPTS: u32 = 60;
const CONNECT_PAUSE: Duration = Duration::from_millis(500);

struct LevelPlugin {
    hub: OnceLock<Arc<Hub>>,
}

impl Plugin for LevelPlugin {
    fn new() -> Self {
        Self {
            hub: OnceLock::new(),
        }
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: LEVEL_PLUGIN.into(),
            version: env!("CARGO_PKG_VERSION").into(),
            authors: vec!["Palkuchen".into()],
            description: "Saves figures, ends lives and connects the levels".into(),
            dependencies: Vec::new(),
            permissions: vec![
                permissions::NETWORK_TCP_CONNECT.into(),
                permissions::SERVER_SHUTDOWN.into(),
            ],
        }
    }

    async fn on_load(&self, context: Context) -> Result<()> {
        let started = self.start(&context).await;
        if let Err(error) = &started {
            // Without this plugin the level would run and save nothing.
            tracing::error!("this level cannot run: {error}");
            context.get_server().shutdown(false).await?;
        }
        started
    }

    async fn handle_ipc_message(
        &self,
        sender: PluginId,
        message: IpcMessage,
    ) -> Result<IpcMessage> {
        if sender != COMBAT_PLUGIN {
            return Err(format!("{sender} has nothing to say here"));
        }
        let hub = self.hub.get().ok_or("the level is not ready")?;
        incoming::receive(hub, decode(&message)?);
        Ok(IpcMessage::new())
    }

    async fn on_unload(&self, context: Context) -> Result<()> {
        if let Some(hub) = self.hub.get() {
            hub.close(&context.get_server()).await;
        }
        Ok(())
    }
}

impl LevelPlugin {
    async fn start(&self, context: &Context) -> Result<()> {
        let level = Level::from_environment()?;
        let (keeper, ground) = connect(&level)?;
        stage::build(&context.get_server(), &level).await?;
        let hub = Arc::new(Hub::new(level, keeper, ground));
        registration::register(context, &hub);
        commands::register(context, &hub).await?;
        let _ = self.hub.set(hub);
        Ok(())
    }
}

fn connect(level: &Level) -> Result<(KeeperClient, Vec<GroundItem>)> {
    let mut last_error = String::new();
    for _ in 0..CONNECT_ATTEMPTS {
        match KeeperClient::connect(level.keeper_address.clone(), &level.name) {
            Ok(connected) => return Ok(connected),
            Err(error) => last_error = error,
        }
        thread::sleep(CONNECT_PAUSE);
    }
    Err(format!("the keeper does not answer: {last_error}"))
}

register_plugin!(LevelPlugin);
