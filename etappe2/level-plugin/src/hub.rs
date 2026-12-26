use std::sync::Arc;

use async_lock::Mutex;
use figures::{
    item::GroundItem,
    rules::{combat::CombatRules, lag::LagRules},
};
use pumpkin_plugin_api::{Server, world::World};

use crate::{
    chunks::ChunkHold,
    clock::Clock,
    ground::Ground,
    incoming::Attackers,
    keeper_client::KeeperClient,
    level::Level,
    linger,
    roster::{Phase, Roster},
    saving::{Saving, save_if_due},
    social::Listener,
};

/// Everything the handlers of one level share.
pub struct Hub {
    pub level: Level,
    pub keeper: KeeperClient,
    pub roster: Roster,
    pub clock: Clock,
    pub combat: CombatRules,
    pub attackers: Attackers,
    pub ground: Ground,
    pub item_chunks: ChunkHold,
    pub linger_chunks: ChunkHold,
    pub saving: Saving,
    pub listener: Listener,
    /// Held while figures arrive and while the level is saved, so the two never mix.
    pub exclusive: Mutex<()>,
}

impl Hub {
    pub fn new(level: Level, keeper: KeeperClient, ground: Vec<GroundItem>) -> Self {
        Self {
            level,
            keeper,
            roster: Roster::default(),
            clock: Clock::new(LagRules::default()),
            combat: CombatRules::default(),
            attackers: Attackers::default(),
            ground: Ground::new(ground),
            item_chunks: ChunkHold::default(),
            linger_chunks: ChunkHold::default(),
            saving: Saving::default(),
            listener: Listener::default(),
            exclusive: Mutex::new(()),
        }
    }

    pub fn world(&self, server: &Server) -> Result<World, String> {
        let world = server.get_all_worlds().into_iter().next();
        world.ok_or_else(|| "the server has no world".to_owned())
    }

    /// Saves one last time after an orderly stop has disconnected everyone.
    pub async fn close(self: &Arc<Self>, server: &Server) {
        let _turn = self.exclusive.lock().await;
        if let Ok(world) = self.world(server) {
            linger::watch(self, &world);
        }
        for resident in self.roster.lock().residents.values_mut() {
            if matches!(resident.phase, Phase::Lingering { .. }) {
                resident.phase = Phase::Leaving;
            }
        }
        self.saving.request_now();
        save_if_due(self, server).await;
    }
}
