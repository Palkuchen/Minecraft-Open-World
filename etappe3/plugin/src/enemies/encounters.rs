//! Enemies that wait at fixed places of a level and come back a while after they were beaten.

use std::sync::{Mutex, MutexGuard, PoisonError};

use combat_rules::{Tick, geometry::Point};
use pumpkin_plugin_api::{Server, world::World};

use super::{Enemies, body::summon_marked, victims::Victim};
use crate::{convert::entity_id, settings};

/// Entries like `schlicklaeufer 62 26`, separated by semicolons.
const SETTING: &str = "ENCOUNTERS";
const SEPARATOR: char = ';';
const CHECK_INTERVAL: Tick = 20;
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
    state: Mutex<State>,
}

#[derive(Clone, Copy)]
enum State {
    /// The enemy comes when somebody gets near, but not before this tick.
    Waiting(Tick),
    /// The enemy with this id is there.
    Present(i32),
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
        for encounter in &self.0 {
            encounter
                .update(server, &world, enemies, &victims, now)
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
            state: Mutex::new(State::Waiting(0)),
        })
    }

    async fn update(
        &self,
        server: &Server,
        world: &World,
        enemies: &Enemies,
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
        let state = *self.state();
        match state {
            State::Present(id) => {
                let is_there = world
                    .get_entity_by_id(id)
                    .is_some_and(|entity| !entity.is_dead());
                if !is_there {
                    *self.state() = State::Waiting(now + REST_TIME);
                } else if nearest > FORGOTTEN {
                    enemies.dismiss_one(world, id);
                    *self.state() = State::Waiting(now);
                }
            }
            State::Waiting(until) if now >= until && nearest <= FURTHEST => {
                if self.recognise(world) || nearest < NEAREST {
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
                self.recognise(world);
            }
            State::Waiting(_) => {}
        }
    }

    /// The enemy may already be there, for example since the last check.
    fn recognise(&self, world: &World) -> bool {
        let known = world
            .get_entities()
            .iter()
            .find(|entity| entity.has_scoreboard_tag(&self.tag) && !entity.is_dead())
            .map(entity_id);
        if let Some(id) = known {
            *self.state() = State::Present(id);
        }
        known.is_some()
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
