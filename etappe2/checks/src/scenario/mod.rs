mod chaos;
mod lag;
mod life;
mod linger;
mod slow_line;
mod social;

use std::time::Duration;

use eyre::{Result, bail};
use tokio::time::{Instant, sleep};

use crate::{ledger::Ledger, report::Report, stack::Stack};

const POLL_INTERVAL: Duration = Duration::from_millis(20);

pub async fn run(name: &str, rounds: usize, stack: &Stack, report: &mut Report) -> Result<()> {
    match name {
        "life" => life::run(stack, report).await,
        "linger" => linger::run(stack, report).await,
        "lag" => lag::run(stack, report).await,
        "social" => social::run(stack, report).await,
        "chaos" => chaos::run(rounds, stack, report).await,
        _ => bail!("unknown scenario {name}"),
    }
}

/// Reads the database until it looks as expected. Returns how long that took.
async fn wait_until_saved(
    stack: &Stack,
    what: &str,
    timeout: Duration,
    is_expected: impl Fn(&Ledger) -> bool,
) -> Result<Duration> {
    let started = Instant::now();
    while !is_expected(&Ledger::read(&stack.database())?) {
        if started.elapsed() > timeout {
            bail!("waited {timeout:?} until this was saved: {what}");
        }
        sleep(POLL_INTERVAL).await;
    }
    Ok(started.elapsed())
}
