use std::time::Duration;

use azalea::Vec3;
use eyre::Result;
use tokio::time::{Instant, sleep};

use super::{
    ScenarioOptions,
    duel::stage::{CENTER, Stage},
};
use crate::{
    bot::{BotGroup, Duelist, Fighter, KEEL_BLADE, Tactics, TestBot},
    report::Report,
};

const PORT: u16 = 25726;
const BOSS: &str = "@e[tag=enemy.testboss,limit=1]";
/** The room lies below the platform on which the bots wait. */
const ROOM_FLOOR: f64 = 181.0;
const ROOM_HEIGHT: f64 = 8.0;
const EXIT: Vec3 = Vec3::new(13.5, ROOM_FLOOR, 13.5);
const EXIT_RADIUS: f64 = 1.0;
const LEAST_RETREAT: Duration = Duration::from_millis(3900);
const RETREAT_TIMEOUT: Duration = Duration::from_secs(30);
const MOVE_TIMEOUT: Duration = Duration::from_secs(10);
const FIGHT_TIMEOUT: Duration = Duration::from_secs(180);
const LOOK_INTERVAL: Duration = Duration::from_millis(100);
const SETTLE_TIME: Duration = Duration::from_secs(2);
const PHASE_ANNOUNCEMENTS: [&str; 4] = [
    "Testboss · Phase 2 von 3",
    "Phase 2",
    "Testboss · Phase 3 von 3",
    "Phase 3",
];
const ENTER: &str = "/probe boss";

/** The room of the test boss: entering together, retreating one by one, winning. */
pub async fn run(options: &ScenarioOptions) -> Result<Report> {
    let mut report = Report::new("room: entering, retreating and winning");
    let mut stage = Stage::open(options, PORT).await?;
    let address = stage.server.address().to_owned();
    let mut group = BotGroup::default();
    let first = stage.enter_with(&mut group, "First", &address).await?;
    let second = stage.enter_with(&mut group, "Second", &address).await?;
    check_retreat(&mut stage, &first, &second, &mut report).await?;
    check_victory(&mut stage, &first, &second, &mut report).await?;
    stage.server.stop().await?;
    Ok(report)
}

async fn check_retreat(
    stage: &mut Stage,
    first: &TestBot,
    second: &TestBot,
    report: &mut Report,
) -> Result<()> {
    enter(first, second).await?;
    let started = Instant::now();
    let mut duelist = Duelist::new(second, Tactics::LeavesMarks, KEEL_BLADE);
    let (fight, retreat) = tokio::join!(
        duelist.fight_until(started + RETREAT_TIMEOUT, |_| !is_inside(first)),
        stand_at_exit(stage, first)
    );
    fight?;
    let took = retreat?;
    let goes_on = is_inside(second) && stage.full_health_of(BOSS).await.is_ok();
    report.check(
        "standing at the exit brings one player out, the fight goes on",
        !is_inside(first) && took >= LEAST_RETREAT && goes_on,
        format!(
            "out after {:.1} s, the other one still fights: {goes_on}",
            took.as_secs_f64()
        ),
    );
    stage.move_to(second, CENTER)?;
    sleep(SETTLE_TIME).await;
    let is_gone = stage.full_health_of(BOSS).await.is_err();
    report.check(
        "an empty room has no boss",
        is_gone,
        format!("boss gone: {is_gone}"),
    );
    Ok(())
}

async fn check_victory(
    stage: &mut Stage,
    first: &TestBot,
    second: &TestBot,
    report: &mut Report,
) -> Result<()> {
    for bot in [first, second] {
        stage.prepare(bot, CENTER).await?;
    }
    let before = [first, second].map(|bot| bot.counts().announcements.len());
    enter(first, second).await?;
    let started = Instant::now();
    let deadline = started + FIGHT_TIMEOUT;
    let mut duelists =
        [first, second].map(|bot| Duelist::new(bot, Tactics::LeavesMarks, KEEL_BLADE));
    let [one, two] = &mut duelists;
    let (one, two) = tokio::join!(
        one.fight_until(deadline, is_over),
        two.fight_until(deadline, is_over)
    );
    one?;
    two?;
    let seconds = started.elapsed().as_secs_f64();
    let deaths = first.counts().deaths + second.counts().deaths;
    let mut back = true;
    for bot in [first, second] {
        back &= bot
            .wait_for("way back", MOVE_TIMEOUT, |bot| !is_inside(bot))
            .await
            .is_ok();
    }
    report.check(
        "two bots win in the room and are brought back",
        back && deaths == 0,
        format!("back: {back}, {deaths} deaths, {seconds:.1} s"),
    );
    let shown = [first, second]
        .into_iter()
        .zip(before)
        .map(|(bot, before)| {
            let announcements = bot.counts().announcements;
            announcements[before..]
                .iter()
                .filter(|text| text.contains("Phase"))
                .cloned()
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    report.check(
        "both see every new phase once",
        shown.iter().all(|texts| texts == &PHASE_ANNOUNCEMENTS),
        format!("{shown:?}"),
    );
    Ok(())
}

/** One bot asks, both come along. */
async fn enter(first: &TestBot, second: &TestBot) -> Result<()> {
    first.client.chat(ENTER);
    for bot in [first, second] {
        bot.wait_for("room", MOVE_TIMEOUT, is_inside).await?;
        bot.wait_for("boss", MOVE_TIMEOUT, |bot| !is_over(bot))
            .await?;
    }
    Ok(())
}

/** Goes back whenever a hit pushed it away. Returns how long it took to get out. */
async fn stand_at_exit(stage: &mut Stage, bot: &TestBot) -> Result<Duration> {
    let started = Instant::now();
    stage.move_to(bot, EXIT)?;
    while started.elapsed() < RETREAT_TIMEOUT {
        sleep(LOOK_INTERVAL).await;
        if !is_inside(bot) {
            break;
        }
        if bot.position()?.distance_to(EXIT) > EXIT_RADIUS {
            stage.move_to(bot, EXIT)?;
        }
    }
    Ok(started.elapsed())
}

fn is_inside(bot: &TestBot) -> bool {
    bot.position()
        .is_ok_and(|place| (ROOM_FLOOR - 1.0..ROOM_FLOOR + ROOM_HEIGHT).contains(&place.y))
}

fn is_over(bot: &TestBot) -> bool {
    Fighter::nearest_creature(bot).is_ok_and(|creature| creature.is_none())
}
