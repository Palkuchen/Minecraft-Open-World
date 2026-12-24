use std::time::Duration;

use eyre::Result;
use tokio::time::sleep;

use super::{
    contest::{self, Contest},
    foe::SILT_RUNNER,
    moves,
    stage::{CENTER, Stage},
};
use crate::{
    bot::{ANCHOR_AXE, Arms, KEEL_BLADE, NET_KNIFE, TestBot},
    report::Report,
    scenario::ScenarioOptions,
};

const PORT: u16 = 25720;
const SETTLE_TIME: Duration = Duration::from_secs(1);
const TOLERANCE: f64 = 0.01;

/** Every weapon in turn: combo, reach and a fight against the normal enemy. */
pub async fn run(options: &ScenarioOptions) -> Result<Report> {
    let mut report = Report::new("weapons: combo, reach and fights with each of them");
    let mut stage = Stage::open(options, PORT).await?;
    let address = stage.server.address().to_owned();
    let bot = stage.enter("Armed", &address).await?;
    bot.client.chat("/probe waffen");
    sleep(SETTLE_TIME).await;
    for arms in [KEEL_BLADE, NET_KNIFE, ANCHOR_AXE] {
        bot.client.set_selected_hotbar_slot(arms.slot);
        sleep(SETTLE_TIME).await;
        check_reach(&mut stage, &bot, arms, &mut report).await?;
        moves::check_combo(&mut stage, &bot, arms, &mut report).await?;
        contest::check_dodger(
            &mut stage,
            &bot,
            Contest {
                foe: SILT_RUNNER,
                arms,
                rounds: options.rounds,
            },
            arms.name,
            &mut report,
        )
        .await?;
    }
    moves::check_switch(&mut stage, &bot, &mut report).await?;
    stage.server.stop().await?;
    Ok(report)
}

async fn check_reach(
    stage: &mut Stage,
    bot: &TestBot,
    arms: Arms,
    report: &mut Report,
) -> Result<()> {
    let reach = stage.reach_of(&bot.name).await?;
    report.check(
        &format!("{} reaches as far as described", arms.name),
        (reach - arms.reach).abs() < TOLERANCE,
        format!("{reach} blocks, expected {}", arms.reach),
    );
    stage.prepare(bot, CENTER).await
}
