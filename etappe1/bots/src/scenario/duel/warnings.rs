use std::time::Duration;

use azalea::Vec3;
use eyre::Result;
use tokio::time::{Instant, sleep};

use super::{
    foe::Foe,
    stage::{CENTER, Stage},
};
use crate::{
    bot::{Mark, TestBot},
    report::Report,
};

const WATCH_TIME: Duration = Duration::from_secs(40);
const LOOK_INTERVAL: Duration = Duration::from_millis(5);
const HEAL_INTERVAL: Duration = Duration::from_secs(3);
const MIN_WARNING: Duration = Duration::from_millis(800);
const MIN_HITS: usize = 5;

/** A bot that just stands there. How long did it see the mark before each hit? */
pub async fn check(stage: &mut Stage, bot: &TestBot, foe: Foe, report: &mut Report) -> Result<()> {
    stage.prepare(bot, CENTER).await?;
    stage.summon(foe, CENTER + Vec3::new(6.0, 0.0, 0.0))?;
    let mut warnings: Vec<Option<Duration>> = Vec::new();
    let mut marked_since = None;
    let mut last_mark = None;
    let mut health = bot.health()?;
    let started = Instant::now();
    let mut next_heal = started;
    while started.elapsed() < WATCH_TIME {
        let now = Instant::now();
        let marks = Mark::seen_by(bot)?;
        if marks.is_empty() {
            marked_since = None;
        } else {
            last_mark = Some(*marked_since.get_or_insert(now));
        }
        let left = bot.health()?;
        if left < health {
            warnings.push(last_mark.take().map(|since| now - since));
        }
        health = left;
        if now >= next_heal {
            stage.heal(bot)?;
            stage.move_to(bot, CENTER)?;
            next_heal = now + HEAL_INTERVAL;
        }
        sleep(LOOK_INTERVAL).await;
    }
    let unannounced = warnings.iter().filter(|warning| warning.is_none()).count();
    let shortest = warnings.iter().flatten().min().copied().unwrap_or_default();
    report.check(
        &format!(
            "every hit of {} was announced early enough, 100 ms ping",
            foe.name
        ),
        warnings.len() >= MIN_HITS && unannounced == 0 && shortest >= MIN_WARNING,
        format!(
            "{} hits, {unannounced} without warning, shortest {} ms, at least {} ms",
            warnings.len(),
            shortest.as_millis(),
            MIN_WARNING.as_millis()
        ),
    );
    Ok(())
}
