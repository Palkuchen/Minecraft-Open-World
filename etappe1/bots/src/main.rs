mod bot;
mod metrics;
mod report;
mod scenario;
mod server;

use std::{env, path::PathBuf, process::ExitCode};

use eyre::{Result, bail};
use tokio::task::LocalSet;

use crate::{report::Report, scenario::ScenarioOptions};

const USAGE: &str = "usage: etappe1-bots <combat|portal|load|raid|place|enemy|enemy-stage|duel|foes|weapons|boss|room|remains|access|journey|guests> [--pumpkin PATH] [--plugin PATH] [--combat-plugin PATH] [--run-dir PATH] [--runtime PATH] \
[--address HOST:PORT] [--name NAME] [--bots N] [--group N] [--mobs N] [--seconds N] [--rounds N] [--swap-seconds N] [--arena FILE]";

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(report) if report.passed() => ExitCode::SUCCESS,
        Ok(_) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("error: {error:?}");
            ExitCode::from(2)
        }
    }
}

async fn run() -> Result<Report> {
    let mut args = env::args().skip(1);
    let Some(name) = args.next() else {
        bail!(USAGE);
    };
    let options = parse_options(args)?;
    let report = LocalSet::new()
        .run_until(scenario::run(&name, &options))
        .await?;
    report.save(&options.run_dir)?;
    println!("{report}");
    Ok(report)
}

fn parse_options(mut args: impl Iterator<Item = String>) -> Result<ScenarioOptions> {
    let mut options = ScenarioOptions::default();
    while let Some(flag) = args.next() {
        let Some(value) = args.next() else {
            bail!("{flag} needs a value\n{USAGE}");
        };
        match flag.as_str() {
            "--pumpkin" => options.pumpkin = PathBuf::from(value),
            "--plugin" => options.plugin = PathBuf::from(value),
            "--combat-plugin" => options.combat_plugin = PathBuf::from(value),
            "--run-dir" => options.run_dir = PathBuf::from(value),
            "--runtime" => options.runtime = PathBuf::from(value),
            "--address" => options.address = value,
            "--name" => options.name = value,
            "--bots" => options.bots = value.parse()?,
            "--group" => options.group = Some(value.parse()?),
            "--mobs" => options.mobs = value.parse()?,
            "--seconds" => options.seconds = value.parse()?,
            "--swap-seconds" => options.swap_seconds = value.parse()?,
            "--arena" => options.arena = Some(PathBuf::from(value)),
            "--rounds" => options.rounds = value.parse()?,
            _ => bail!("unknown option {flag}\n{USAGE}"),
        }
    }
    Ok(options)
}
