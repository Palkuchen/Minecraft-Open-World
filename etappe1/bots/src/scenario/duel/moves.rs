use std::time::Duration;

use azalea::Vec3;
use eyre::Result;
use tokio::time::sleep;

use super::stage::{CENTER, Stage};
use crate::{
    bot::{Fighter, TestBot, press_dodge},
    report::Report,
};

const DUMMY: &str = "@e[type=minecraft:iron_golem,limit=1]";
const DUMMY_DISTANCE: f64 = 2.0;
const RHYTHM: Duration = Duration::from_millis(650);
const FRANTIC: Duration = Duration::from_millis(100);
const COMBO: [f64; 4] = [5.0, 6.0, 10.0, 5.0];
const TOLERANCE: f64 = 0.05;
const DODGE_PAUSE: Duration = Duration::from_millis(700);
const DASH_LENGTH: std::ops::RangeInclusive<f64> = 2.5..=5.5;
const STANDING: f64 = 0.3;
const SOUTH: f32 = 0.0;

pub async fn check_combo(stage: &mut Stage, bot: &TestBot, report: &mut Report) -> Result<()> {
    let ahead = CENTER + Vec3::new(0.0, 0.0, DUMMY_DISTANCE);
    stage.server.command(&format!(
        "summon minecraft:iron_golem {} {} {} {{NoAI:1b}}",
        ahead.x, ahead.y, ahead.z
    ))?;
    sleep(RHYTHM).await;
    let in_rhythm = strike(stage, bot, RHYTHM, COMBO.len()).await?;
    let as_expected = in_rhythm
        .iter()
        .zip(COMBO)
        .all(|(damage, expected)| (damage - expected).abs() < TOLERANCE);
    report.check(
        "strikes in rhythm deal the damage of the combo",
        as_expected,
        format!("{in_rhythm:?}, expected {COMBO:?}"),
    );
    sleep(RHYTHM * 3).await;
    let clicks = (RHYTHM.as_millis() * 7 / 2 / FRANTIC.as_millis()) as usize;
    let before = stage.health_of(DUMMY).await?;
    for _ in 0..clicks {
        attack_nearest(bot)?;
        sleep(FRANTIC).await;
    }
    let frantic = before - stage.health_of(DUMMY).await?;
    let patient: f64 = COMBO.iter().sum();
    report.check(
        "frantic clicking is weaker",
        frantic > 0.0 && frantic < patient,
        format!("{clicks} clicks dealt {frantic}, four strikes in rhythm {patient}"),
    );
    stage.prepare(bot, CENTER).await
}

pub async fn check_dodge(stage: &mut Stage, bot: &TestBot, report: &mut Report) -> Result<()> {
    bot.client.set_direction(SOUTH, 0.0)?;
    let mut distances = Vec::new();
    for _ in 0..3 {
        let start = bot.position()?;
        press_dodge(bot);
        sleep(DODGE_PAUSE).await;
        distances.push(start.z - bot.position()?.z);
    }
    let [first, second, third] = distances[..] else {
        unreachable!("three dodges")
    };
    report.check(
        "two dodges jump back, the third lacks stamina",
        DASH_LENGTH.contains(&first) && DASH_LENGTH.contains(&second) && third.abs() < STANDING,
        format!("{distances:.2?} blocks"),
    );
    stage.prepare(bot, CENTER).await
}

async fn strike(
    stage: &mut Stage,
    bot: &TestBot,
    pause: Duration,
    count: usize,
) -> Result<Vec<f64>> {
    let mut damages = Vec::new();
    let mut health = stage.health_of(DUMMY).await?;
    for _ in 0..count {
        attack_nearest(bot)?;
        sleep(pause / 2).await;
        let left = stage.health_of(DUMMY).await?;
        damages.push(health - left);
        health = left;
        sleep(pause / 2).await;
    }
    Ok(damages)
}

fn attack_nearest(bot: &TestBot) -> Result<()> {
    if let Some(target) = Fighter::nearest_creature(bot)? {
        target.look_at()?;
        target.attack();
    }
    Ok(())
}
