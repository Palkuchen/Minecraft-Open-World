pub mod contest;
mod evade;
mod liveliness;
mod moves;
pub mod stage;
mod warnings;
pub mod weapons;

use std::time::Duration;

use eyre::Result;

use self::stage::Stage;
use super::ScenarioOptions;
use crate::{bot::KEEL_BLADE, report::Report, server::SlowLine};

pub const NORMAL_ENEMY: &str = "schlicklaeufer";
const PORT: u16 = 25703;
const PING: Duration = Duration::from_millis(100);

/** Weapon, dodge and a normal enemy of the combat plugin, first without and then with ping. */
pub async fn run(options: &ScenarioOptions) -> Result<Report> {
    let mut report = Report::new("duel: combo, dodge and announced attacks");
    let mut stage = Stage::open(options, PORT).await?;
    let direct = stage.server.address().to_owned();
    let slow = SlowLine::start(&direct, PING).await?;

    let swift = stage.enter("Swift", &direct).await?;
    moves::check_combo(&mut stage, &swift, KEEL_BLADE, &mut report).await?;
    moves::check_dodge(&mut stage, &swift, &mut report).await?;
    evade::check(&mut stage, &swift, &mut report).await?;
    contest::check_dodger(
        &mut stage,
        &swift,
        KEEL_BLADE,
        "no ping",
        options.rounds,
        &mut report,
    )
    .await?;
    contest::check_stander(&mut stage, &swift, &mut report).await?;
    liveliness::check(&mut stage, &swift, &mut report).await?;
    swift.client.disconnect();

    let laggy = stage.enter("Laggy", slow.address()).await?;
    contest::check_dodger(
        &mut stage,
        &laggy,
        KEEL_BLADE,
        "100 ms ping",
        options.rounds,
        &mut report,
    )
    .await?;
    warnings::check(&mut stage, &laggy, &mut report).await?;
    stage.server.stop().await?;
    Ok(report)
}
