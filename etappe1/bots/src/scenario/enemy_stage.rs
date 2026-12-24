use std::time::Duration;

use eyre::Result;
use tokio::time::{Instant, sleep};

use super::{
    ScenarioOptions,
    arena::{Arena, FLOOR_Y},
    enemy::{ARENA_HALF_SIZE, PORT, summon_enemy},
};
use crate::{report::Report, server::TestServer};

const JOIN_TIMEOUT: Duration = Duration::from_secs(90);
const POLL_INTERVAL: Duration = Duration::from_secs(1);
const ANSWER_TIMEOUT: Duration = Duration::from_secs(5);
const LOOKING_DOWN: i32 = 25;

/** Lets a real client with the given name watch the test enemy, for pictures. */
pub async fn run(options: &ScenarioOptions) -> Result<Report> {
    let name = &options.name;
    let mut report = Report::new("enemy-stage: test enemy in front of a real client");
    let mut server = TestServer::start_with_plugins(
        &options.pumpkin,
        &options.run_dir.join("server"),
        PORT,
        &[&options.plugin],
    )
    .await?;
    Arena::build(&mut server, ARENA_HALF_SIZE).await?;
    println!("waiting for {name} on {}", server.address());
    let deadline = Instant::now() + JOIN_TIMEOUT;
    while !has_joined(&mut server, name).await? {
        eyre::ensure!(Instant::now() < deadline, "{name} did not join");
        sleep(POLL_INTERVAL).await;
    }
    report.check("join", true, name.clone());
    let standing = FLOOR_Y + 1;
    server.command(&format!("tp {name} 0 {standing} -6 0 {LOOKING_DOWN}"))?;
    server.command(&format!(
        "effect give {name} minecraft:resistance infinite 4 true"
    ))?;
    server.command("time set noon")?;
    summon_enemy(&mut server, 0, 1)?;
    sleep(Duration::from_secs(options.seconds)).await;
    server.stop().await?;
    Ok(report)
}

async fn has_joined(server: &mut TestServer, name: &str) -> Result<bool> {
    let command = format!("execute if entity @a[name={name}]");
    server
        .query(&command, ANSWER_TIMEOUT, |line| {
            if line.contains("Test failed") {
                Some(false)
            } else {
                line.contains("Test passed").then_some(true)
            }
        })
        .await
}
