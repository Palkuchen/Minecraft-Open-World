mod arrival;
mod events;
mod habits;
mod sight;

use std::{sync::Arc, time::Duration};

use azalea::{
    Client, StartClientOpts, auto_reconnect::AutoReconnectDelay, ecs::world::World as EcsWorld,
    prelude::*, protocol::address::ResolvableAddr,
};
use eyre::{Result, bail};
use parking_lot::{Mutex, RwLock};
use tokio::{
    sync::mpsc::unbounded_channel,
    time::{Instant, sleep},
};

pub use events::Diary;
use events::{forget_items, keep_diary};

const JOIN_TIMEOUT: Duration = Duration::from_secs(8);
const JOIN_PAUSE: Duration = Duration::from_millis(500);
const POLL_INTERVAL: Duration = Duration::from_millis(10);

/// One player. It can leave and join again under the same name.
pub struct Bot {
    pub name: String,
    address: String,
    ecs: Option<Arc<RwLock<EcsWorld>>>,
    connection: Option<Connection>,
}

struct Connection {
    client: Client,
    diary: Arc<Mutex<Diary>>,
}

impl Bot {
    pub fn new(name: &str, address: &str) -> Self {
        Self {
            name: name.to_owned(),
            address: address.to_owned(),
            ecs: None,
            connection: None,
        }
    }

    pub async fn joined(name: &str, address: &str) -> Result<Self> {
        let mut bot = Self::new(name, address);
        bot.join().await?;
        Ok(bot)
    }

    /// Tries once. A refused login is an error with the reason of the server.
    pub async fn join(&mut self) -> Result<()> {
        self.leave().await;
        let (sender, receiver) = unbounded_channel();
        let account = Account::offline(&self.name);
        let mut options = StartClientOpts::new(
            account,
            self.address.as_str().resolve().await?,
            Some(sender),
        );
        if let Some(ecs) = &self.ecs {
            forget_items(&mut ecs.write());
            options.ecs_lock = Arc::clone(ecs);
        }
        // A test decides itself when a bot comes back.
        options
            .ecs_lock
            .write()
            .remove_resource::<AutoReconnectDelay>();
        self.ecs = Some(Arc::clone(&options.ecs_lock));
        let client = Client::start_client(options).await;
        self.connection = Some(Connection {
            diary: keep_diary(client.clone(), receiver),
            client,
        });
        self.wait_for("the level", JOIN_TIMEOUT, |bot| {
            bot.sees_ground() && bot.health().is_ok()
        })
        .await
    }

    /// Tries again until the server lets the bot in.
    pub async fn join_within(&mut self, timeout: Duration) -> Result<()> {
        let deadline = Instant::now() + timeout;
        loop {
            match self.join().await {
                Err(error) if Instant::now() < deadline => {
                    println!("     {} tries again: {error}", self.name);
                    sleep(JOIN_PAUSE).await;
                }
                result => return result,
            }
        }
    }

    /// Closes the connection without a word, like a lost network.
    pub async fn leave(&mut self) {
        if let Some(connection) = self.connection.take() {
            connection.client.disconnect();
            sleep(JOIN_PAUSE).await;
        }
    }

    pub fn is_online(&self) -> bool {
        self.connection.is_some() && self.diary().ended.is_none()
    }

    pub fn diary(&self) -> Diary {
        match &self.connection {
            Some(connection) => connection.diary.lock().clone(),
            None => Diary::default(),
        }
    }

    pub fn client(&self) -> Result<&Client> {
        match &self.connection {
            Some(connection) => Ok(&connection.client),
            None => bail!("{} is not connected", self.name),
        }
    }

    pub fn uuid(&self) -> String {
        Account::offline(&self.name).uuid().to_string()
    }

    pub async fn wait_for(
        &self,
        what: &str,
        timeout: Duration,
        condition: impl Fn(&Self) -> bool,
    ) -> Result<()> {
        let deadline = Instant::now() + timeout;
        while !condition(self) {
            if let Some(reason) = self.diary().ended {
                bail!("{} waited for {what}: {reason}", self.name);
            }
            if Instant::now() > deadline {
                bail!(
                    "{} waited {timeout:?} for {what} at {:?} after {} arrivals",
                    self.name,
                    self.position().ok(),
                    self.diary().arrivals
                );
            }
            sleep(POLL_INTERVAL).await;
        }
        Ok(())
    }
}
