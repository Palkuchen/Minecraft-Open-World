//! Walks one bot back and forth through the gate and checks that nothing changes on the way.

mod course;
mod figure;
mod report;

use std::{
    env,
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

use azalea::{entity::HasClientLoaded, prelude::*, protocol::packets::game::ClientboundGamePacket};
use parking_lot::Mutex;

use crate::course::Course;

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
    let course = Arc::clone(&state.course);
    ClientBuilder::new()
        .set_handler(handle)
        .set_state(state)
        .start(Account::offline(&name), address.as_str())
        .await;
    let passed = course.lock().report.print();
    std::process::exit(i32::from(!passed));
}

async fn handle(bot: Client, event: Event, state: State) -> eyre::Result<()> {
    let mut course = state.course.lock();
    match event {
        Event::Tick => course.tick(&bot)?,
        Event::Packet(packet) => {
            if state.trace {
                trace(&packet);
            }
            if matches!(*packet, ClientboundGamePacket::Login(_)) {
                forget_loaded_level(&bot);
            }
            course.observe(&packet);
        }
        Event::Disconnect(reason) => {
            let reason = reason.map(|text| text.to_string()).unwrap_or_default();
            course.fail(&bot, format!("disconnected: {reason}"));
        }
        Event::ConnectionFailed(error) => course.fail(&bot, format!("no connection: {error}")),
        _ => {}
    }
    Ok(())
}

/// The normal client reports a loaded level after every login. Azalea 0.17.0 does so only once per
/// connection, and Pumpkin ignores the figure's actions until it hears that report.
fn forget_loaded_level(bot: &Client) {
    bot.ecs
        .write()
        .entity_mut(bot.entity)
        .remove::<HasClientLoaded>();
}

fn trace(packet: &ClientboundGamePacket) {
    let since_epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let text: String = format!("{packet:?}").chars().take(TRACE_LENGTH).collect();
    println!("{} {text}", since_epoch.as_millis());
}
