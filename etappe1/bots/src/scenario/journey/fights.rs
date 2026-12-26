use std::{collections::BTreeMap, time::Duration};

use azalea::{EntityRef, Vec3, registry::item::ItemStack};
use eyre::Result;
use tokio::time::{Instant, sleep};

use super::{
    Journey, SETTLE_TIME,
    beginning::check_new_figure,
    places::{BEFORE_FIRST_ENEMY, BEFORE_SECOND_ENEMY, BOSS_ENTRANCE, BOSS_ROOM, IN_BOSS_ROOM},
};
use crate::{
    bot::{Duelist, Fighter, KEEL_BLADE, Tactics, TestBot, press_surge},
    report::Report,
};

const LOAD_TIME: Duration = Duration::from_secs(5);
const NEAR: f64 = 20.0;
const APPEAR_TIMEOUT: Duration = Duration::from_secs(10);
const FIGHT_TIMEOUT: Duration = Duration::from_secs(60);
const BOSS_TIMEOUT: Duration = Duration::from_secs(150);
const ENTER_TIMEOUT: Duration = Duration::from_secs(12);
/** Everybody has this long to leave the ring again. */
const LEAST_PATIENCE: Duration = Duration::from_secs(5);
const FIRST_BLOWS: Duration = Duration::from_millis(300);
const ABSENCE: Duration = Duration::from_secs(6);
/** Longer than the ring waits. */
const STAY_AFTER_VICTORY: Duration = Duration::from_secs(8);
const STAND_IN: &str = "@e[type=minecraft:mannequin,limit=1]";
const HALF_DEAD: f32 = 8.0;
const BOSS: &str = "@e[type=minecraft:ravager,limit=1]";
const BOSS_HEALTH: f64 = 450.0;
/** So that the bot can be alone against a boss that is made for two. */
const HEAD_START: f64 = 300.0;
const SURGE_DAMAGE: f64 = 8.0;
const DAMAGE_TOLERANCE: f64 = 0.1;

/** The enemies on the path are there, the weapons work, and the wave too. */
pub async fn check_encounter(journey: &Journey, bot: &TestBot, report: &mut Report) -> Result<()> {
    approach(journey, bot, BEFORE_FIRST_ENEMY).await?;
    let enemy = "@e[type=minecraft:husk,tag=encounter.0,limit=1]";
    let full = journey.land.health_of(enemy).await?;
    let mut wave = 0.0;
    let deadline = Instant::now() + FIGHT_TIMEOUT;
    while wave == 0.0 && Instant::now() < deadline {
        if let Some(foe) = near_enemy(bot)
            && foe.position()?.distance_to(bot.position()?) < KEEL_BLADE.reach
        {
            foe.look_at()?;
            press_surge(bot, true).await?;
            sleep(SETTLE_TIME).await;
            wave = full - journey.land.health_of(enemy).await?;
        }
        sleep(Duration::from_millis(50)).await;
    }
    report.check(
        "the wave works on the ground of the level",
        (wave - SURGE_DAMAGE).abs() < DAMAGE_TOLERANCE,
        format!("{wave} damage"),
    );
    let started = Instant::now();
    let mut duelist = Duelist::new(bot, Tactics::LeavesMarks, KEEL_BLADE);
    duelist
        .fight_until(started + FIGHT_TIMEOUT, |bot| near_enemy(bot).is_none())
        .await?;
    report.check(
        "a new figure beats the first enemy with its weapon",
        near_enemy(bot).is_none() && !has_died(bot),
        format!(
            "after {:.1} s with {} strikes, health {}",
            started.elapsed().as_secs_f64(),
            duelist.strikes,
            bot.health()?
        ),
    );
    Ok(())
}

/** The figure stays in the fight when its player vanishes, and the enemy goes on. */
pub async fn check_broken_connection(
    journey: &Journey,
    bot: TestBot,
    report: &mut Report,
) -> Result<TestBot> {
    approach(journey, &bot, BEFORE_SECOND_ENEMY).await?;
    let enemy = "@e[tag=encounter.1,limit=1]";
    let full = journey.land.health_of(enemy).await?;
    let mut duelist = Duelist::new(&bot, Tactics::LeavesMarks, KEEL_BLADE);
    let deadline = Instant::now() + FIGHT_TIMEOUT;
    while journey.land.health_of(enemy).await? >= full && Instant::now() < deadline {
        let soon = Instant::now() + FIRST_BLOWS;
        duelist.fight_until(soon, |_| false).await?;
    }
    journey.heal()?;
    sleep(Duration::from_millis(200)).await;
    let items = bot.items()?;
    bot.client.disconnect();
    drop(bot);
    sleep(SETTLE_TIME).await;
    let before = journey.land.health_of(STAND_IN).await?;
    sleep(ABSENCE).await;
    let after = journey.land.health_of(STAND_IN).await?;
    let bot = journey.join().await?;
    report.check(
        "the enemy attacks a figure whose connection broke",
        after < before,
        format!("health {before} became {after}"),
    );
    report.check(
        "the player comes back into its own figure",
        bot.items()? == items && f64::from(bot.health()?) <= after,
        format!("health {}", bot.health()?),
    );
    Ok(bot)
}

