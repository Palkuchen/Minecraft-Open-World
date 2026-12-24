use std::time::Duration;

use eyre::Result;
use futures::future::join_all;
use tokio::time::{Instant, sleep};

use super::{ScenarioOptions, arena::Arena};
use crate::{
    bot::{BotGroup, Fighter, TestBot},
    metrics::ProcessSampler,
    report::Report,
    server::{TestServer, TickTimes},
};

const PORT: u16 = 25701;
const ARENA_HALF_SIZE: i32 = 30;
const SAMPLE_INTERVAL: Duration = Duration::from_secs(1);
const QUERY_TIMEOUT: Duration = Duration::from_secs(5);
const WARM_UP: Duration = Duration::from_secs(5);
const SURVIVAL_EFFECTS: [&str; 2] = ["minecraft:resistance", "minecraft:regeneration"];
const MIN_HITS_PER_BOT_AND_MINUTE: f64 = 20.0;
const MAX_MEAN_TICK_MS: f64 = 25.0;
const MAX_P99_TICK_MS: f64 = 50.0;

#[derive(Default)]
struct Samples {
    ticks: Vec<(f64, TickTimes)>,
    resident_mib: Vec<f64>,
    monsters: Vec<i32>,
    kills: usize,
    cpu_cores: f64,
}

pub async fn run(options: &ScenarioOptions) -> Result<Report> {
    let mut report = Report::new("load: fighting bots on one level");
    let mut server =
        TestServer::start(&options.pumpkin, &options.run_dir.join("server"), PORT).await?;
    let arena = Arena::build(&mut server, ARENA_HALF_SIZE).await?;

    let bots = join_bots(&mut server, &arena, options.bots).await?;
    refill_monsters(&mut server, &arena, 0, options.mobs)?;
    sleep(WARM_UP).await;

    let deadline = Instant::now() + Duration::from_secs(options.seconds);
    let fights = join_all(bots.iter().map(|bot| async move {
        let mut fighter = Fighter::new(bot);
        fighter.fight_until(deadline, |_| false).await?;
        Ok::<_, eyre::Report>(fighter.hits)
    }));
    let (hits, samples) = tokio::join!(
        fights,
        sample_until(&mut server, &arena, options.mobs, deadline)
    );
    let hits = hits.into_iter().sum::<Result<usize>>()?;
    let samples = samples?;
    summarize(&mut report, &bots, hits, &samples, options);
    server.stop().await?;
    Ok(report)
}

async fn join_bots(server: &mut TestServer, arena: &Arena, count: usize) -> Result<Vec<TestBot>> {
    let mut group = BotGroup::default();
    let mut bots = Vec::with_capacity(count);
    for index in 0..count {
        let bot = group
            .join(&format!("Load{index}"), server.address())
            .await?;
        let point = arena.point(index, count);
        server.command(&format!(
            "tp {} {} {} {}",
            bot.name, point.x, point.y, point.z
        ))?;
        server.command(&format!("give {} minecraft:iron_sword", bot.name))?;
        for effect in SURVIVAL_EFFECTS {
            server.command(&format!(
                "effect give {} {effect} infinite 4 true",
                bot.name
            ))?;
        }
        bots.push(bot);
    }
    Ok(bots)
}

async fn sample_until(
    server: &mut TestServer,
    arena: &Arena,
    target_monsters: usize,
    deadline: Instant,
) -> Result<Samples> {
    let sampler = ProcessSampler::start(server.pid())?;
    let mut samples = Samples::default();
    while Instant::now() < deadline {
        sleep(SAMPLE_INTERVAL).await;
        let mean = server.query("tps", QUERY_TIMEOUT, parse_mean_tick).await?;
        let percentiles = server
            .query("tick query", QUERY_TIMEOUT, TickTimes::parse)
            .await?;
        samples.ticks.push((mean, percentiles));

        let alive = server
            .query(
                "execute if entity @e[type=minecraft:husk]",
                QUERY_TIMEOUT,
                parse_count,
            )
            .await?;
        samples.monsters.push(alive);
        samples.kills += target_monsters.saturating_sub(alive as usize);
        refill_monsters(server, arena, alive as usize, target_monsters)?;

        let usage = sampler.sample()?;
        samples.resident_mib.push(usage.resident_mib);
        samples.cpu_cores = usage.cpu_cores;
    }
    Ok(samples)
}

