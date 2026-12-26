//! Enemies that wait at fixed places of a level and come back a while after they were beaten.

use std::sync::atomic::{AtomicI64, Ordering};

use combat_rules::{Tick, geometry::Point};
use plugin_chunks::chunk_at;
use pumpkin_plugin_api::{
    Server,
    world::{Entity, World},
};

use super::{Enemies, body::summon_marked, victims::Victim};
use crate::{convert::entity_id, settings};

/// Entries like `schlicklaeufer 62 26`, separated by semicolons.
const SETTING: &str = "ENCOUNTERS";
const SEPARATOR: char = ';';
/// Dead bodies lie around for 20 ticks, so none of them is missed.
const CHECK_INTERVAL: Tick = 10;
const REST_TIME: Tick = 1200;
/// Nobody should see an enemy appear out of nothing right in front of them.
const NEAREST: f64 = 16.0;
const FURTHEST: f64 = 56.0;
/// Pumpkin stops moving entities a little further away.
const FORGOTTEN: f64 = 80.0;
const BLOCK_CENTER: f64 = 0.5;

pub struct Encounters(Vec<Encounter>);

struct Encounter {
    enemy: String,
    x: i32,
    z: i32,
    tag: String,
    /// The enemy does not come before this tick.
    rests_until: AtomicI64,
}

impl Encounters {
    pub fn load(enemies: &Enemies) -> Result<Self, String> {
        let entries = settings::text(SETTING).unwrap_or_default();
        entries
            .split(SEPARATOR)
            .map(str::trim)
            .filter(|entry| !entry.is_empty())
            .enumerate()
            .map(|(number, entry)| Encounter::parse(number, entry, enemies))
            .collect::<Result<_, _>>()
            .map(Self)
    }

    pub async fn tick(&self, server: &Server, enemies: &Enemies) {
        if self.0.is_empty() {
            return;
        }
        let Some(world) = server.get_all_worlds().into_iter().next() else {
            return;
        };
        let now = world.get_world_age();
        if now % CHECK_INTERVAL != 0 {
            return;
        }
        // An enemy also stays for a figure whose connection broke.
        let victims: Vec<Point> = Victim::find_all(server, &world)
            .iter()
            .map(|victim| victim.target.position)
            .collect();
        let entities = world.get_entities();
        for encounter in &self.0 {
            encounter
                .update(server, &world, enemies, &entities, &victims, now)
                .await;
        }
    }
}

impl Encounter {
    fn parse(number: usize, entry: &str, enemies: &Enemies) -> Result<Self, String> {
        let (enemy, place) = entry
            .split_once(' ')
            .ok_or_else(|| format!("{SETTING}: {entry:?} has no place"))?;
        if enemies.library().find(enemy).is_none() {
            return Err(format!("{SETTING}: there is no enemy {enemy:?}"));
        }
        let [x, z] = settings::parse(place).map_err(|error| format!("{SETTING}: {error}"))?;
        Ok(Self {
            enemy: enemy.to_owned(),
            x,
            z,
            tag: format!("encounter.{number}"),
            rests_until: AtomicI64::default(),
        })
    }

    /// An enemy without a body was not beaten: Pumpkin puts it away with its chunk, and not every
    /// one comes back from there.
    async fn update(
        &self,
        server: &Server,
        world: &World,
        enemies: &Enemies,
        entities: &[Entity],
        victims: &[Point],
        now: Tick,
    ) {
        let place = Point::new(
            f64::from(self.x) + BLOCK_CENTER,
            0.0,
            f64::from(self.z) + BLOCK_CENTER,
        );
        let nearest = victims
            .iter()
            .map(|victim| victim.horizontal_distance(place))
            .fold(f64::INFINITY, f64::min);
        let bodies = entities
            .iter()
            .filter(|entity| entity.has_scoreboard_tag(&self.tag));
        let (alive, gone): (Vec<_>, Vec<_>) = bodies.partition(|entity| !entity.is_dead());
        if !alive.is_empty() {
            let wanted = usize::from(nearest <= FORGOTTEN);
            for surplus in alive.into_iter().skip(wanted) {
                enemies.dismiss_one(world, entity_id(surplus));
            }
        } else if gone.into_iter().any(has_no_health) {
            self.rests_until.store(now + REST_TIME, Ordering::Release);
        } else if now >= self.rests_until.load(Ordering::Acquire)
            && (NEAREST..=FURTHEST).contains(&nearest)
        {
            self.appear(server, world, enemies, place).await;
        }
    }

    async fn appear(&self, server: &Server, world: &World, enemies: &Enemies, place: Point) {
        let (chunk_x, chunk_z) = chunk_at(self.x, self.z);
        // The height of land that is not there yet is the bottom of the world.
        if !world.is_chunk_loaded(chunk_x, chunk_z) {
            return;
        }
        let height = world.get_motion_blocking_height(self.x, self.z);
        let place = Point::new(place.x, f64::from(height + 1), place.z);
        summon_marked(
            server,
            enemies.library(),
            &self.enemy,
            place,
            Some(&self.tag),
        )
        .await;
    }
}

/// Pumpkin also calls a body dead that it just puts away.
fn has_no_health(body: &Entity) -> bool {
    body.as_living()
        .is_some_and(|living| living.get_health() <= 0.0)
}
