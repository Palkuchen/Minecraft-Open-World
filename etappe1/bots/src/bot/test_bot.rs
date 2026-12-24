use std::{collections::BTreeMap, sync::Arc, time::Duration};

use azalea::{
    BlockPos, Client, StartClientOpts, Vec3,
    auto_reconnect::AutoReconnectDelay,
    ecs::world::World as EcsWorld,
    pathfinder::{
        PathfinderClientExt, PathfinderOpts,
        goals::{BlockPosGoal, RadiusGoal},
    },
    prelude::*,
    protocol::address::ResolvableAddr,
    registry::item::ItemStack,
};
use eyre::{Result, bail};
use parking_lot::{Mutex, RwLock};
use tokio::{
    sync::mpsc::unbounded_channel,
    time::{Instant, sleep},
};

use super::events::{EventCounts, count_events};

const JOIN_TIMEOUT: Duration = Duration::from_secs(30);
const POLL_INTERVAL: Duration = Duration::from_millis(10);

/** Bots in one group share a client runtime and must stay on the same server. */
#[derive(Default)]
pub struct BotGroup {
    ecs: Option<Arc<RwLock<EcsWorld>>>,
}

impl BotGroup {
    pub async fn join(&mut self, name: &str, address: &str) -> Result<TestBot> {
        let (sender, receiver) = unbounded_channel();
        let account = Account::offline(name);
        let resolved = address.resolve().await?;
        let options = match &self.ecs {
            None => StartClientOpts::new(account, resolved, Some(sender)),
            Some(ecs) => StartClientOpts {
                ecs_lock: ecs.clone(),
                account,
                connect_opts: azalea::join::ConnectOpts {
                    address: resolved,
                    server_proxy: None,
                    sessionserver_proxy: None,
                },
                event_sender: Some(sender),
            },
        };
        self.ecs = Some(options.ecs_lock.clone());
        let client = Client::start_client(options).await;
        // A bot that leaves must not come back by itself.
        client.ecs.write().remove_resource::<AutoReconnectDelay>();
        let bot = TestBot {
            name: name.to_owned(),
            counts: count_events(client.clone(), receiver),
            client,
        };
        bot.wait_for("arrival", JOIN_TIMEOUT, |bot| {
            bot.counts().arrivals > 0 && bot.position().is_ok() && bot.health().is_ok()
        })
        .await?;
        Ok(bot)
    }
}

pub struct TestBot {
    pub name: String,
    pub client: Client,
    counts: Arc<Mutex<EventCounts>>,
}

impl TestBot {
    pub fn counts(&self) -> EventCounts {
        self.counts.lock().clone()
    }

    pub fn position(&self) -> Result<Vec3> {
        Ok(self.client.position()?)
    }

    pub fn health(&self) -> Result<f32> {
        Ok(self.client.health()?)
    }

    /** Every filled slot with its full stack data, so enchantments and damage count too. */
    pub fn items(&self) -> Result<BTreeMap<usize, ItemStack>> {
        let menu = self.client.menu()?;
        let slots = menu.slots();
        let filled = slots
            .iter()
            .enumerate()
            .filter(|(_, stack)| stack.is_present());
        Ok(filled
            .map(|(index, stack)| (index, stack.clone()))
            .collect())
    }

    pub fn start_walk_onto(&self, block: BlockPos) {
        self.client.start_goto_with_opts(
            BlockPosGoal(block),
            PathfinderOpts::new().allow_mining(false),
        );
    }

    pub async fn walk_to(&self, target: Vec3, radius: f32, timeout: Duration) -> Result<()> {
        self.client.start_goto_with_opts(
            RadiusGoal {
                pos: target,
                radius,
            },
            PathfinderOpts::new().allow_mining(false),
        );
        let arrived = self
            .wait_for("arrival", timeout, |bot| {
                bot.position()
                    .is_ok_and(|position| position.distance_to(target) <= f64::from(radius) + 1.0)
            })
            .await;
        self.client.stop_pathfinding();
        arrived
    }

    pub async fn wait_for(
        &self,
        what: &str,
        timeout: Duration,
        condition: impl Fn(&Self) -> bool,
    ) -> Result<()> {
        let deadline = Instant::now() + timeout;
        while !condition(self) {
            if let Some(reason) = self.counts().disconnected {
                bail!("{} waiting for {what}: {reason}", self.name);
            }
            if Instant::now() > deadline {
                bail!(
                    "{} waiting for {what}: timeout after {timeout:?}",
                    self.name
                );
            }
            sleep(POLL_INTERVAL).await;
        }
        Ok(())
    }
}
