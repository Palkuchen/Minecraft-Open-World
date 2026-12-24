use std::time::Duration;

use azalea::Vec3;
use eyre::{Result, eyre};
use futures::future::join_all;
use tokio::{
    runtime::Builder,
    task::{LocalSet, spawn_blocking},
    time::{Instant, sleep},
};

use super::{
    ScenarioOptions,
    battlefield::Battlefield,
    portal::MAX_SWITCH,
    shift_plan::{LevelSide, ShiftPlan},
};
use crate::{
    bot::{BotGroup, Fighter, TestBot},
    report::Report,
};

const ARENA_RADIUS: f32 = 15.0;
const JOIN_INTERVAL: Duration = Duration::from_millis(500);
const MAX_STRAY: f64 = 60.0;
const WALK_TIMEOUT: Duration = Duration::from_secs(60);
const PATH_STOP_TIME: Duration = Duration::from_millis(500);
const RETRY_PAUSE: Duration = Duration::from_secs(1);
const SETTLE_TIME: Duration = Duration::from_secs(1);
const MIN_HITS_PER_BOT_AND_MINUTE: f64 = 20.0;
const SECONDS_PER_MINUTE: f64 = 60.0;

struct Raider {
    bot: TestBot,
    plan: ShiftPlan,
    field: Battlefield,
    outcome: Outcome,
}

#[derive(Default)]
struct Outcome {
    hits: usize,
    deaths: usize,
    lost: bool,
    switches: Vec<Duration>,
    problems: Vec<String>,
}

/** Bots fight on both levels and swap through the portal. Servers and monsters are run by host/measure.py. */
pub async fn run(options: &ScenarioOptions) -> Result<Report> {
    let mut report = Report::new("raid: fighting bots on two levels");
    let field = Battlefield::load(options.arena.as_deref())?;
    let started = Instant::now();
    let threads: Vec<_> = (0..options.bots)
        .map(|index| {
            let name = format!("{}{index}", options.name);
            let address = options.address.clone();
            let field = field.clone();
            let plan = ShiftPlan::new(index, options.bots, Duration::from_secs(options.swap_seconds));
            let duration = Duration::from_secs(options.seconds);
            spawn_blocking(move || {
                let join_delay = JOIN_INTERVAL * index as u32;
                raid_alone(&name, &address, plan, field, join_delay, started, duration)
            })
        })
        .collect();
    let outcomes = join_all(threads)
        .await
        .into_iter()
        .map(|outcome| outcome?)
        .collect::<Result<Vec<_>>>()?;
    summarize(
        &mut report,
        &outcomes,
        Duration::from_secs(options.seconds),
    );
    Ok(report)
}

/** One thread per bot: on a shared one they fall behind, and the server kicks them for floating. */
fn raid_alone(
    name: &str,
    address: &str,
    plan: ShiftPlan,
    field: Battlefield,
    join_delay: Duration,
    started: Instant,
    duration: Duration,
) -> Result<Outcome> {
    let runtime = Builder::new_current_thread().enable_all().build()?;
    LocalSet::new().block_on(&runtime, async {
        sleep(join_delay).await;
        let bot = BotGroup::default().join(name, address).await?;
        Ok(Raider::new(bot, plan, field).play(started, duration).await)
    })
}

impl Raider {
    fn new(bot: TestBot, plan: ShiftPlan, field: Battlefield) -> Self {
        Self {
            bot,
            plan,
            field,
            outcome: Outcome::default(),
        }
    }

    async fn play(mut self, started: Instant, duration: Duration) -> Outcome {
        while started.elapsed() < duration && self.bot.counts().disconnected.is_none() {
            // Azalea would otherwise apply the end of the last walk to the next one.
            sleep(PATH_STOP_TIME).await;
            let step = if self.plan.side_at(started.elapsed()) == self.side() {
                let until = self.plan.next_swap(started.elapsed()).min(duration);
                self.fight(started + until).await
            } else {
                self.switch().await
            };
            if let Err(error) = step {
                self.note(started, format!("{error}"));
                sleep(RETRY_PAUSE).await;
            }
        }
        let counts = self.bot.counts();
        self.outcome.deaths = counts.deaths;
        if let Some(reason) = counts.disconnected {
            self.outcome.lost = true;
            self.note(started, reason);
        }
        self.outcome
    }

