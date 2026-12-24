use std::{collections::HashSet, sync::Arc};

use azalea::{
    Client, Event,
    core::entity_id::MinecraftEntityId,
    ecs::{entity::Entity, query::With, world::World as EcsWorld},
    entity::{HasClientLoaded, InLoadedChunk, metadata::Item},
    protocol::packets::game::ClientboundGamePacket,
};
use parking_lot::Mutex;
use tokio::{sync::mpsc::UnboundedReceiver, task::spawn_local, time::Instant};

use super::arrival::ArrivalTracker;

/// What happened to one connection of a bot so far.
#[derive(Clone, Default)]
pub struct Diary {
    pub arrivals: usize,
    pub deaths: usize,
    pub last_death: Option<Instant>,
    pub chat: Vec<String>,
    pub ended: Option<String>,
    /// What the current level showed. Azalea also keeps entities of the levels before.
    pub in_sight: HashSet<MinecraftEntityId>,
}

pub fn keep_diary(client: Client, mut events: UnboundedReceiver<Event>) -> Arc<Mutex<Diary>> {
    let diary = Arc::new(Mutex::new(Diary::default()));
    let shared = Arc::clone(&diary);
    spawn_local(async move {
        let mut tracker = ArrivalTracker::default();
        while let Some(event) = events.recv().await {
            if let Event::Packet(packet) = &event {
                if matches!(&**packet, ClientboundGamePacket::Login(_)) {
                    forget_level(&client);
                }
                if tracker.observe(packet) {
                    shared.lock().arrivals += 1;
                }
            }
            shared.lock().write(&event);
        }
    });
    diary
}

impl Diary {
    fn write(&mut self, event: &Event) {
        match event {
            Event::Packet(packet) => self.follow(packet),
            Event::Chat(message) => self.chat.push(message.message().to_string()),
            Event::Disconnect(reason) => {
                let reason = reason.as_ref().map(ToString::to_string);
                self.ended = Some(format!("disconnected: {}", reason.unwrap_or_default()));
            }
            Event::ConnectionFailed(error) => {
                self.ended = Some(format!("connection failed: {error}"));
            }
            _ => {}
        }
    }

    fn follow(&mut self, packet: &ClientboundGamePacket) {
        match packet {
            ClientboundGamePacket::Login(_) => self.in_sight.clear(),
            // Azalea's own report of a death did not always arrive in the tests.
            ClientboundGamePacket::PlayerCombatKill(_) => {
                self.deaths += 1;
                self.last_death = Some(Instant::now());
            }
            ClientboundGamePacket::AddEntity(added) => {
                self.in_sight.insert(added.id);
            }
            ClientboundGamePacket::RemoveEntities(removed) => {
                for id in &removed.entity_ids {
                    self.in_sight.remove(id);
                }
            }
            _ => {}
        }
    }
}

/// Azalea 0.17.0 carries the report of a loaded level over to the next level.
fn forget_level(client: &Client) {
    let mut ecs = client.ecs.write();
    if let Ok(mut bot) = ecs.get_entity_mut(client.entity) {
        bot.remove::<(HasClientLoaded, InLoadedChunk)>();
    }
}

/// Without this, a bot gets slower with every level it has seen.
pub fn forget_items(ecs: &mut EcsWorld) {
    let mut query = ecs.query_filtered::<Entity, With<Item>>();
    let items: Vec<Entity> = query.iter(ecs).collect();
    for item in items {
        ecs.despawn(item);
    }
}