/** Waiting in the ring, the fight in the room, and the way back. */
pub async fn check_boss(journey: &Journey, bot: &TestBot, report: &mut Report) -> Result<()> {
    journey.heal()?;
    let items = bot.items()?;
    journey.move_to(&journey.land, BOSS_ENTRANCE)?;
    let started = Instant::now();
    bot.wait_for("the boss room", ENTER_TIMEOUT, is_in_room)
        .await?;
    let waited = started.elapsed();
    report.check(
        "the ring takes along whoever stays in it",
        waited >= LEAST_PATIENCE,
        format!("after {:.1} s", waited.as_secs_f64()),
    );
    bot.wait_for("the boss", APPEAR_TIMEOUT, |bot| near_enemy(bot).is_some())
        .await?;
    sleep(SETTLE_TIME).await;
    // Azalea falls into the floor while the blocks around it are still on their way.
    journey.move_to(&journey.land, IN_BOSS_ROOM)?;
    // It gets its own health a moment after it appeared.
    while journey.land.health_of(BOSS).await? < BOSS_HEALTH {
        sleep(SETTLE_TIME).await;
    }
    journey
        .land
        .command(&format!("damage {BOSS} {HEAD_START} minecraft:generic"))?;
    let started = Instant::now();
    Duelist::new(bot, Tactics::LeavesMarks, KEEL_BLADE)
        .fight_until(started + BOSS_TIMEOUT, |bot| {
            !is_in_room(bot) || has_died(bot)
        })
        .await?;
    sleep(STAY_AFTER_VICTORY).await;
    let place = bot.position()?;
    report.check(
        "after the victory the figure stands outside and is not taken in again",
        place.distance_to(BOSS_ENTRANCE) < NEAR && has_kept(bot, &items)?,
        format!(
            "at {place:?} after {:.1} s, died: {}",
            started.elapsed().as_secs_f64(),
            has_died(bot)
        ),
    );
    Ok(())
}

/** Killed by an enemy: the cause is right, everything is lost, the next figure begins in town. */
pub async fn check_death(journey: &Journey, bot: &TestBot, report: &mut Report) -> Result<()> {
    let arrivals = bot.counts().arrivals;
    journey
        .land
        .command(&format!("effect clear {}", journey.name))?;
    approach(journey, bot, BEFORE_SECOND_ENEMY).await?;
    journey.land.command(&format!(
        "damage {} {}",
        journey.name,
        bot.health()? - HALF_DEAD
    ))?;
    bot.wait_for("the death", FIGHT_TIMEOUT, has_died).await?;
    let announcements = bot.counts().announcements;
    let cause = announcements
        .into_iter()
        .rfind(|text| text.starts_with("Du bist gestorben"))
        .unwrap_or_default();
    report.check(
        "the player learns which enemy killed the figure",
        cause.contains("getötet von Schlickläufer"),
        cause,
    );
    bot.wait_for("the town", APPEAR_TIMEOUT, |bot| {
        bot.counts().arrivals > arrivals
    })
    .await?;
    sleep(SETTLE_TIME).await;
    check_new_figure(bot, "the next figure begins on the ferry again", report)
}

/** Lands next to an enemy that waits on the path. */
async fn approach(journey: &Journey, bot: &TestBot, place: Vec3) -> Result<()> {
    let (x, z) = (place.x, place.z);
    journey.heal()?;
    // Near enough for the enemy to appear, but not so near that it waits.
    journey.land.command(&format!(
        "effect give {} minecraft:resistance 5 4",
        journey.name
    ))?;
    journey.move_to(&journey.land, Vec3::new(x + 25.0, 110.0, z + 5.0))?;
    sleep(LOAD_TIME).await;
    journey.land.command(&format!(
        "execute positioned {x} 0 {z} positioned over motion_blocking run tp {} ~ ~ ~",
        journey.name
    ))?;
    bot.wait_for("an enemy", APPEAR_TIMEOUT, |bot| near_enemy(bot).is_some())
        .await
}

fn near_enemy(bot: &TestBot) -> Option<EntityRef> {
    let enemy = Fighter::nearest_creature(bot).ok()??;
    let distance = enemy.position().ok()?.distance_to(bot.position().ok()?);
    (distance < NEAR).then_some(enemy)
}

/** There may be loot too. */
fn has_kept(bot: &TestBot, items: &BTreeMap<usize, ItemStack>) -> Result<bool> {
    let now = bot.items()?;
    Ok(items.iter().all(|(slot, item)| now.get(slot) == Some(item)))
}

/** Azalea's own count of deaths misses some of them. */
fn has_died(bot: &TestBot) -> bool {
    let counts = bot.counts();
    let mut announcements = counts.announcements.iter();
    announcements.any(|text| text.starts_with("Du bist gestorben"))
}

fn is_in_room(bot: &TestBot) -> bool {
    bot.position()
        .is_ok_and(|place| BOSS_ROOM.contains(&place.y))
}
