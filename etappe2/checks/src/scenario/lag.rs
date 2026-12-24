//! Who is to blame for a death: a server that lags, or a player with a bad connection?

use std::time::Duration;

use eyre::{Result, eyre};
use tokio::time::sleep;

use super::{slow_line, wait_until_saved};
use crate::{
    bot::Bot,
    ledger::Ledger,
    report::Report,
    stack::Stack,
    world::{PROXY_ADDRESS, Side},
};

const SETTLE: Duration = Duration::from_secs(1);
const TIMEOUT: Duration = Duration::from_secs(15);
const SLOW_TICKS_PER_SECOND: u32 = 6;
const NORMAL_TICKS_PER_SECOND: u32 = 20;
const LAG_BEFORE_DEATH: Duration = Duration::from_secs(6);
const FREEZE: Duration = Duration::from_millis(1500);
const RECOVERY: Duration = Duration::from_secs(8);
const PLAYER_DELAY: Duration = Duration::from_millis(750);
/// The level measures the ping of a player only every 15 seconds.
const PING_MEASURED: Duration = Duration::from_secs(20);

pub async fn run(stack: &Stack, report: &mut Report) -> Result<()> {
    let bot = Bot::joined("Serverlag", PROXY_ADDRESS).await?;
    sleep(SETTLE).await;
    let level = Side::A.level();

    stack.command(level, &format!("tick rate {SLOW_TICKS_PER_SECOND}"))?;
    sleep(LAG_BEFORE_DEATH).await;
    strike(stack, &bot)?;
    is_spared(stack, report, &bot, "steady lag").await?;
    stack.command(level, &format!("tick rate {NORMAL_TICKS_PER_SECOND}"))?;
    sleep(RECOVERY).await;

    stack.signal(level, "STOP")?;
    strike(stack, &bot)?;
    sleep(FREEZE).await;
    stack.signal(level, "CONT")?;
    is_spared(stack, report, &bot, "a single freeze").await?;
    sleep(RECOVERY).await;

    player_lag(stack, report).await
}

async fn is_spared(stack: &Stack, report: &mut Report, bot: &Bot, lag: &str) -> Result<()> {
    let figure = saved_figure(stack, bot).await?;
    let tokens = bot.tokens()?;
    let known = Ledger::read(&stack.database())?.deaths.len();
    wait_until_saved(stack, "the death", TIMEOUT, |ledger| {
        ledger.deaths.len() > known
    })
    .await?;
    sleep(SETTLE).await;
    let ledger = Ledger::read(&stack.database())?;
    let death = ledger.deaths.last();
    report.check(
        &format!("a death during {lag} of the server does not count"),
        death.is_some_and(|death| !death.is_counted),
        format!("{:?}", death.map(|death| death.report.ticks)),
    );
    let is_same = ledger
        .figure_of(&bot.uuid())
        .is_some_and(|saved| saved.id == figure);
    report.check(
        "the same figure stands up again with everything",
        is_same && bot.tokens()? == tokens && bot.health()? > 0.0,
        format!("health {}, {:?}", bot.health()?, bot.diary().chat.last()),
    );
    Ok(())
}

async fn player_lag(stack: &Stack, report: &mut Report) -> Result<()> {
    let address = slow_line::open(PROXY_ADDRESS, PLAYER_DELAY).await?;
    let bot = Bot::joined("Spielerlag", &address).await?;
    sleep(PING_MEASURED).await;
    let figure = saved_figure(stack, &bot).await?;
    strike(stack, &bot)?;
    wait_until_saved(stack, "the death", TIMEOUT, |ledger| {
        ledger.deaths.iter().any(|death| death.figure == figure)
    })
    .await?;
    let ledger = Ledger::read(&stack.database())?;
    let death = ledger.deaths.iter().find(|death| death.figure == figure);
    report.check(
        "a death with a bad connection counts",
        death.is_some_and(|death| death.is_counted),
        format!(
            "{:?}",
            death.map(|death| (&death.report.ticks, death.report.ping_ms))
        ),
    );
    Ok(())
}

fn strike(stack: &Stack, bot: &Bot) -> Result<()> {
    stack.command(Side::A.level(), &format!("damage {} 1000", bot.name))
}

async fn saved_figure(stack: &Stack, bot: &Bot) -> Result<i64> {
    let uuid = bot.uuid();
    wait_until_saved(stack, "the figure", TIMEOUT, |ledger| {
        ledger.figure_of(&uuid).is_some()
    })
    .await?;
    let ledger = Ledger::read(&stack.database())?;
    let figure = ledger.figure_of(&uuid);
    Ok(figure.ok_or_else(|| eyre!("not saved"))?.id)
}
