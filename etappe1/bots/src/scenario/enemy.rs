use std::time::Duration;

use azalea::{
    Vec3,
    pathfinder::{PathfinderClientExt, PathfinderOpts, goals::RadiusGoal},
};
use eyre::Result;
use tokio::time::{Instant, sleep};

use super::{
    ScenarioOptions,
    arena::{Arena, FLOOR_Y},
};
use crate::{
    bot::{BotGroup, TestBot, Warning},
    report::Report,
    server::{TestServer, parse_mean_tick},
};

pub const PORT: u16 = 25702;
pub const ARENA_HALF_SIZE: i32 = 14;
const STANDER: &str = "Stander";
const DODGER: &str = "Dodger";
const STANDER_POINT: Vec3 = Vec3::new(0.5, FLOOR_Y as f64 + 1.0, 0.5);
const DODGER_POINT: Vec3 = Vec3::new(1.5, FLOOR_Y as f64 + 1.0, 0.5);
const RETURN_RADIUS: f32 = 0.5;
const ESCAPE_MARGIN: f64 = 1.0;
const WARNING_TIMEOUT: Duration = Duration::from_secs(20);
const STRIKE_TIMEOUT: Duration = Duration::from_secs(5);
const STEP_TIMEOUT: Duration = Duration::from_secs(10);
const DAMAGE_DELAY: Duration = Duration::from_millis(300);
const SETTLE_TIME: Duration = Duration::from_secs(2);
const CROWD_SIDE: i32 = 5;
const CROWD_SPACING: i32 = 4;
const CROWD_TIME: Duration = Duration::from_secs(20);
const MIN_WARNING: Duration = Duration::from_millis(1200);

struct Attack {
    both_inside: bool,
    stander_damage: f32,
    dodger_damage: f32,
    warning: Duration,
}

pub async fn run(options: &ScenarioOptions) -> Result<Report> {
    let mut report =
        Report::new("enemy: announced area attack against a dodging and a standing bot");
    let mut server = TestServer::start_with_plugins(
        &options.pumpkin,
        &options.run_dir.join("server"),
        PORT,
        &[&options.plugin],
    )
    .await?;
    Arena::build(&mut server, ARENA_HALF_SIZE).await?;
    let mut group = BotGroup::default();
    let stander = group.join(STANDER, server.address()).await?;
    let dodger = group.join(DODGER, server.address()).await?;
    place(&mut server, STANDER, STANDER_POINT)?;
    place(&mut server, DODGER, DODGER_POINT)?;
    sleep(SETTLE_TIME).await;
    summon_enemy(&mut server, 5, 0)?;

    let mut attacks = Vec::with_capacity(options.rounds);
    for _ in 0..options.rounds {
        attacks.push(watch_attack(&stander, &dodger).await?);
        server.command(&format!(
            "effect give {STANDER} minecraft:instant_health 1 5"
        ))?;
        // Every hit knocks the standing bot back, out of the next area after a few attacks.
        place(&mut server, STANDER, STANDER_POINT)?;
        dodger
            .walk_to(DODGER_POINT, RETURN_RADIUS, STEP_TIMEOUT)
            .await?;
    }
    summarize(&mut report, &attacks);
    check_interruption(&mut server, &stander, &mut report).await?;
    measure_crowd(&mut server, &mut report).await?;
    server.stop().await?;
    Ok(report)
}

fn place(server: &mut TestServer, name: &str, point: Vec3) -> Result<()> {
    server.command(&format!("tp {name} {} {} {}", point.x, point.y, point.z))
}

pub fn summon_enemy(server: &mut TestServer, x: i32, z: i32) -> Result<()> {
    server.command(&format!(
        "summon minecraft:husk {x} {} {z} {{Tags:[\"test_enemy\"],IsBaby:0b}}",
        FLOOR_Y + 1
    ))
}

