use std::collections::HashSet;

use azalea::{Vec3, protocol::packets::game::ClientboundGamePacket};

const CHUNK_WIDTH: f64 = 16.0;

/// Notices when a level is visible after a login: the position and its chunk are known.
pub struct ArrivalTracker {
    waiting: bool,
    position: Option<Vec3>,
    chunks: HashSet<(i32, i32)>,
}

/// Waits from the start, because the first login can happen before anybody listens.
impl Default for ArrivalTracker {
    fn default() -> Self {
        Self {
            waiting: true,
            position: None,
            chunks: HashSet::new(),
        }
    }
}

impl ArrivalTracker {
    /// Returns true once per login.
    pub fn observe(&mut self, packet: &ClientboundGamePacket) -> bool {
        match packet {
            ClientboundGamePacket::Login(_) => {
                *self = Self::default();
            }
            ClientboundGamePacket::PlayerPosition(packet) => {
                self.position = Some(packet.change.pos);
            }
            ClientboundGamePacket::LevelChunkWithLight(packet) => {
                self.chunks.insert((packet.x, packet.z));
            }
            _ => return false,
        }
        let is_visible = |position| self.chunks.contains(&chunk_of(position));
        let arrived = self.waiting && self.position.is_some_and(is_visible);
        self.waiting &= !arrived;
        arrived
    }
}

fn chunk_of(position: Vec3) -> (i32, i32) {
    let index = |coordinate: f64| (coordinate / CHUNK_WIDTH).floor() as i32;
    (index(position.x), index(position.z))
}
