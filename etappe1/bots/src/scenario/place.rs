use std::time::Duration;

use azalea::Vec3;
use eyre::Result;
use tokio::time::sleep;

use super::ScenarioOptions;
use crate::{bot::BotGroup, report::Report};

const IN_FRONT_OF_PORTAL_A: Vec3 = Vec3::new(0.5, 64.0, 4.5);
const FACING_PORTAL: (f32, f32) = (0.0, 0.0);
const WALK_TIMEOUT: Duration = Duration::from_secs(40);
const SETTLE_TIME: Duration = Duration::from_secs(1);

/** Leaves a new figure in front of the portal, so that a real client with the same name continues there. */
pub async fn run(options: &ScenarioOptions) -> Result<Report> {
    let mut report = Report::new("place: put a figure in front of the portal");
    let bot = BotGroup::default()
        .join(&options.name, &options.address)
        .await?;
    sleep(SETTLE_TIME).await;
    let walked = bot.walk_to(IN_FRONT_OF_PORTAL_A, 0.5, WALK_TIMEOUT).await;
    sleep(SETTLE_TIME).await;
    let (yaw, pitch) = FACING_PORTAL;
    bot.client.set_direction(yaw, pitch)?;
    sleep(SETTLE_TIME).await;
    report.check(
        "place",
        walked.is_ok(),
        format!("{} at {:?}, {walked:?}", bot.name, bot.position()?),
    );
    bot.client.disconnect();
    sleep(SETTLE_TIME).await;
    Ok(report)
}
