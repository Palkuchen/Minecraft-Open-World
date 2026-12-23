#![cfg(target_family = "wasm")]

mod capture;
mod client;
mod effects;
mod figures;
mod handlers;
mod items;
mod kit;
mod level;
mod restore;
mod stage;
mod transit;

use std::sync::Arc;

use pumpkin_plugin_api::{
    Context, EventPriority, Plugin, PluginMetadata, Result,
    events::{
        EntityPickupItemEvent, PacketReceivedEvent, PlayerJoinEvent, PlayerLeaveEvent,
        PlayerLoginEvent, PlayerMoveEvent,
    },
    permissions, register_plugin,
    scheduler::schedule_repeating_task,
};

use crate::{
    client::HandoverClient,
    figures::Figures,
    handlers::{
        arrival::ArrivalHandler, autosave::save_active_figures, departure::DepartureHandler,
        gate::GateHandler, login::LoginHandler, packet_guard::PacketGuard,
        pickup_guard::PickupGuard,
    },
    level::Level,
};

const AUTOSAVE_TICKS: u64 = 600;

pub struct Gate {
    pub level: Level,
    pub client: HandoverClient,
    pub figures: Figures,
}

struct GatePlugin;

impl Plugin for GatePlugin {
    fn new() -> Self {
        Self
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "gate-plugin".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            authors: vec!["Palkuchen".into()],
            description: "Moves figures between level servers".into(),
            dependencies: Vec::new(),
            permissions: vec![permissions::NETWORK_TCP_CONNECT.into()],
        }
    }

    async fn on_load(&self, context: Context) -> Result<()> {
        let level = Level::from_environment()?;
        let client = HandoverClient::new(level.handover_address.clone());
        client.level_started(&level.name)?;
        stage::build(&context.get_server(), &level).await?;
        let gate = Arc::new(Gate {
            level,
            client,
            figures: Figures::default(),
        });
        register_handlers(&context, &gate);
        schedule_repeating_task(AUTOSAVE_TICKS, AUTOSAVE_TICKS, move |server| {
            save_active_figures(Arc::clone(&gate), server)
        });
        Ok(())
    }
}

fn register_handlers(context: &Context, gate: &Arc<Gate>) {
    context.register_event_handler::<PlayerLoginEvent, _>(
        LoginHandler(Arc::clone(gate)),
        EventPriority::Highest,
        true,
    );
    context.register_event_handler::<PlayerJoinEvent, _>(
        ArrivalHandler(Arc::clone(gate)),
        EventPriority::Highest,
        true,
    );
    context.register_event_handler::<PlayerLeaveEvent, _>(
        DepartureHandler(Arc::clone(gate)),
        EventPriority::Highest,
        true,
    );
    context.register_event_handler::<PlayerMoveEvent, _>(
        GateHandler(Arc::clone(gate)),
        EventPriority::Normal,
        false,
    );
    context.register_event_handler::<PacketReceivedEvent, _>(
        PacketGuard(Arc::clone(gate)),
        EventPriority::Highest,
        true,
    );
    context.register_event_handler::<EntityPickupItemEvent, _>(
        PickupGuard(Arc::clone(gate)),
        EventPriority::Highest,
        true,
    );
}

register_plugin!(GatePlugin);