/** The dodger only reacts to the warning its client received. */
async fn watch_attack(stander: &TestBot, dodger: &TestBot) -> Result<Attack> {
    let warning = wait_for_warning(dodger).await?;
    let announced = Instant::now();
    let both_inside = warning.contains(stander.position()?) && warning.contains(dodger.position()?);
    let (stander_health, dodger_health) = (stander.health()?, dodger.health()?);
    dodger.client.start_goto_with_opts(
        RadiusGoal {
            pos: warning.escape_from(dodger.position()?, ESCAPE_MARGIN),
            radius: RETURN_RADIUS,
        },
        PathfinderOpts::new().allow_mining(false),
    );
    dodger
        .wait_for("strike", STRIKE_TIMEOUT, |bot| {
            Warning::is_gone(bot).unwrap_or(false)
        })
        .await?;
    let warning = announced.elapsed();
    sleep(DAMAGE_DELAY).await;
    Ok(Attack {
        both_inside,
        stander_damage: stander_health - stander.health()?,
        dodger_damage: dodger_health - dodger.health()?,
        warning,
    })
}

async fn wait_for_warning(bot: &TestBot) -> Result<Warning> {
    let deadline = Instant::now() + WARNING_TIMEOUT;
    loop {
        if let Some(warning) = Warning::seen_by(bot)? {
            return Ok(warning);
        }
        eyre::ensure!(Instant::now() < deadline, "no warning seen");
        sleep(Duration::from_millis(10)).await;
    }
}

fn summarize(report: &mut Report, attacks: &[Attack]) {
    let total = attacks.len();
    let count = |condition: fn(&Attack) -> bool| attacks.iter().filter(|a| condition(a)).count();
    let inside = count(|attack| attack.both_inside);
    let stander_hits = count(|attack| attack.stander_damage > 0.0);
    let dodger_hits = count(|attack| attack.dodger_damage > 0.0);
    let shortest = attacks.iter().map(|a| a.warning).min().unwrap_or_default();
    let damages: Vec<f32> = attacks.iter().map(|a| a.stander_damage).collect();
    report.check(
        "both start inside the marked area",
        total > 0 && inside == total,
        format!("{inside} of {total} attacks"),
    );
    report.check(
        "standing bot is hit",
        total > 0 && stander_hits == total,
        format!("{stander_hits} of {total} attacks, damage {damages:?}"),
    );
    report.check(
        "dodging bot stays unhurt",
        total > 0 && dodger_hits == 0,
        format!("hit by {dodger_hits} of {total} attacks"),
    );
    report.check(
        "warning is visible long enough",
        shortest >= MIN_WARNING,
        format!(
            "shortest {} ms, at least {} ms",
            shortest.as_millis(),
            MIN_WARNING.as_millis()
        ),
    );
}

async fn check_interruption(
    server: &mut TestServer,
    stander: &TestBot,
    report: &mut Report,
) -> Result<()> {
    wait_for_warning(stander).await?;
    let health = stander.health()?;
    server.command("kill @e[tag=test_enemy]")?;
    let cleared = stander
        .wait_for("cleared warning", STRIKE_TIMEOUT, |bot| {
            Warning::is_gone(bot).unwrap_or(false)
        })
        .await;
    sleep(SETTLE_TIME).await;
    let damage = health - stander.health()?;
    report.check(
        "killing the enemy cancels the attack",
        cleared.is_ok() && damage <= 0.0,
        format!("warning removed: {}, damage {damage}", cleared.is_ok()),
    );
    Ok(())
}

/** Shows what driving many enemies from a plugin costs. All of them attack the immortal bots. */
async fn measure_crowd(server: &mut TestServer, report: &mut Report) -> Result<()> {
    server.command("effect give @a minecraft:resistance infinite 4 true")?;
    sleep(CROWD_TIME).await;
    let quiet = server.query("tps", STEP_TIMEOUT, parse_mean_tick).await?;
    for row in 0..CROWD_SIDE {
        for column in 0..CROWD_SIDE {
            let place = |index: i32| (index - CROWD_SIDE / 2) * CROWD_SPACING;
            summon_enemy(server, place(column), place(row))?;
        }
    }
    sleep(CROWD_TIME).await;
    let busy = server.query("tps", STEP_TIMEOUT, parse_mean_tick).await?;
    report.measure(
        "mean tick",
        format!(
            "{quiet:.2} ms without enemies, {busy:.2} ms with {} enemies",
            CROWD_SIDE * CROWD_SIDE
        ),
    );
    Ok(())
}
