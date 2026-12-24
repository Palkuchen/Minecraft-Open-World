//! Plays on the real servers and checks the rules of etappe 2. See `etappe2/README.md`.

mod bot;
mod ledger;
mod report;
mod scenario;
mod stack;
mod world;

use std::{env, process};

use eyre::{Result, bail};
use tokio::task::LocalSet;

use crate::{report::Report, stack::Stack};

const USAGE: &str = "usage: etappe2-checks life|linger|lag|social|chaos [ROUNDS] [SEED]";
const DEFAULT_ROUNDS: usize = 50;

#[tokio::main]
async fn main() -> Result<()> {
    let mut arguments = env::args().skip(1);
    let Some(name) = arguments.next() else {
        bail!(USAGE);
    };
    let rounds = arguments.next().map(|text| text.parse()).transpose()?;
    let seed = arguments.next().map(|text| text.parse()).transpose()?;
    fastrand::seed(seed.unwrap_or_else(|| fastrand::u64(..)));
    println!("{name} with seed {}", fastrand::get_seed());

    let stack = Stack::fresh()?;
    let mut report = Report::default();
    let result = LocalSet::new()
        .run_until(scenario::run(
            &name,
            rounds.unwrap_or(DEFAULT_ROUNDS),
            &stack,
            &mut report,
        ))
        .await;
    stack.end()?;
    if let Err(error) = result {
        report.check("the scenario ran to its end", false, format!("{error:?}"));
    }
    // Azalea 0.17.0 sometimes hangs while it shuts a bot down, so the process ends here.
    process::exit(i32::from(!report.finish()));
}
