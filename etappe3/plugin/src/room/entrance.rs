//! A ring of light in the land. Whoever stays inside agrees to fight the boss.

use std::{
    collections::HashSet,
    sync::{Mutex, MutexGuard, PoisonError},
};

use combat_rules::{Tick, geometry::Point};
use pumpkin_plugin_api::{
    Player,
    common::{BlockPos, Position},
    particles::Particle,
    world::{BlockFlags, World},
};

use super::{
    display,
    plan::{Plan, chunk_of},
};
use crate::{
    convert::{can_be_hurt, player_key, point, position},
    settings,
};

/// The block in the middle on which players stand.
const SETTING: &str = "BOSS_ENTRANCE";
const RADIUS: i32 = 3;
const HEIGHT: f64 = 4.0;
/// Grass and flowers would hide the ring.
const CLEARED_HEIGHT: i32 = 3;
/// Long enough to read the warning and to step out again.
const PATIENCE_SECONDS: Tick = 6;
const TICKS_PER_SECOND: Tick = 20;
const GLOW_INTERVAL: Tick = 10;
const PILLAR_HEIGHT: i32 = 14;
const STILL: f32 = 0.0;
const NO_SPREAD: (f64, f64, f64) = (0.1, 0.3, 0.1);
const BLOCK_CENTER: f64 = 0.5;
const RIM_BLOCK: &str = "minecraft:polished_deepslate";
const AIR_BLOCK: &str = "minecraft:air";
const MIDDLE_BLOCK: &str = "minecraft:sea_lantern";

pub struct Entrance {
    /// The block on top of which players stand.
    middle: BlockPos,
    waiting: Mutex<Waiting>,
}

#[derive(Default)]
struct Waiting {
    players: Vec<String>,
    since: Tick,
    /// They were in the room or could not enter. Until they step out of the ring, it ignores them,
    /// otherwise the next fight would begin right after the last one.
    resting: HashSet<String>,
}

impl Entrance {
    pub fn load() -> Result<Option<Self>, String> {
        let place = settings::numbers(SETTING)?;
        Ok(place.map(|[x, y, z]| Self {
            middle: BlockPos { x, y, z },
            waiting: Mutex::default(),
        }))
    }

    pub async fn build(&self, world: &World) {
        for x in chunk_of(self.middle.x - RADIUS)..=chunk_of(self.middle.x + RADIUS) {
            for z in chunk_of(self.middle.z - RADIUS)..=chunk_of(self.middle.z + RADIUS) {
                world.load_chunk(x, z, true).await;
            }
        }
        for x in -RADIUS..=RADIUS {
            for z in -RADIUS..=RADIUS {
                if x * x + z * z > RADIUS * RADIUS {
                    continue;
                }
                let block = if (x, z) == (0, 0) {
                    MIDDLE_BLOCK
                } else {
                    RIM_BLOCK
                };
                for up in 0..=CLEARED_HEIGHT {
                    let place = BlockPos {
                        x: self.middle.x + x,
                        y: self.middle.y + up,
                        z: self.middle.z + z,
                    };
                    let block = if up == 0 { block } else { AIR_BLOCK };
                    world
                        .set_block_by_name(place, block.to_owned(), BlockFlags::NOTIFY_LISTENERS)
                        .await;
                }
            }
        }
    }

    /// Returns the group as soon as everybody in the ring has stayed long enough. A newcomer
    /// starts the time again, so nobody is taken along by surprise.
    pub fn gather(
        &self,
        world: &World,
        room: &Plan,
        players: Vec<Player>,
        now: Tick,
    ) -> Option<Vec<Player>> {
        if now % GLOW_INTERVAL == 0 && !players.is_empty() {
            self.glow(world);
        }
        let mut waiting = self.waiting();
        let mut group = Vec::new();
        for player in players {
            let key = player_key(&player);
            let place = point(player.get_position());
            if room.contains(place) {
                waiting.resting.insert(key);
            } else if !can_be_hurt(&player) || !self.contains(place) {
                waiting.resting.remove(&key);
            } else if !waiting.resting.contains(&key) {
                group.push(player);
            }
        }
        let keys: Vec<_> = group.iter().map(player_key).collect();
        if keys.iter().any(|key| !waiting.players.contains(key)) {
            waiting.since = now;
        }
        waiting.players = keys;
        if group.is_empty() {
            return None;
        }
        let waited = now - waiting.since;
        if waited >= PATIENCE_SECONDS * TICKS_PER_SECOND {
            let entering = std::mem::take(&mut waiting.players);
            waiting.resting.extend(entering);
            return Some(group);
        }
        if waited % TICKS_PER_SECOND == 0 {
            let seconds = PATIENCE_SECONDS - waited / TICKS_PER_SECOND;
            for player in &group {
                if waited == 0 {
                    display::warn_of_boss(player);
                }
                display::count_down(player, seconds);
            }
        }
        None
    }

    /// The way out for players whose own way back is not known.
    pub fn way_out(&self) -> Position {
        position(self.top())
    }

    fn waiting(&self) -> MutexGuard<'_, Waiting> {
        self.waiting.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn contains(&self, place: Point) -> bool {
        let middle = self.top();
        middle.horizontal_distance(place) <= f64::from(RADIUS) + BLOCK_CENTER
            && (middle.y - 1.0..middle.y + HEIGHT).contains(&place.y)
    }

    fn top(&self) -> Point {
        Point::new(
            f64::from(self.middle.x) + BLOCK_CENTER,
            f64::from(self.middle.y + 1),
            f64::from(self.middle.z) + BLOCK_CENTER,
        )
    }

    /// A pillar of light that shows the way from afar.
    fn glow(&self, world: &World) {
        for up in 0..PILLAR_HEIGHT {
            let middle = self.top();
            let place = Point::new(middle.x, middle.y + f64::from(up), middle.z);
            world.spawn_particle(Particle::EndRod, position(place), NO_SPREAD, STILL, 1);
        }
    }
}
