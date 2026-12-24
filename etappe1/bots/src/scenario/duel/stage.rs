use std::time::Duration;

use azalea::Vec3;
use eyre::Result;
use tokio::time::sleep;

use super::foe::Foe;
use crate::{
    bot::{BotGroup, TestBot},
    scenario::{
        ScenarioOptions,
        arena::{Arena, FLOOR_Y},
    },
    server::TestServer,
};

pub const ARENA_HALF_SIZE: i32 = 14;
const SETTLE_TIME: Duration = Duration::from_secs(1);
const ANSWER_TIMEOUT: Duration = Duration::from_secs(5);
pub const CENTER: Vec3 = Vec3::new(0.5, FLOOR_Y as f64 + 1.0, 0.5);

/** With the back to a wall the dodge does not move the bot, so only its timing can help. */
pub const AT_WALL: Vec3 = Vec3::new(CENTER.x, CENTER.y, 1.35 - ARENA_HALF_SIZE as f64);

/** A server with the combat plugin and an arena. */
pub struct Stage {
    pub server: TestServer,
}

impl Stage {
    pub async fn open(options: &ScenarioOptions, port: u16) -> Result<Self> {
        let mut server = TestServer::start_with_plugins(
            &options.pumpkin,
            &options.run_dir.join("server"),
            port,
            &[&options.combat_plugin],
        )
        .await?;
        Arena::build(&mut server, ARENA_HALF_SIZE).await?;
        Ok(Self { server })
    }

    /** The bot is alone in its runtime, because bots of one group share the address. */
    pub async fn enter(&mut self, name: &str, address: &str) -> Result<TestBot> {
        self.enter_with(&mut BotGroup::default(), name, address)
            .await
    }

    pub async fn enter_with(
        &mut self,
        group: &mut BotGroup,
        name: &str,
        address: &str,
    ) -> Result<TestBot> {
        let bot = group.join(name, address).await?;
        self.server.command(&format!("op {name}"))?;
        sleep(SETTLE_TIME).await;
        bot.client.chat("/probe waffe");
        self.prepare(&bot, CENTER).await?;
        Ok(bot)
    }

    /** Full health at the given place, without enemies. */
    pub async fn prepare(&mut self, bot: &TestBot, place: Vec3) -> Result<()> {
        self.server.command("kill @e[type=!minecraft:player]")?;
        self.heal(bot)?;
        self.move_to(bot, place)?;
        sleep(SETTLE_TIME).await;
        Ok(())
    }

    pub fn heal(&mut self, bot: &TestBot) -> Result<()> {
        self.server.command(&format!(
            "effect give {} minecraft:instant_health 1 5",
            bot.name
        ))
    }

    pub fn move_to(&mut self, bot: &TestBot, place: Vec3) -> Result<()> {
        let Vec3 { x, y, z } = place;
        self.server.command(&format!("tp {} {x} {y} {z}", bot.name))
    }

    pub fn summon(&mut self, foe: Foe, place: Vec3) -> Result<()> {
        let Vec3 { x, y, z } = place;
        let Foe { key, body, .. } = foe;
        self.server.command(&format!(
            "summon minecraft:{body} {x} {y} {z} {{Tags:[\"enemy.{key}\"],IsBaby:0b}}"
        ))
    }

    pub async fn health_of(&mut self, selector: &str) -> Result<f64> {
        self.number(&format!("data get entity {selector} Health"), "data: ")
            .await
    }

    pub async fn full_health_of(&mut self, selector: &str) -> Result<f64> {
        let command = format!("attribute {selector} minecraft:max_health get");
        self.number(&command, " is ").await
    }

    pub async fn reach_of(&mut self, player: &str) -> Result<f64> {
        let command = format!("attribute {player} minecraft:entity_interaction_range get");
        self.number(&command, " is ").await
    }

    async fn number(&mut self, command: &str, label: &str) -> Result<f64> {
        self.server
            .query(command, ANSWER_TIMEOUT, |line| {
                let (_, value) = line.rsplit_once(label)?;
                value.trim().trim_end_matches('f').parse().ok()
            })
            .await
    }
}
