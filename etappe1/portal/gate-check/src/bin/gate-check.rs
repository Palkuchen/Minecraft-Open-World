//! Walks one bot back and forth through the gate and checks that nothing changes on the way.

use std::{
    env, process,
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

use azalea::{prelude::*, protocol::packets::game::ClientboundGamePacket};
use parking_lot::Mutex;

use gate_check::{client::FreshLevelPlugin, course::Course};

const DEFAULT_ADDRESS: &str = "127.0.0.1:25565";
const DEFAULT_CROSSINGS: usize = 100;
const TRACE_VARIABLE: &str = "GATE_CHECK_TRACE";
const TRACE_LENGTH: usize = 200;

#[derive(Clone, Component, Default)]
struct State {
    course: Arc<Mutex<Course>>,
    trace: bool,
}

#[tokio::main]
async fn main() -> eyre::Result<()> {
    let mut arguments = env::args().skip(1);
    let crossings = match arguments.next() {
        Some(text) => text.parse()?,
        None => DEFAULT_CROSSINGS,
    };
    let address = arguments.next().unwrap_or(DEFAULT_ADDRESS.to_owned());
    let name = arguments
        .next()
        .unwrap_or(format!("gate{}", std::process::id()));
    let state = State {
        course: Arc::new(Mutex::new(Course::new(crossings))),
        trace: env::var_os(TRACE_VARIABLE).is_some(),
    };
    ClientBuilder::new()
        .add_plugins(FreshLevelPlugin)
        .set_handler(handle)
        .set_state(state)
        .start(Account::offline(&name), address.as_str())
        .await;
    Ok(())
}

async fn handle(bot: Client, event: Event, state: State) -> eyre::Result<()> {
    let mut course = state.course.lock();
    match event {
        Event::Tick => course.tick(&bot)?,
        Event::Packet(packet) => {
            if state.trace {
                trace(&packet);
            }
            course.observe(&packet);
        }
        Event::Disconnect(reason) => {
            let reason = reason.map(|text| text.to_string()).unwrap_or_default();
            course.fail(format!("disconnected: {reason}"));
        }
        Event::ConnectionFailed(error) => course.fail(format!("no connection: {error}")),
        _ => {}
    }
    // Azalea 0.17.0 sometimes hangs while it shuts a bot down, so the process ends here.
    if course.is_finished {
        let passed = course.report.print();
        process::exit(i32::from(!passed));
    }
    Ok(())
}

fn trace(packet: &ClientboundGamePacket) {
    let since_epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let text: String = format!("{packet:?}").chars().take(TRACE_LENGTH).collect();
    println!("{} {text}", since_epoch.as_millis());
}
