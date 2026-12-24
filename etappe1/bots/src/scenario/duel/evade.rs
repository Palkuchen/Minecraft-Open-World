use std::time::Duration;

use azalea::Vec3;
use eyre::Result;
use tokio::time::{Instant, sleep, sleep_until};

use super::{
    NORMAL_ENEMY,
    stage::{ARENA_HALF_SIZE, CENTER, Stage},
};
use crate::{
    bot::{Fighter, Mark, TestBot, press_dodge},
    report::Report,
};

/** With the back to a wall the dodge does not move the bot, so only its timing can help. */
const AT_WALL: Vec3 = Vec3::new(CENTER.x, CENTER.y, 1.35 - ARENA_HALF_SIZE as f64);
const ENEMY_DISTANCE: f64 = 2.5;
const TOWARDS_ENEMY: f32 = 0.0;
/** The swing of the normal enemy: announced for 24 ticks, decided 2 ticks after the strike. */
const DECISION: Duration = Duration::from_millis(1300);
const IN_TIME: Duration = Duration::from_millis(200);
const TOO_EARLY: Duration = Duration::from_millis(900);
const MARK_TIMEOUT: Duration = Duration::from_secs(8);
const ENEMY: &str = "@e[tag=enemy.schlicklaeufer,limit=1]";
const COUNTER_DAMAGE: f64 = 7.5;
const TOLERANCE: f64 = 0.05;

pub async fn check(stage: &mut Stage, bot: &TestBot, report: &mut Report) -> Result<()> {
    let late_loss = dodge_before_hit(stage, bot, IN_TIME).await?;
    let before = stage.health_of(ENEMY).await?;
    if let Some(enemy) = Fighter::nearest_monster(bot)? {
        enemy.look_at()?;
        enemy.attack();
    }
    sleep(Duration::from_millis(200)).await;
    let counter = before - stage.health_of(ENEMY).await?;
    let early_loss = dodge_before_hit(stage, bot, TOO_EARLY).await?;
    report.check(
        "only a dodge at the right moment avoids the hit",
        late_loss <= 0.0 && early_loss > 0.0,
        format!("health lost: {late_loss} in time, {early_loss} too early"),
    );
    report.check(
        "an avoided hit opens a stronger strike",
        (counter - COUNTER_DAMAGE).abs() < TOLERANCE,
        format!("{counter} damage, expected {COUNTER_DAMAGE}"),
    );
    stage.prepare(bot, CENTER).await
}

/** Returns the health the attack cost. */
async fn dodge_before_hit(stage: &mut Stage, bot: &TestBot, lead: Duration) -> Result<f32> {
    stage.prepare(bot, AT_WALL).await?;
    bot.client.set_direction(TOWARDS_ENEMY, 0.0)?;
    stage.summon(
        NORMAL_ENEMY,
        "husk",
        AT_WALL + Vec3::new(0.0, 0.0, ENEMY_DISTANCE),
    )?;
    bot.wait_for("mark", MARK_TIMEOUT, |bot| {
        Mark::seen_by(bot).is_ok_and(|marks| !marks.is_empty())
    })
    .await?;
    let decision = Instant::now() + DECISION;
    let health = bot.health()?;
    sleep_until(decision - lead).await;
    press_dodge(bot);
    sleep_until(decision + Duration::from_millis(250)).await;
    Ok(health - bot.health()?)
}
