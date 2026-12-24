pub mod contest;
mod evade;
pub mod foe;
pub mod foes;
mod liveliness;
mod moves;
pub mod stage;
mod surge;
mod warnings;
pub mod weapons;

use std::time::Duration;

use eyre::Result;

use self::{contest::Contest, foe::SILT_RUNNER, stage::Stage};
use super::ScenarioOptions;
use crate::{bot::KEEL_BLADE, report::Report, server::SlowLine};

const PORT: u16 = 25703;
const PING: Duration = Duration::from_millis(100);

/** Weapon, dodge and a normal enemy of the combat plugin, first without and then with ping. */
pub async fn run(options: &ScenarioOptions) -> Result<Report> {
    let mut report = Report::new("duel: combo, dodge and announced attacks");
    let mut stage = Stage::open(options, PORT).await?;
    let direct = stage.server.address().to_owned();
    let slow = SlowLine::start(&direct, PING).await?;

    let contest = Contest {
        foe: SILT_RUNNER,
        arms: KEEL_BLADE,
        rounds: options.rounds,
    };

    let swift = stage.enter("Swift", &direct).await?;
    moves::check_combo(&mut stage, &swift, KEEL_BLADE, &mut report).await?;
    moves::check_dodge(&mut stage, &swift, &mut report).await?;
    evade::check(&mut stage, &swift, &mut report).await?;
    surge::check(&mut stage, &swift, &mut report).await?;
    contest::check_dodger(&mut stage, &swift, contest, "no ping", &mut report).await?;
    liveliness::check(&mut stage, &swift, SILT_RUNNER, &mut report).await?;
    // Last, because a bot that died no longer sees everything around it.
    contest::check_stander(&mut stage, &swift, SILT_RUNNER, &mut report).await?;
    swift.client.disconnect();

    let laggy = stage.enter("Laggy", slow.address()).await?;
    contest::check_dodger(&mut stage, &laggy, contest, "100 ms ping", &mut report).await?;
    warnings::check(&mut stage, &laggy, SILT_RUNNER, &mut report).await?;
    stage.server.stop().await?;
    Ok(report)
}
