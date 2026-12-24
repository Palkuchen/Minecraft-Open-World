//! A connection breaks during a fight.

use std::time::Duration;

use eyre::{Result, eyre};
use figures::custody::Custody;
use tokio::time::{Instant, sleep};

use super::wait_until_saved;
use crate::{
    bot::Bot,
    ledger::Ledger,
    report::Report,
    stack::Stack,
    world::{PROXY_ADDRESS, Side},
};

const SETTLE: Duration = Duration::from_secs(1);
const SCRATCH: &str = "1";
const EXPECTED: Duration = Duration::from_secs(10);
/// One tick to notice the lost connection and up to three until a watcher sees the change.
const TOLERANCE: Duration = Duration::from_millis(300);
const TIMEOUT: Duration = Duration::from_secs(20);
const POLL_INTERVAL: Duration = Duration::from_millis(5);

pub async fn run(stack: &Stack, report: &mut Report) -> Result<()> {
    let watcher = Bot::joined("Zeuge", PROXY_ADDRESS).await?;
    stays_as_long_as_set(stack, report, &watcher).await?;
    comes_back_in_time(stack, report, &watcher).await?;
    dies_while_absent(stack, report, &watcher).await
}

async fn stays_as_long_as_set(stack: &Stack, report: &mut Report, watcher: &Bot) -> Result<()> {
    let mut bot = in_combat(stack, "Abbruch").await?;
    let tokens = bot.tokens()?;
    let started = drop_connection(&mut bot, watcher).await?;
    let uuid = bot.uuid();
    let is_resting = |ledger: &Ledger| {
        let figure = ledger.figure_of(&uuid);
        figure.is_some_and(|figure| matches!(figure.custody, Custody::Resting { .. }))
    };
    let was_resting = is_resting(&Ledger::read(&stack.database())?);
    until(watcher, false).await?;
    let stayed = started.elapsed();
    wait_until_saved(stack, "the figure rests", TIMEOUT, is_resting).await?;
    report.check(
        "the figure stays exactly as long as set after a disconnect in combat",
        !was_resting && stayed.abs_diff(EXPECTED) <= TOLERANCE,
        format!("{stayed:?}, expected {EXPECTED:?}"),
    );
    bot.join().await?;
    sleep(SETTLE).await;
    report.check(
        "it comes back with everything",
        bot.tokens()? == tokens,
        format!("{:?}", bot.tokens()?),
    );
    bot.leave().await;
    Ok(())
}

async fn comes_back_in_time(stack: &Stack, report: &mut Report, watcher: &Bot) -> Result<()> {
    let mut bot = in_combat(stack, "Rueckkehr").await?;
    let tokens = bot.tokens()?;
    drop_connection(&mut bot, watcher).await?;
    bot.join().await?;
    sleep(SETTLE).await;
    report.check(
        "a player that returns in time takes its own place again",
        bot.tokens()? == tokens && !watcher.sees_stand_in(),
        format!("health {}", bot.health()?),
    );
    bot.leave().await;
    until(watcher, true).await?;
    until(watcher, false).await
}

async fn dies_while_absent(stack: &Stack, report: &mut Report, watcher: &Bot) -> Result<()> {
    let mut bot = in_combat(stack, "Abwesend").await?;
    let uuid = bot.uuid();
    let ledger = Ledger::read(&stack.database())?;
    let figure = ledger
        .figure_of(&uuid)
        .ok_or_else(|| eyre!("not saved"))?
        .id;
    let ground = ledger.ground.len();
    drop_connection(&mut bot, watcher).await?;
    stack.command(
        Side::A.level(),
        "damage @e[type=minecraft:mannequin,limit=1] 1000 minecraft:mob_attack",
    )?;
    wait_until_saved(stack, "the death", TIMEOUT, |ledger| {
        ledger.deaths.iter().any(|death| death.figure == figure)
    })
    .await?;
    let ledger = Ledger::read(&stack.database())?;
    let death = ledger.deaths.iter().find(|death| death.figure == figure);
    report.check(
        "a figure can die while its player is absent, and the log says so",
        death.is_some_and(|death| death.is_counted && death.report.disconnected),
        format!("{:?}", death.map(|death| &death.report)),
    );
    let problems = ledger.audit();
    report.check(
        "its stand-in drops nothing",
        problems.is_empty() && ledger.ground.len() == ground,
        problems.join("; "),
    );
    bot.join().await?;
    sleep(SETTLE).await;
    let is_own = |name: &String| name.contains(&format!(" {figure}-"));
    report.check(
        "the player begins again",
        !bot.tokens()?.iter().any(is_own) && !bot.tokens()?.is_empty(),
        format!("{:?}", bot.tokens()?),
    );
    Ok(())
}

async fn in_combat(stack: &Stack, name: &str) -> Result<Bot> {
    let bot = Bot::joined(name, PROXY_ADDRESS).await?;
    sleep(SETTLE).await;
    stack.command(Side::A.level(), &format!("damage {name} {SCRATCH}"))?;
    sleep(SETTLE).await;
    Ok(bot)
}

/// Returns when the stand-in appeared.
async fn drop_connection(bot: &mut Bot, watcher: &Bot) -> Result<Instant> {
    let (_, seen) = tokio::join!(bot.leave(), async {
        until(watcher, true).await?;
        Ok(Instant::now())
    });
    seen
}

async fn until(watcher: &Bot, is_visible: bool) -> Result<()> {
    let deadline = Instant::now() + TIMEOUT;
    while watcher.sees_stand_in() != is_visible {
        if Instant::now() > deadline {
            return Err(eyre!("stand-in visible is not {is_visible}"));
        }
        sleep(POLL_INTERVAL).await;
    }
    Ok(())
}
