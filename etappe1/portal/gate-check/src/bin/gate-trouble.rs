//! Runs one trouble scenario: `drops`, `closed`, `vanish` or `visit`.
//! Arguments: scenario, figure name, and for the last two a number of ticks.

use std::{env, process, sync::Arc};

use azalea::prelude::*;
use gate_check::{
    client::FreshLevelPlugin, closed_gate::ClosedGate, drops::Drops, vanish::Vanish, visit::Visit,
};
use parking_lot::Mutex;

const ADDRESS: &str = "127.0.0.1:25565";

enum Scenario {
    Drops(Drops),
    Closed(ClosedGate),
    Vanish(Vanish),
    Visit(Visit),
}

impl Scenario {
    fn parse(name: &str, ticks: u32) -> eyre::Result<Self> {
        match name {
            "drops" => Ok(Self::Drops(Drops::default())),
            "closed" => Ok(Self::Closed(ClosedGate::default())),
            "vanish" => Ok(Self::Vanish(Vanish::new(ticks))),
            "visit" => Ok(Self::Visit(Visit::new(ticks))),
            _ => Err(eyre::eyre!(
                "unknown scenario {name:?}, use drops, closed, vanish or visit"
            )),
        }
    }

    fn tick(&mut self, bot: &Client) -> eyre::Result<()> {
        match self {
            Self::Drops(drops) => drops.tick(bot),
            Self::Closed(closed) => closed.tick(bot),
            Self::Vanish(vanish) => vanish.tick(bot),
            Self::Visit(visit) => visit.tick(bot),
        }
    }

    fn report(&mut self, problem: String) {
        match self {
            Self::Drops(drops) => drops.report(problem),
            Self::Closed(closed) => closed.report(problem),
            Self::Vanish(vanish) => vanish.report(problem),
            Self::Visit(visit) => visit.report(problem),
        }
    }

    const fn finish(&mut self) {
        match self {
            Self::Drops(drops) => drops.is_finished = true,
            Self::Closed(closed) => closed.is_finished = true,
            Self::Vanish(vanish) => vanish.is_finished = true,
            Self::Visit(visit) => visit.is_finished = true,
        }
    }

    const fn is_finished(&self) -> bool {
        match self {
            Self::Drops(drops) => drops.is_finished,
            Self::Closed(closed) => closed.is_finished,
            Self::Vanish(vanish) => vanish.is_finished,
            Self::Visit(visit) => visit.is_finished,
        }
    }

    const fn problems(&self) -> usize {
        match self {
            Self::Drops(drops) => drops.problems,
            Self::Closed(closed) => closed.problems,
            Self::Vanish(vanish) => vanish.problems,
            Self::Visit(visit) => visit.problems,
        }
    }
}

#[derive(Clone, Component)]
struct State(Arc<Mutex<Scenario>>);

impl Default for State {
    fn default() -> Self {
        Self(Arc::new(Mutex::new(Scenario::Drops(Drops::default()))))
    }
}

#[tokio::main]
async fn main() -> eyre::Result<()> {
    let mut arguments = env::args().skip(1);
    let scenario_name = arguments.next().unwrap_or_default();
    let name = arguments
        .next()
        .unwrap_or(format!("trouble{}", process::id()));
    let ticks = match arguments.next() {
        Some(text) => text.parse()?,
        None => 0,
    };
    let scenario = Scenario::parse(&scenario_name, ticks)?;
    let state = State(Arc::new(Mutex::new(scenario)));
    ClientBuilder::new()
        .add_plugins(FreshLevelPlugin)
        .set_handler(handle)
        .set_state(state)
        .start(Account::offline(&name), ADDRESS)
        .await;
    Ok(())
}

async fn handle(bot: Client, event: Event, state: State) -> eyre::Result<()> {
    let mut scenario = state.0.lock();
    match event {
        Event::Tick => scenario.tick(&bot)?,
        Event::ConnectionFailed(error) => {
            scenario.report(format!("no connection: {error}"));
            scenario.finish();
        }
        Event::Disconnect(reason) => {
            let reason = reason.map(|text| text.to_string()).unwrap_or_default();
            scenario.report(format!("disconnected: {reason}"));
            scenario.finish();
        }
        _ => {}
    }
    // Azalea 0.17.0 sometimes hangs while it shuts a bot down, so the process ends here.
    if scenario.is_finished() {
        let has_passed = scenario.problems() == 0;
        println!("result: {}", if has_passed { "passed" } else { "FAILED" });
        process::exit(i32::from(!has_passed));
    }
    Ok(())
}
