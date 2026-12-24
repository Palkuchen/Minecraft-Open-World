use std::time::Duration;

use azalea::Vec3;
use eyre::Result;
use tokio::time::{Instant, sleep};

use super::{
    ScenarioOptions,
    arena::{Arena, FLOOR_Y},
};
use crate::{
    bot::{BotGroup, Fighter, TestBot},
    report::Report,
    server::TestServer,
};

const PORT: u16 = 25700;
const ARENA_HALF_SIZE: i32 = 12;
const BOT_NAME: &str = "Fighter";
const STEP_TIMEOUT: Duration = Duration::from_secs(20);
const FIGHT_TIMEOUT: Duration = Duration::from_secs(40);
const SERVER_POSITION_TOLERANCE: f64 = 0.5;

pub async fn run(options: &ScenarioOptions) -> Result<Report> {
    let mut report = Report::new("combat: join, walk, fight, die");
    let mut server =
        TestServer::start(&options.pumpkin, &options.run_dir.join("server"), PORT).await?;
    Arena::build(&mut server, ARENA_HALF_SIZE).await?;

    let bot = BotGroup::default().join(BOT_NAME, server.address()).await?;
    report.check("join", true, format!("at {:?}", bot.position()?));
    server.command(&format!("tp {BOT_NAME} 0 {} 0", FLOOR_Y + 1))?;
    server.command(&format!("give {BOT_NAME} minecraft:iron_sword"))?;
    sleep(Duration::from_secs(2)).await;

    check_walk(&mut server, &bot, &mut report).await?;
    check_fight(&mut server, &bot, &mut report).await?;
    check_death(&mut server, &bot, &mut report).await?;
    server.stop().await?;
    Ok(report)
}

async fn check_walk(server: &mut TestServer, bot: &TestBot, report: &mut Report) -> Result<()> {
    let target = Vec3::new(8.5, f64::from(FLOOR_Y + 1), 8.5);
    let walked = bot.walk_to(target, 1.0, STEP_TIMEOUT).await;
    sleep(Duration::from_secs(1)).await;
    let seen_by_bot = bot.position()?;
    let seen_by_server = server_position(server).await?;
    let gap = seen_by_bot.distance_to(seen_by_server);
    report.check(
        "walk",
        walked.is_ok() && gap < SERVER_POSITION_TOLERANCE,
        format!("bot at {seen_by_bot:?}, server says {seen_by_server:?}, {walked:?}"),
    );
    Ok(())
}

async fn check_fight(server: &mut TestServer, bot: &TestBot, report: &mut Report) -> Result<()> {
    server.command(&format!("summon minecraft:husk 0 {} 0", FLOOR_Y + 1))?;
    bot.wait_for("monster", STEP_TIMEOUT, |bot| {
        Fighter::nearest_monster(bot).is_ok_and(|monster| monster.is_some())
    })
    .await?;
    let started = Instant::now();
    let mut fighter = Fighter::new(bot);
    fighter
        .fight_until(started + FIGHT_TIMEOUT, |bot| {
            Fighter::nearest_monster(bot).is_ok_and(|monster| monster.is_none())
        })
        .await?;
    let killed = Fighter::nearest_monster(bot)?.is_none();
    report.check(
        "fight",
        killed && fighter.hits > 0,
        format!(
            "{} hits in {:.1} s, monster gone: {killed}",
            fighter.hits,
            started.elapsed().as_secs_f64()
        ),
    );
    Ok(())
}

async fn check_death(server: &mut TestServer, bot: &TestBot, report: &mut Report) -> Result<()> {
    let health_before = bot.health()?;
    for _ in 0..4 {
        server.command(&format!(
            "execute at {BOT_NAME} run summon minecraft:husk ~1 ~ ~"
        ))?;
    }
    let died = bot
        .wait_for("death by monsters", FIGHT_TIMEOUT, |bot| {
            bot.counts().deaths > 0
        })
        .await;
    report.check(
        "die",
        died.is_ok(),
        format!("health before {health_before}, {died:?}"),
    );
    let respawned = bot
        .wait_for("respawn", STEP_TIMEOUT, |bot| {
            bot.health().is_ok_and(|health| health > 0.0)
        })
        .await;
    report.check("respawn", respawned.is_ok(), format!("{respawned:?}"));
    Ok(())
}

async fn server_position(server: &mut TestServer) -> Result<Vec3> {
    server
        .query(
            &format!("data get entity {BOT_NAME} Pos"),
            STEP_TIMEOUT,
            parse_position,
        )
        .await
}

fn parse_position(line: &str) -> Option<Vec3> {
    let (_, list) = line.split_once("entity data: [")?;
    let (list, _) = list.split_once(']')?;
    let mut numbers = list
        .split(',')
        .map(|number| number.trim().trim_end_matches('d').parse::<f64>());
    Some(Vec3::new(
        numbers.next()?.ok()?,
        numbers.next()?.ok()?,
        numbers.next()?.ok()?,
    ))
}
