use std::time::Duration;

use azalea::{SprintDirection, Vec3, WalkDirection};
use eyre::Result;
use tokio::time::{Instant, sleep};

use super::{
    ScenarioOptions,
    duel::{
        foe::{BOLLARD_HAND, Foe, OIL_THROWER, SILT_RUNNER, TEST_BOSS},
        stage::{CENTER, Stage},
    },
};
use crate::{
    bot::{BotGroup, Mark, TestBot},
    report::Report,
};

const PORT: u16 = 25727;
const RUNNERS: usize = 4;
const FOES: [Foe; 4] = [SILT_RUNNER, OIL_THROWER, BOLLARD_HAND, TEST_BOSS];
const FOES_OF_A_KIND: usize = 3;
const WAVE_TIME: Duration = Duration::from_secs(6);
const TURN_INTERVAL: Duration = Duration::from_millis(250);
const DEGREES_PER_TURN: f32 = 40.0;
/** Every mark must be gone this long after its enemy died. */
const CLEANUP_TIME: Duration = Duration::from_millis(1500);
const SUMMON_RADIUS: f64 = 5.0;

/**
 * Bots that keep running among many enemies, which then die in the middle of their attacks. No part
 * of a mark may stay on any screen.
 */
pub async fn run(options: &ScenarioOptions) -> Result<Report> {
    let mut report = Report::new("remains: marks disappear with their attack");
    let mut stage = Stage::open(options, PORT).await?;
    let address = stage.server.address().to_owned();
    let mut group = BotGroup::default();
    let mut bots = Vec::with_capacity(RUNNERS);
    for index in 0..RUNNERS {
        let name = format!("Runner{index}");
        bots.push(stage.enter_with(&mut group, &name, &address).await?);
    }
    stage
        .server
        .command("effect give @a minecraft:resistance 3600 4")?;
    let mut seen = 0;
    let mut remains = Vec::new();
    for _ in 0..options.rounds {
        summon_wave(&mut stage)?;
        seen += run_around(&bots).await?;
        for foe in FOES {
            stage
                .server
                .command(&format!("kill @e[tag=enemy.{}]", foe.key))?;
        }
        sleep(CLEANUP_TIME).await;
        let left: Vec<usize> = bots
            .iter()
            .map(Mark::parts_seen_by)
            .collect::<Result<_>>()?;
        remains.push(left);
    }
    report.check(
        "no part of a mark stays on a screen",
        seen > 0 && remains.iter().flatten().all(|parts| *parts == 0),
        format!("parts left after every wave, by bot: {remains:?}, {seen} marks seen"),
    );
    stage.server.stop().await?;
    Ok(report)
}

fn summon_wave(stage: &mut Stage) -> Result<()> {
    let total = FOES.len() * FOES_OF_A_KIND;
    for index in 0..total {
        let angle = std::f64::consts::TAU * index as f64 / total as f64;
        let place = CENTER + Vec3::new(angle.cos(), 0.0, angle.sin()) * SUMMON_RADIUS;
        stage.summon(FOES[index % FOES.len()], place)?;
    }
    Ok(())
}

/** Returns how many marks were seen at the looks in between. */
async fn run_around(bots: &[TestBot]) -> Result<usize> {
    let started = Instant::now();
    let mut seen = 0;
    let mut yaw = 0.0;
    while started.elapsed() < WAVE_TIME {
        yaw += DEGREES_PER_TURN;
        for (index, bot) in bots.iter().enumerate() {
            let own_yaw = yaw + 360.0 * index as f32 / bots.len() as f32;
            bot.client.set_direction(own_yaw, 0.0)?;
            bot.client.sprint(SprintDirection::Forward);
            seen += Mark::seen_by(bot)?.len();
        }
        sleep(TURN_INTERVAL).await;
    }
    for bot in bots {
        bot.client.walk(WalkDirection::None);
    }
    Ok(seen)
}
