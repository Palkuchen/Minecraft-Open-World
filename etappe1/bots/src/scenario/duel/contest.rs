use std::time::Duration;

use azalea::Vec3;
use eyre::Result;
use tokio::time::{Instant, sleep};

use super::{
    NORMAL_ENEMY,
    stage::{CENTER, Stage},
};
use crate::{
    bot::{Arms, Duelist, Fighter, KEEL_BLADE, Tactics, TestBot},
    report::Report,
};

const ENEMY_PLACE: Vec3 = Vec3::new(CENTER.x + 8.0, CENTER.y, CENTER.z);
const FIGHT_TIMEOUT: Duration = Duration::from_secs(60);
const APPEAR_TIMEOUT: Duration = Duration::from_secs(5);
const FULL_HEALTH: f32 = 20.0;
const BREAK: Duration = Duration::from_secs(1);

struct Outcome {
    won: bool,
    health: f32,
    seconds: f64,
    dashes: usize,
}

pub async fn check_dodger(
    stage: &mut Stage,
    bot: &TestBot,
    arms: Arms,
    line: &str,
    rounds: usize,
    report: &mut Report,
) -> Result<()> {
    let mut outcomes = Vec::new();
    for _ in 0..rounds {
        outcomes.push(fight(stage, bot, Tactics::LeavesMarks, arms).await?);
    }
    let won = outcomes.iter().filter(|outcome| outcome.won).count();
    let unhurt = outcomes
        .iter()
        .filter(|outcome| outcome.health >= FULL_HEALTH)
        .count();
    let seconds: Vec<f64> = outcomes.iter().map(|outcome| outcome.seconds).collect();
    let dashes: usize = outcomes.iter().map(|outcome| outcome.dashes).sum();
    report.check(
        &format!("dodging bot beats the normal enemy alone, {line}"),
        rounds > 0 && won == rounds,
        format!("{won} of {rounds} won, {unhurt} unhurt, {dashes} dashes, seconds {seconds:.0?}"),
    );
    Ok(())
}

pub async fn check_stander(stage: &mut Stage, bot: &TestBot, report: &mut Report) -> Result<()> {
    let outcome = fight(stage, bot, Tactics::StandsStill, KEEL_BLADE).await?;
    report.check(
        "standing and striking costs health",
        outcome.health < FULL_HEALTH,
        format!(
            "won: {}, {} health left after {:.1} s",
            outcome.won, outcome.health, outcome.seconds
        ),
    );
    Ok(())
}

async fn fight(stage: &mut Stage, bot: &TestBot, tactics: Tactics, arms: Arms) -> Result<Outcome> {
    stage.prepare(bot, CENTER).await?;
    stage.summon(NORMAL_ENEMY, "husk", ENEMY_PLACE)?;
    let is_over =
        |bot: &TestBot| Fighter::nearest_monster(bot).is_ok_and(|monster| monster.is_none());
    bot.wait_for("enemy", APPEAR_TIMEOUT, |bot| !is_over(bot))
        .await?;
    let deaths = bot.counts().deaths;
    let started = Instant::now();
    let mut duelist = Duelist::new(bot, tactics, arms);
    duelist
        .fight_until(started + FIGHT_TIMEOUT, |bot| {
            is_over(bot) || bot.counts().deaths > deaths
        })
        .await?;
    let seconds = started.elapsed().as_secs_f64();
    let outcome = Outcome {
        won: is_over(bot) && bot.counts().deaths == deaths,
        health: bot.health()?,
        seconds,
        dashes: duelist.dashes,
    };
    sleep(BREAK).await;
    Ok(outcome)
}