fn refill_monsters(
    server: &mut TestServer,
    arena: &Arena,
    alive: usize,
    target: usize,
) -> Result<()> {
    for index in alive..target {
        let point = arena.point(index, target);
        server.command(&format!(
            "summon minecraft:husk {:.1} {} {:.1}",
            point.x, point.y, point.z
        ))?;
    }
    Ok(())
}

fn summarize(
    report: &mut Report,
    bots: &[TestBot],
    hits: usize,
    samples: &Samples,
    options: &ScenarioOptions,
) {
    let lost: Vec<_> = bots
        .iter()
        .filter_map(|bot| {
            bot.counts()
                .disconnected
                .map(|reason| format!("{} {reason}", bot.name))
        })
        .collect();
    let deaths: usize = bots.iter().map(|bot| bot.counts().deaths).sum();
    let hits_per_minute = hits as f64 / bots.len() as f64 / (options.seconds as f64 / 60.0);
    let count = samples.ticks.len().max(1) as f64;
    let mean = samples.ticks.iter().map(|(mean, _)| mean).sum::<f64>() / count;
    let p50 = samples
        .ticks
        .iter()
        .map(|(_, times)| times.p50)
        .sum::<f64>()
        / count;
    let p95 = samples
        .ticks
        .iter()
        .map(|(_, times)| times.p95)
        .fold(0.0, f64::max);
    let p99 = samples
        .ticks
        .iter()
        .map(|(_, times)| times.p99)
        .fold(0.0, f64::max);

    report.check(
        "connections",
        lost.is_empty(),
        format!(
            "{} of {} bots stayed {lost:?}",
            bots.len() - lost.len(),
            bots.len()
        ),
    );
    report.check(
        "fighting",
        hits_per_minute >= MIN_HITS_PER_BOT_AND_MINUTE,
        format!(
            "{hits_per_minute:.0} attacks per bot and minute, {} kills, {deaths} deaths",
            samples.kills
        ),
    );
    report.check(
        "mean tick",
        mean <= MAX_MEAN_TICK_MS,
        format!("{mean:.2} ms, limit {MAX_MEAN_TICK_MS} ms"),
    );
    report.check(
        "worst p99 tick",
        p99 <= MAX_P99_TICK_MS,
        format!("{p99:.2} ms, limit {MAX_P99_TICK_MS} ms"),
    );
    report.measure(
        "tick p50 (mean), p95 (worst)",
        format!("{p50:.2} ms, {p95:.2} ms"),
    );
    report.measure(
        "server CPU",
        format!("{:.2} cores on average", samples.cpu_cores),
    );
    report.measure(
        "server RAM",
        format!(
            "{:.0} MiB at first sample, {:.0} MiB at end, {:.0} MiB peak",
            samples.resident_mib.first().unwrap_or(&0.0),
            samples.resident_mib.last().unwrap_or(&0.0),
            samples.resident_mib.iter().copied().fold(0.0, f64::max)
        ),
    );
    let monsters = samples.monsters.iter().sum::<i32>() as f64 / count;
    report.measure(
        "monsters alive on average",
        format!("{monsters:.0}, target {}", options.mobs),
    );
    report.measure(
        "duration",
        format!(
            "{} s, bots on the same machine as the server",
            options.seconds
        ),
    );
}

fn parse_mean_tick(line: &str) -> Option<f64> {
    let (_, rest) = line.split_once("MSPT: ")?;
    rest.split_once("ms")?.0.parse().ok()
}

fn parse_count(line: &str) -> Option<i32> {
    if line.contains("Test failed") {
        return Some(0);
    }
    let (_, count) = line.split_once("Test passed. Count: ")?;
    count.trim().parse().ok()
}
