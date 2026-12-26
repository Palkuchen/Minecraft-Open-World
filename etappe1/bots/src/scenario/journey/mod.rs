mod beginning;
mod fights;
mod places;

use std::time::Duration;

use azalea::{BlockPos, Vec3, pathfinder::PathfinderClientExt};
use eyre::Result;
use tokio::time::sleep;

use super::ScenarioOptions;
use crate::{
    bot::{BotGroup, TestBot},
    report::Report,
    server::LiveLevel,
};

const SETTLE_TIME: Duration = Duration::from_secs(1);
const SWITCH_TIMEOUT: Duration = Duration::from_secs(20);

/** One player on the server of `etappe4/testserver`, which has to run already. */
struct Journey {
    town: LiveLevel,
    land: LiveLevel,
    address: String,
    name: String,
}

/** From the ferry through the gate to the enemies, the boss and death, and to the next figure. */
pub async fn run(options: &ScenarioOptions) -> Result<Report> {
    let mut report = Report::new("journey: town, gate, fights, boss, death and a new figure");
    let journey = Journey {
        town: LiveLevel::new(&options.runtime, "level-a"),
        land: LiveLevel::new(&options.runtime, "level-b"),
        address: options.address.clone(),
        name: format!("Reise{}", std::process::id()),
    };
    let bot = journey.join().await?;
    beginning::check(&journey, &bot, &mut report).await?;
    fights::check_encounter(&journey, &bot, &mut report).await?;
    let bot = fights::check_broken_connection(&journey, bot, &mut report).await?;
    fights::check_boss(&journey, &bot, &mut report).await?;
    fights::check_death(&journey, &bot, &mut report).await?;
    Ok(report)
}

impl Journey {
    async fn join(&self) -> Result<TestBot> {
        let bot = BotGroup::default().join(&self.name, &self.address).await?;
        sleep(SETTLE_TIME).await;
        Ok(bot)
    }

    fn move_to(&self, level: &LiveLevel, place: Vec3) -> Result<()> {
        let Vec3 { x, y, z } = place;
        level.command(&format!("tp {} {x} {y} {z}", self.name))
    }

    /** Full health for the next part. */
    fn heal(&self) -> Result<()> {
        self.land.command(&format!(
            "effect give {} minecraft:instant_health 1 5",
            self.name
        ))
    }

    async fn walk_through(&self, bot: &TestBot, gate: BlockPos) -> Result<()> {
        let arrivals = bot.counts().arrivals;
        bot.start_walk_onto(gate);
        bot.wait_for("the other level", SWITCH_TIMEOUT, |bot| {
            bot.counts().arrivals > arrivals
        })
        .await?;
        bot.client.stop_pathfinding();
        sleep(SETTLE_TIME).await;
        Ok(())
    }
}