    /** Every bot enters on level A, and each further arrival is the other level. */
    fn side(&self) -> LevelSide {
        if self.bot.counts().arrivals % 2 == 1 {
            LevelSide::A
        } else {
            LevelSide::B
        }
    }

    async fn fight(&mut self, deadline: Instant) -> Result<()> {
        self.bot
            .walk_to(self.field.center(), ARENA_RADIUS, WALK_TIMEOUT)
            .await?;
        let mut fighter = Fighter::new(&self.bot);
        // A chase can lead through the portal by accident, or too far away to be back in time.
        let arrivals = self.bot.counts().arrivals;
        let center = self.field.center();
        fighter
            .fight_until(deadline, |bot| {
                bot.counts().arrivals > arrivals || has_strayed(bot, center)
            })
            .await?;
        self.outcome.hits += fighter.hits;
        Ok(())
    }

    async fn switch(&mut self) -> Result<()> {
        let portal = match self.side() {
            LevelSide::A => self.field.portal_a(),
            LevelSide::B => self.field.portal_b(),
        };
        let before = self.bot.counts();
        self.bot.start_walk_onto(portal);
        self.bot
            .wait_for("other level", WALK_TIMEOUT, |bot| {
                bot.counts().arrivals > before.arrivals
            })
            .await?;
        let after = self.bot.counts();
        let left = after
            .last_reconfiguration
            .ok_or_else(|| eyre!("the server never started a reconfiguration"))?;
        let arrived = after
            .last_arrival
            .ok_or_else(|| eyre!("arrival has no time"))?;
        self.outcome.switches.push(arrived.saturating_duration_since(left));
        sleep(SETTLE_TIME).await;
        Ok(())
    }

    fn note(&mut self, started: Instant, problem: String) {
        let line = format!(
            "{} at {:.0} s: {problem}",
            self.bot.name,
            started.elapsed().as_secs_f64()
        );
        println!("{line}");
        self.outcome.problems.push(line);
    }
}

fn has_strayed(bot: &TestBot, center: Vec3) -> bool {
    bot.position()
        .is_ok_and(|position| position.distance_to(center) > MAX_STRAY)
}

fn summarize(report: &mut Report, outcomes: &[Outcome], duration: Duration) {
    let lost = outcomes.iter().filter(|outcome| outcome.lost).count();
    let deaths: usize = outcomes.iter().map(|outcome| outcome.deaths).sum();
    let hits: usize = outcomes.iter().map(|outcome| outcome.hits).sum();
    let problems: Vec<_> = outcomes
        .iter()
        .flat_map(|outcome| &outcome.problems)
        .collect();
    let mut switches: Vec<_> = outcomes
        .iter()
        .flat_map(|outcome| outcome.switches.iter().copied())
        .collect();
    switches.sort();
    let minutes = duration.as_secs_f64() / SECONDS_PER_MINUTE;
    let hits_per_minute = hits as f64 / outcomes.len().max(1) as f64 / minutes;

    report.check(
        "connections",
        lost == 0,
        format!("{} of {} bots stayed", outcomes.len() - lost, outcomes.len()),
    );
    report.check(
        "fighting",
        hits_per_minute >= MIN_HITS_PER_BOT_AND_MINUTE,
        format!("{hits_per_minute:.0} attacks per bot and minute, {deaths} deaths"),
    );
    let slow = switches.iter().filter(|time| **time > MAX_SWITCH).count();
    report.check(
        "switches",
        !switches.is_empty() && slow == 0,
        format!("{} switches, {slow} slower than {MAX_SWITCH:?}", switches.len()),
    );
    report.check(
        "no problems",
        problems.is_empty(),
        format!("{} {problems:?}", problems.len()),
    );
    if let (Some(median), Some(slowest)) = (switches.get(switches.len() / 2), switches.last()) {
        report.measure("switch duration", format!("median {median:?}, slowest {slowest:?}"));
    }
}
