use std::time::Duration;

use azalea::BlockPos;
use eyre::{Result, eyre};
use tokio::time::sleep;

use super::ScenarioOptions;
use crate::{
    bot::{BotGroup, TestBot},
    report::Report,
};

const GROUND_Y: i32 = 64;
pub const PORTAL_A: BlockPos = BlockPos::new(0, GROUND_Y, 10);
pub const PORTAL_B: BlockPos = BlockPos::new(0, GROUND_Y, -10);
const ARRIVAL_IN_B_Z: f64 = -7.5;
const ARRIVAL_IN_A_Z: f64 = 7.5;
const ARRIVAL_TOLERANCE: f64 = 3.0;
pub const MAX_SWITCH: Duration = Duration::from_secs(3);
const WALK_TIMEOUT: Duration = Duration::from_secs(30);
const SETTLE_TIME: Duration = Duration::from_secs(1);
const MAX_HEALTH_CHANGE: f32 = 0.01;

struct Switch {
    duration: Duration,
    problems: Vec<String>,
}

/** Needs the environment of etappe1/portal and only talks to its proxy. */
pub async fn run(options: &ScenarioOptions) -> Result<Report> {
    let mut report = Report::new("portal: switch between two levels");
    let name = format!("Portal{}", std::process::id());
    let bot = BotGroup::default().join(&name, &options.address).await?;
    sleep(SETTLE_TIME).await;

    let filled_slots = bot.items()?.len();
    report.check(
        "test figure",
        filled_slots > 0,
        format!("health {}, {filled_slots} filled slots", bot.health()?),
    );

    let mut durations = Vec::new();
    for round in 0..options.rounds {
        let to_b = round % 2 == 0;
        let switch = switch_level(&bot, to_b).await?;
        let direction = if to_b { "A to B" } else { "B to A" };
        report.check(
            &format!("switch {} {direction}", round + 1),
            switch.problems.is_empty(),
            format!(
                "{:.0} ms {}",
                switch.duration.as_secs_f64() * 1000.0,
                switch.problems.join("; ")
            ),
        );
        durations.push(switch.duration);
    }
    if let (Some(fastest), Some(slowest)) = (durations.iter().min(), durations.iter().max()) {
        report.measure("switch duration", format!("{fastest:?} to {slowest:?}"));
    }
    Ok(report)
}

async fn switch_level(bot: &TestBot, to_b: bool) -> Result<Switch> {
    let (portal, arrival_z) = if to_b {
        (PORTAL_A, ARRIVAL_IN_B_Z)
    } else {
        (PORTAL_B, ARRIVAL_IN_A_Z)
    };
    let health = bot.health()?;
    let items = bot.items()?;
    let before = bot.counts();

    bot.start_walk_onto(portal);
    bot.wait_for("other level", WALK_TIMEOUT, |bot| {
        bot.counts().arrivals > before.arrivals
    })
    .await?;
    let after = bot.counts();
    let started = after
        .last_reconfiguration
        .filter(|_| after.reconfigurations > before.reconfigurations)
        .ok_or_else(|| eyre!("the server never started a reconfiguration"))?;
    let duration = after
        .last_arrival
        .map(|arrival| arrival.saturating_duration_since(started))
        .unwrap_or_default();
    sleep(SETTLE_TIME).await;

    let mut problems = Vec::new();
    if duration > MAX_SWITCH {
        problems.push(format!("slower than {MAX_SWITCH:?}"));
    }
    if (bot.health()? - health).abs() > MAX_HEALTH_CHANGE {
        problems.push(format!("health {health} became {}", bot.health()?));
    }
    if bot.items()? != items {
        problems.push(format!("items {items:?} became {:?}", bot.items()?));
    }
    if (bot.position()?.z - arrival_z).abs() > ARRIVAL_TOLERANCE {
        problems.push(format!("arrived at {:?}", bot.position()?));
    }
    Ok(Switch { duration, problems })
}
