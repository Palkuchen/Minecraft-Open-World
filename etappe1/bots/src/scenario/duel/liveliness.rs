use std::time::Duration;

use azalea::Vec3;
use eyre::Result;
use tokio::time::{Instant, sleep};

use super::{
    foe::Foe,
    stage::{CENTER, Stage},
};
use crate::{
    bot::{Fighter, Mark, TestBot},
    report::Report,
};

const WATCH_TIME: Duration = Duration::from_secs(25);
const LOOK_INTERVAL: Duration = Duration::from_millis(25);
const HEAL_INTERVAL: Duration = Duration::from_secs(3);
/** Smaller changes of the position do not count as a step. */
const STEP: f64 = 0.15;
const LONGEST_REST: Duration = Duration::from_millis(1000);
/** It may circle, but must not end up behind a player who does not turn. */
const WIDEST_TURN: f64 = 100.0;
const MIN_ATTACKS: usize = 4;

/** Outside of its announced attacks, how long does the enemy stand still and how far around does it go? */
pub async fn check(stage: &mut Stage, bot: &TestBot, foe: Foe, report: &mut Report) -> Result<()> {
    stage.prepare(bot, CENTER).await?;
    stage.summon(foe, CENTER + Vec3::new(6.0, 0.0, 0.0))?;
    let started = Instant::now();
    let mut next_heal = started;
    let mut resting_since = started;
    let mut resting_at = CENTER;
    let mut longest = Duration::ZERO;
    let mut walked = 0.0;
    let mut attacks = 0;
    let mut was_marked = false;
    let mut struck_from = None;
    let mut widest = 0.0_f64;
    while started.elapsed() < WATCH_TIME {
        sleep(LOOK_INTERVAL).await;
        let now = Instant::now();
        if now >= next_heal {
            stage.heal(bot)?;
            next_heal = now + HEAL_INTERVAL;
        }
        let Some(enemy) = Fighter::nearest_creature(bot)? else {
            resting_since = now;
            continue;
        };
        let place = enemy.position()?;
        let is_marked = !Mark::seen_by(bot)?.is_empty();
        attacks += usize::from(is_marked && !was_marked);
        let bearing = bearing(bot.position()?, place);
        if is_marked && !was_marked {
            let turned = struck_from.map_or(0.0, |before| turn_between(before, bearing));
            widest = widest.max(turned);
        }
        if is_marked {
            struck_from = Some(bearing);
        }
        was_marked = is_marked;
        let distance = place.distance_to(resting_at);
        if is_marked || distance >= STEP {
            if !is_marked {
                walked += distance;
            }
            resting_since = now;
            resting_at = place;
        }
        longest = longest.max(now - resting_since);
    }
    report.check(
        &format!("{} keeps moving between its attacks", foe.name),
        attacks >= MIN_ATTACKS && longest <= LONGEST_REST && widest <= WIDEST_TURN,
        format!(
            "{attacks} attacks, stood still for {} ms at most, walked {walked:.0} blocks, turned {widest:.0} degrees around the bot at most",
            longest.as_millis()
        ),
    );
    Ok(())
}

fn bearing(from: Vec3, to: Vec3) -> f64 {
    (to.z - from.z).atan2(to.x - from.x).to_degrees()
}

fn turn_between(before: f64, after: f64) -> f64 {
    let difference = (after - before).rem_euclid(360.0);
    difference.min(360.0 - difference)
}
