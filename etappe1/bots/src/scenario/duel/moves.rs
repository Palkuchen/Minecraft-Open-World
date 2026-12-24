use std::time::Duration;

use azalea::Vec3;
use eyre::Result;
use tokio::time::sleep;

use super::stage::{CENTER, Stage};
use crate::{
    bot::{ANCHOR_AXE, Arms, Fighter, NET_KNIFE, TestBot, press_dodge},
    report::Report,
};

const DUMMY: &str = "@e[type=minecraft:iron_golem,limit=1]";
const DUMMY_DISTANCE: f64 = 2.0;
const FRANTIC: Duration = Duration::from_millis(100);
const APPEAR_TIME: Duration = Duration::from_millis(650);
const SWITCH_TIME: Duration = Duration::from_millis(250);
const TOLERANCE: f64 = 0.05;
const DODGE_PAUSE: Duration = Duration::from_millis(700);
const DASH_LENGTH: std::ops::RangeInclusive<f64> = 2.5..=5.5;
const STANDING: f64 = 0.3;
const SOUTH: f32 = 0.0;

/** One full combo and the first strike of the next one, then the same time of frantic clicking. */
pub async fn check_combo(
    stage: &mut Stage,
    bot: &TestBot,
    arms: Arms,
    report: &mut Report,
) -> Result<()> {
    summon_dummy(stage).await?;
    let expected: Vec<f64> = [arms.combo, &arms.combo[..1]].concat();
    let in_rhythm = strike(stage, bot, arms.rhythm, expected.len()).await?;
    let as_expected = in_rhythm
        .iter()
        .zip(&expected)
        .all(|(damage, expected)| (damage - expected).abs() < TOLERANCE);
    report.check(
        &format!(
            "{}: strikes in rhythm deal the damage of the combo",
            arms.name
        ),
        as_expected,
        format!("{in_rhythm:?}, expected {expected:?}"),
    );
    sleep(arms.rhythm * 3).await;
    let pauses = expected.len() as u32 - 1;
    let clicks = ((arms.rhythm * pauses).as_millis() / FRANTIC.as_millis()) as usize;
    let before = stage.health_of(DUMMY).await?;
    for _ in 0..clicks {
        attack_nearest(bot)?;
        sleep(FRANTIC).await;
    }
    let frantic = before - stage.health_of(DUMMY).await?;
    let patient: f64 = expected.iter().sum();
    report.check(
        &format!("{}: frantic clicking is weaker", arms.name),
        frantic > 0.0 && frantic < patient,
        format!("{clicks} clicks dealt {frantic}, the combo {patient}"),
    );
    stage.prepare(bot, CENTER).await
}

/** Changing to a fast weapon must not shorten the wait after a heavy strike. */
pub async fn check_switch(stage: &mut Stage, bot: &TestBot, report: &mut Report) -> Result<()> {
    summon_dummy(stage).await?;
    bot.client.set_selected_hotbar_slot(ANCHOR_AXE.slot);
    sleep(ANCHOR_AXE.rhythm).await;
    let heavy = strike(stage, bot, SWITCH_TIME, 1).await?;
    bot.client.set_selected_hotbar_slot(NET_KNIFE.slot);
    sleep(SWITCH_TIME).await;
    let at_once = strike(stage, bot, SWITCH_TIME, 1).await?;
    sleep(ANCHOR_AXE.rhythm).await;
    let later = strike(stage, bot, SWITCH_TIME, 1).await?;
    report.check(
        "switching weapons saves no waiting time",
        heavy == ANCHOR_AXE.combo[..1] && at_once == [0.0] && later == NET_KNIFE.combo[..1],
        format!("heavy {heavy:?}, fast at once {at_once:?}, fast later {later:?}"),
    );
    stage.prepare(bot, CENTER).await
}

async fn summon_dummy(stage: &mut Stage) -> Result<()> {
    let ahead = CENTER + Vec3::new(0.0, 0.0, DUMMY_DISTANCE);
    stage.server.command(&format!(
        "summon minecraft:iron_golem {} {} {} {{NoAI:1b}}",
        ahead.x, ahead.y, ahead.z
    ))?;
    sleep(APPEAR_TIME).await;
    Ok(())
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
