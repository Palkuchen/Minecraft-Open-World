use std::time::Duration;

use azalea::Vec3;
use eyre::Result;
use futures::future::join_all;
use tokio::time::{Instant, sleep};

use super::{
    ScenarioOptions,
    duel::{
        foe::Foe,
        stage::{CENTER, Stage},
    },
};
use crate::{
    bot::{BotGroup, Duelist, Fighter, KEEL_BLADE, Tactics, TestBot},
    report::Report,
};

/** Groups run at the same time on neighbouring ports. */
const PORT: u16 = 25704;
const BOSS: Foe = Foe {
    name: "Testboss",
    key: "testboss",
    body: "ravager",
};
const SELECTOR: &str = "@e[tag=enemy.testboss,limit=1]";
const GROUP_SIZES: [usize; 3] = [2, 4, 8];
/** Health for two, four and eight players: 0.4 more of the base for every player after two. */
const HEALTH: [f64; 3] = [300.0, 540.0, 1020.0];
/** The same after one of them left. */
const HEALTH_AFTER_DROPOUT: [f64; 3] = [300.0, 420.0, 900.0];
const TOLERANCE: f64 = 0.5;
const LATER_PHASES: usize = 2;
const PLACE_RADIUS: f64 = 9.0;
const FIGHT_TIMEOUT: Duration = Duration::from_secs(240);
const LEAVE_AFTER: Duration = Duration::from_secs(8);
const LOOK_AFTER_DROPOUT: Duration = Duration::from_secs(11);
const APPEAR_TIMEOUT: Duration = Duration::from_secs(5);
const START_TIME: Duration = Duration::from_millis(1500);
const PHASE_LINE: &str = "enters phase";

/** The test boss against groups of bots, one of which drops out, and against a lone standing bot. */
pub async fn run(options: &ScenarioOptions) -> Result<Report> {
    let mut report = Report::new("boss: phases, group sizes and dropouts");
    let mut stage = Stage::open(options, port_for(options.group)?).await?;
    check_stander(&mut stage, &mut report).await?;
    for (index, size) in GROUP_SIZES.into_iter().enumerate() {
        if options.group.is_some_and(|only| only != size) {
            continue;
        }
        let expected = (HEALTH[index], HEALTH_AFTER_DROPOUT[index]);
        check_group(&mut stage, size, expected, &mut report).await?;
    }
    stage.server.stop().await?;
    Ok(report)
}

fn port_for(group: Option<usize>) -> Result<u16> {
    Ok(PORT + u16::try_from(group.unwrap_or_default())?)
}

async fn check_stander(stage: &mut Stage, report: &mut Report) -> Result<()> {
    let address = stage.server.address().to_owned();
    let bot = stage.enter("Stander", &address).await?;
    stage.summon(BOSS, CENTER + Vec3::new(2.5, 0.0, 0.0))?;
    bot.wait_for("boss", APPEAR_TIMEOUT, |bot| !is_over(bot))
        .await?;
    let started = Instant::now();
    Duelist::new(&bot, Tactics::StandsStill, KEEL_BLADE)
        .fight_until(started + FIGHT_TIMEOUT, |bot| {
            is_over(bot) || bot.counts().deaths > 0
        })
        .await?;
    let seconds = started.elapsed().as_secs_f64();
    // The server is asked, because a dead bot forgets the entities around it.
    let boss_stands = stage.full_health_of(SELECTOR).await.is_ok();
    report.check(
        "a bot that only stands and strikes loses",
        bot.counts().deaths > 0 && boss_stands,
        format!("after {seconds:.1} s"),
    );
    bot.client.disconnect();
    stage.server.command("kill @e[type=!minecraft:player]")?;
    sleep(START_TIME).await;
    Ok(())
}

async fn check_group(
    stage: &mut Stage,
    size: usize,
    expected: (f64, f64),
    report: &mut Report,
) -> Result<()> {
    let address = stage.server.address().to_owned();
    let mut group = BotGroup::default();
    let mut bots = Vec::with_capacity(size);
    for index in 0..size {
        let bot = stage
            .enter_with(&mut group, &format!("Group{size}x{index}"), &address)
            .await?;
        let angle = std::f64::consts::TAU * index as f64 / size as f64;
        let place = CENTER + Vec3::new(angle.cos(), 0.0, angle.sin()) * PLACE_RADIUS;
        stage.move_to(&bot, place)?;
        bots.push(bot);
    }
    let phases_before = phases_seen(stage)?;
    stage.summon(BOSS, CENTER)?;
    sleep(START_TIME).await;
    let full = stage.full_health_of(SELECTOR).await?;
    let started = Instant::now();
    let fights = bots.iter().enumerate().map(|(index, bot)| async move {
        let leaves = index == 0;
        let deadline = if leaves { LEAVE_AFTER } else { FIGHT_TIMEOUT };
        let mut duelist = Duelist::new(bot, Tactics::LeavesMarks, KEEL_BLADE);
        let outcome = duelist
            .fight_until(started + deadline, |bot| {
                is_over(bot) || bot.counts().deaths > 0
            })
            .await;
        if leaves {
            bot.client.disconnect();
        }
        outcome.map(|()| duelist.dashes)
    });
    let look = async {
        sleep(LOOK_AFTER_DROPOUT).await;
        stage.full_health_of(SELECTOR).await
    };
    let (outcomes, full_after) = tokio::join!(join_all(fights), look);
    let full_after = full_after?;
    let dashes: usize = outcomes.into_iter().sum::<Result<usize>>()?;
    let survivors = &bots[1..];
    let won = survivors.iter().any(is_over);
    let deaths: usize = survivors.iter().map(|bot| bot.counts().deaths).sum();
    let phases = phases_seen(stage)? - phases_before;
    report.check(
        &format!("{size} bots, one leaves, run through all phases"),
        won && phases == LATER_PHASES,
        format!(
            "won: {won} after {:.1} s, {phases} phase changes, {deaths} deaths, {dashes} dashes",
            started.elapsed().as_secs_f64()
        ),
    );
    let fits = |actual: f64, wanted: f64| (actual - wanted).abs() < TOLERANCE;
    report.check(
        &format!("boss health follows a group of {size}"),
        fits(full, expected.0) && fits(full_after, expected.1),
        format!("{full} at the start, {full_after} after the dropout, expected {expected:?}"),
    );
    for bot in survivors {
        bot.client.disconnect();
    }
    stage.server.command("kill @e[type=!minecraft:player]")?;
    sleep(START_TIME).await;
    Ok(())
}

fn is_over(bot: &TestBot) -> bool {
    Fighter::nearest_creature(bot).is_ok_and(|monster| monster.is_none())
}

fn phases_seen(stage: &Stage) -> Result<usize> {
    Ok(stage.server.log()?.matches(PHASE_LINE).count())
}
