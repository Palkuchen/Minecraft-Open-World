use std::time::Duration;

use azalea::Vec3;
use eyre::Result;
use tokio::time::sleep;

use super::{
    foe::SILT_RUNNER,
    stage::{AT_WALL, CENTER, Stage},
};
use crate::{
    bot::{Fighter, Mark, TestBot, press_surge},
    report::Report,
};

const ENEMY: &str = "@e[tag=enemy.schlicklaeufer,limit=1]";
const ENEMY_DISTANCE: f64 = 2.5;
const HALF_TURN: f64 = 180.0;
const DAMAGE: f64 = 8.0;
const TOLERANCE: f64 = 0.05;
const SHORTEST_PUSH: f64 = 1.0;
const ANSWER_TIME: Duration = Duration::from_millis(400);
const COOLDOWN: Duration = Duration::from_millis(6200);
const MARK_TIMEOUT: Duration = Duration::from_secs(8);

/** Sneaking and the use key together, first in ways that must not hit. */
pub async fn check(stage: &mut Stage, bot: &TestBot, report: &mut Report) -> Result<()> {
    stage.prepare(bot, AT_WALL).await?;
    stage.summon(SILT_RUNNER, AT_WALL + Vec3::new(0.0, 0.0, ENEMY_DISTANCE))?;
    after_strike(bot).await?;
    face_enemy(bot, 0.0)?;
    let upright = surge(stage, bot, false).await?;
    after_strike(bot).await?;
    face_enemy(bot, HALF_TURN)?;
    let turned_away = surge(stage, bot, true).await?;
    sleep(COOLDOWN).await;
    stage.heal(bot)?;

    after_strike(bot).await?;
    face_enemy(bot, 0.0)?;
    let before = distance_to_enemy(bot)?;
    let hit = surge(stage, bot, true).await?;
    let pushed = distance_to_enemy(bot)? - before;
    let again = surge(stage, bot, true).await?;
    report.check(
        "the wave hits who is in front, only while sneaking and not twice in a row",
        (hit - DAMAGE).abs() < TOLERANCE && [upright, turned_away, again] == [0.0; 3],
        format!(
            "{hit} damage, expected {DAMAGE}; upright {upright}, turned away {turned_away}, again {again}"
        ),
    );
    report.check(
        "the wave pushes the enemy back",
        pushed >= SHORTEST_PUSH,
        format!("{pushed:.1} blocks"),
    );
    stage.prepare(bot, CENTER).await
}

/** Right after its strike the enemy stands still and can be pushed. */
async fn after_strike(bot: &TestBot) -> Result<()> {
    let is_marked = |bot: &TestBot| Mark::seen_by(bot).is_ok_and(|marks| !marks.is_empty());
    bot.wait_for("mark", MARK_TIMEOUT, is_marked).await?;
    bot.wait_for("strike", MARK_TIMEOUT, |bot| !is_marked(bot))
        .await?;
    Ok(())
}

/** Returns the health it cost the enemy. */
async fn surge(stage: &mut Stage, bot: &TestBot, sneaking: bool) -> Result<f64> {
    let before = stage.health_of(ENEMY).await?;
    press_surge(bot, sneaking).await?;
    sleep(ANSWER_TIME).await;
    Ok(before - stage.health_of(ENEMY).await?)
}

fn face_enemy(bot: &TestBot, turned_by: f64) -> Result<()> {
    if let Some(enemy) = Fighter::nearest_creature(bot)? {
        let (from, to) = (bot.position()?, enemy.position()?);
        let yaw = (from.x - to.x).atan2(to.z - from.z).to_degrees() + turned_by;
        bot.client.set_direction(yaw as f32, 0.0)?;
    }
    Ok(())
}

fn distance_to_enemy(bot: &TestBot) -> Result<f64> {
    let Some(enemy) = Fighter::nearest_creature(bot)? else {
        return Ok(0.0);
    };
    Ok(enemy.position()?.distance_to(bot.position()?))
}
