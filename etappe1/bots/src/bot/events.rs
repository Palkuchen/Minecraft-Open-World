use std::sync::Arc;

use azalea::{
    Client, Event,
    ecs::{entity::Entity, query::With},
    entity::{HasClientLoaded, metadata::AbstractMonster},
    protocol::packets::game::{ClientboundGamePacket, c_boss_event::Operation},
};
use parking_lot::Mutex;
use tokio::{sync::mpsc::UnboundedReceiver, task::spawn_local, time::Instant};

use super::arrival::ArrivalTracker;

#[derive(Clone, Default)]
pub struct EventCounts {
    pub arrivals: usize,
    pub deaths: usize,
    pub reconfigurations: usize,
    pub disconnected: Option<String>,
    pub last_reconfiguration: Option<Instant>,
    pub last_arrival: Option<Instant>,
    /** Every title, name of a boss bar and cause of death, in the order they were shown. */
    pub announcements: Vec<String>,
}

pub fn count_events(
    client: Client,
    mut events: UnboundedReceiver<Event>,
) -> Arc<Mutex<EventCounts>> {
    let counts = Arc::new(Mutex::new(EventCounts::default()));
    let shared = counts.clone();
    spawn_local(async move {
        let mut tracker = ArrivalTracker::default();
        while let Some(event) = events.recv().await {
            if is_login(&event) {
                forget_loaded_level(&client);
            }
            if is_departure(&event) {
                forget_monsters(&client);
            }
            let arrived = matches!(&event, Event::Packet(packet) if tracker.observe(packet));
            let mut counts = shared.lock();
            if arrived {
                counts.arrivals += 1;
                counts.last_arrival = Some(Instant::now());
            }
            record(&mut counts, &event);
        }
    });
    counts
}

fn record(counts: &mut EventCounts, event: &Event) {
    match event {
        // Azalea also sends a death without a packet when the health reaches zero.
        Event::Death(Some(_)) => counts.deaths += 1,
        Event::Packet(packet) => {
            counts.announcements.extend(announcement(packet));
            if is_departure(event) {
                counts.reconfigurations += 1;
                counts.last_reconfiguration = Some(Instant::now());
            }
        }
        Event::Disconnect(reason) => {
            counts.disconnected = Some(format!("disconnected: {reason:?}"));
        }
        Event::ConnectionFailed(error) => {
            counts.disconnected = Some(format!("connection failed: {error}"));
        }
        _ => {}
    }
}

fn announcement(packet: &ClientboundGamePacket) -> Option<String> {
    match packet {
        ClientboundGamePacket::SetTitleText(title) => Some(title.text.to_string()),
        ClientboundGamePacket::PlayerCombatKill(kill) => Some(kill.message.to_string()),
        ClientboundGamePacket::BossEvent(event) => match &event.operation {
            Operation::UpdateName(name) => Some(name.to_string()),
            _ => None,
        },
        _ => None,
    }
}

fn is_login(event: &Event) -> bool {
    matches!(event, Event::Packet(packet) if matches!(&**packet, ClientboundGamePacket::Login(_)))
}

fn is_departure(event: &Event) -> bool {
    matches!(event, Event::Packet(packet) if matches!(&**packet, ClientboundGamePacket::StartConfiguration(_)))
}

/** Azalea 0.17.0 keeps the monsters of the old level, so a bot would keep chasing them. */
fn forget_monsters(client: &Client) {
    let mut ecs = client.ecs.write();
    let monsters: Vec<Entity> = ecs
        .query_filtered::<Entity, With<AbstractMonster>>()
        .iter(&ecs)
        .collect();
    for monster in monsters {
        ecs.despawn(monster);
    }
}

/** Azalea 0.17.0 reports a loaded level only once per connection, but Pumpkin waits for it after every login. */
fn forget_loaded_level(client: &Client) {
    client
        .ecs
        .write()
        .entity_mut(client.entity)
        .remove::<HasClientLoaded>();
}
