use std::time::Duration;

use eyre::Result;

use super::{
    contest::{self, Contest},
    foe::{BOLLARD_HAND, Foe, OIL_THROWER},
    liveliness,
    stage::Stage,
    warnings,
};
use crate::{bot::KEEL_BLADE, report::Report, scenario::ScenarioOptions, server::SlowLine};

const FIRST_PORT: u16 = 25722;
const PING: Duration = Duration::from_millis(100);

/** Every normal enemy that `duel` does not cover, each on its own server. */
pub async fn run(options: &ScenarioOptions) -> Result<Report> {
    let mut report = Report::new("foes: the other normal enemies");
    for (port, foe) in (FIRST_PORT..).zip([OIL_THROWER, BOLLARD_HAND]) {
        check(options, port, foe, &mut report).await?;
    }
    Ok(report)
}

async fn check(options: &ScenarioOptions, port: u16, foe: Foe, report: &mut Report) -> Result<()> {
    let mut stage = Stage::open(options, port).await?;
    let direct = stage.server.address().to_owned();
    let slow = SlowLine::start(&direct, PING).await?;
    let contest = Contest {
        foe,
        arms: KEEL_BLADE,
        rounds: options.rounds,
    };

    let swift = stage.enter("Swift", &direct).await?;
    contest::check_dodger(&mut stage, &swift, contest, "no ping", report).await?;
    liveliness::check(&mut stage, &swift, foe, report).await?;
    // Last, because a bot that died no longer sees everything around it.
    contest::check_stander(&mut stage, &swift, foe, report).await?;
    swift.client.disconnect();

    let laggy = stage.enter("Laggy", slow.address()).await?;
    contest::check_dodger(&mut stage, &laggy, contest, "100 ms ping", report).await?;
    warnings::check(&mut stage, &laggy, foe, report).await?;
    stage.server.stop().await
}
