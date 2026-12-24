//! Kills servers at random moments while bots fight, hand over items and walk through the gate.

use std::{collections::BTreeSet, time::Duration};

use eyre::{Result, eyre};
use figures::custody::Custody;
use futures::future::{join_all, try_join_all};
use tokio::time::{Instant, sleep};

use crate::{
    bot::Bot,
    ledger::Ledger,
    report::Report,
    stack::Stack,
    world::{FIRST_TOKEN_SLOT, PROXY_ADDRESS, Side, TOKENS_IN_KIT},
};

const BOTS: usize = 6;
const MONSTERS: usize = 3;
const SETTLE: Duration = Duration::from_secs(1);
const JOIN_TIMEOUT: Duration = Duration::from_secs(40);
const SHORTEST_ROUND_MS: u64 = 1500;
const LONGEST_ROUND_MS: u64 = 9000;
const FULL_SAVE: Duration = Duration::from_secs(12);

/// What is killed in a round. A keeper that dies alone leaves the levels running.
const TARGETS: [&[&str]; 5] = [
    &["level-a"],
    &["level-b"],
    &["keeper"],
    &["level-a", "level-b"],
    &["keeper", "level-a", "level-b"],
];

#[derive(Default)]
struct Totals {
    kills: usize,
    in_combat: usize,
    handing_over: usize,
    in_gate: usize,
    lost_or_doubled: usize,
    wrong_deaths: usize,
    not_restored: usize,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Doing {
    Fighting,
    HandingOver,
    Switching,
}

pub async fn run(rounds: usize, stack: &Stack, report: &mut Report) -> Result<()> {
    let mut bots: Vec<Bot> = (0..BOTS)
        .map(|index| Bot::new(&format!("Chaos{index}"), PROXY_ADDRESS))
        .collect();
    let mut totals = Totals::default();
    try_join_all(bots.iter_mut().map(|bot| bot.join_within(JOIN_TIMEOUT))).await?;
    sleep(SETTLE).await;
    for round in 1..=rounds {
        play_round(round, stack, &mut bots, &mut totals).await?;
    }
    finish(stack, report, &bots, &totals).await
}

async fn play_round(
    round: usize,
    stack: &Stack,
    bots: &mut [Bot],
    totals: &mut Totals,
) -> Result<()> {
    let targets = TARGETS[round % TARGETS.len()];
    for side in Side::BOTH {
        summon_monsters(stack, side)?;
    }
    let length = Duration::from_millis(fastrand::u64(SHORTEST_ROUND_MS..LONGEST_ROUND_MS));
    let deadline = Instant::now() + length;
    let doing = join_all(bots.iter().map(|bot| act_until(bot, deadline))).await;
    for target in targets {
        stack.signal(target, "KILL")?;
    }
    for target in targets {
        stack.service("kill", target)?;
    }
    let saved = Ledger::read(&stack.database())?;
    for target in targets {
        stack.service("start", target)?;
    }
    let mut problems = saved.audit();
    totals.lost_or_doubled += problems.len();
    totals.kills += 1;
    totals.in_combat += usize::from(doing.contains(&Doing::Fighting));
    totals.handing_over += usize::from(doing.contains(&Doing::HandingOver));
    totals.in_gate += usize::from(doing.contains(&Doing::Switching));

    bring_back(bots).await?;
    let (deaths, restored) = compare(stack, &saved, bots, targets)?;
    totals.wrong_deaths += deaths.len();
    totals.not_restored += restored.len();
    problems.extend(deaths);
    problems.extend(restored);
    println!(
        "round {round}: {targets:?} after {length:?}, {} unique items, {} deaths so far{}{}",
        saved.tokens_expected(),
        saved.deaths.len(),
        if problems.is_empty() {
            ""
        } else {
            ", PROBLEMS: "
        },
        problems.join("; ")
    );
    Ok(())
}

fn summon_monsters(stack: &Stack, side: Side) -> Result<()> {
    let level = side.level();
    stack.command(level, "kill @e[type=minecraft:husk]")?;
    for index in 0..MONSTERS {
        let x = 3 + 2 * index;
        stack.command(level, &format!("summon minecraft:husk {x} 64 0"))?;
    }
    Ok(())
}

/// Returns what the bot was doing when the time was up.
async fn act_until(bot: &Bot, deadline: Instant) -> Doing {
    let mut doing = Doing::Fighting;
    while Instant::now() < deadline && bot.is_online() {
        doing = match fastrand::u8(..10) {
            0..4 => Doing::Fighting,
            4..8 => Doing::HandingOver,
            _ => Doing::Switching,
        };
        let rest = deadline.saturating_duration_since(Instant::now());
        // Something can always fail here, because the level may be gone at any moment.
        let _ = tokio::time::timeout(rest, act(bot, doing)).await;
    }
    doing
}

async fn act(bot: &Bot, doing: Doing) -> Result<()> {
    match doing {
        Doing::Fighting => {
            bot.fight(Duration::from_millis(fastrand::u64(500..2500)))
                .await;
        }
        Doing::HandingOver => {
            bot.throw(FIRST_TOKEN_SLOT + fastrand::u8(..TOKENS_IN_KIT))
                .await?;
            sleep(Duration::from_millis(fastrand::u64(50..600))).await;
            if let Some(item) = bot.nearest_item()? {
                bot.walk_near(item)?;
            }
            sleep(Duration::from_millis(fastrand::u64(200..1500))).await;
        }
        Doing::Switching => {
            let side = if bot.position()?.z > 0.0 {
                Side::A
            } else {
                Side::B
            };
            bot.switch_from(side).await?;
        }
    }
    Ok(())
}

async fn bring_back(bots: &mut [Bot]) -> Result<()> {
    try_join_all(bots.iter_mut().map(|bot| bot.join_within(JOIN_TIMEOUT))).await?;
    sleep(SETTLE).await;
    Ok(())
}

/// Compares the saved state at the moment of the crash with what the players see afterwards.
fn compare(
    stack: &Stack,
    saved: &Ledger,
    bots: &[Bot],
    targets: &[&str],
) -> Result<(Vec<String>, Vec<String>)> {
    let now = Ledger::read(&stack.database())?;
    let mut deaths = Vec::new();
    let mut restored = Vec::new();
    for bot in bots {
        let Some(before) = saved.figure_of(&bot.uuid()) else {
            continue;
        };
        let after = now.figure_of(&bot.uuid());
        let level = match &before.custody {
            Custody::Online { level } | Custody::Resting { level } => level.as_str(),
            Custody::Travelling { .. } => "",
        };
        let was_hit = targets.contains(&level);
        if after.is_none_or(|after| after.id != before.id) && was_hit {
            deaths.push(format!("figure {} is gone", before.id));
        } else if was_hit {
            restored.extend(differences(
                bot,
                &before.tokens(),
                &saved.tokens_on_ground(level),
            )?);
        }
    }
    Ok((deaths, restored))
}

/// A figure may already have picked up something that lay next to it.
fn differences(
    bot: &Bot,
    saved: &BTreeSet<String>,
    on_ground: &BTreeSet<String>,
) -> Result<Option<String>> {
    let carried = bot.tokens()?;
    let missing: Vec<_> = saved.difference(&carried).collect();
    let surplus = carried.difference(saved);
    let unexplained: Vec<_> = surplus.filter(|name| !on_ground.contains(*name)).collect();
    let has_changed = !missing.is_empty() || !unexplained.is_empty();
    Ok(has_changed.then(|| format!("{} lacks {missing:?}, gained {unexplained:?}", bot.name)))
}

async fn finish(stack: &Stack, report: &mut Report, bots: &[Bot], totals: &Totals) -> Result<()> {
    for side in Side::BOTH {
        stack.command(side.level(), "kill @e[type=minecraft:husk]")?;
    }
    sleep(FULL_SAVE).await;
    let ledger = Ledger::read(&stack.database())?;
    let mut problems = ledger.audit();
    for bot in bots {
        let figure = ledger.figure_of(&bot.uuid());
        let figure = figure.ok_or_else(|| eyre!("{} has no figure", bot.name))?;
        if bot.tokens()? != figure.tokens() {
            problems.push(format!("{} carries other items than saved", bot.name));
        }
        if let Custody::Online { level } = &figure.custody
            && bot.tokens_on_ground()? != ledger.tokens_on_ground(level)
        {
            problems.push(format!("{} sees other items on the ground", bot.name));
        }
    }
    report.note(
        "kills",
        format!(
            "{} in total, with at least one bot in combat {}, handing over {}, at the gate {}",
            totals.kills, totals.in_combat, totals.handing_over, totals.in_gate
        ),
    );
    report.note(
        "in play",
        format!(
            "{} unique items, {} on the ground, {} carried by another figure than at first, {} deaths in fights",
            ledger.tokens_expected(),
            ledger.ground.len(),
            ledger.tokens_handed_over(),
            ledger
                .deaths
                .iter()
                .filter(|death| death.is_counted)
                .count()
        ),
    );
    report.check(
        "no unique item was missing or double at any crash",
        totals.lost_or_doubled == 0,
        format!("{} problems", totals.lost_or_doubled),
    );
    report.check(
        "no figure died from a crash",
        totals.wrong_deaths == 0,
        format!("{} figures", totals.wrong_deaths),
    );
    report.check(
        "every player got back exactly what was saved",
        totals.not_restored == 0,
        format!("{} differences", totals.not_restored),
    );
    report.check(
        "at the end the game and the database agree",
        problems.is_empty(),
        problems.join("; "),
    );
    Ok(())
}
