use std::{
    collections::HashMap,
    sync::{
        Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
};

use combat_rules::{
    Tick,
    enemy::{Action, Attack, Senses, Target},
    geometry::{Area, Point},
};
use pumpkin_plugin_api::{
    LivingEntity, Player, Server,
    common::Hand,
    world::{Entity, World},
};

use super::{
    body::{self, adopt_new},
    effects,
    farewell::Farewell,
    fight::Fight,
    library::Library,
    warning::{Warning, find_leftovers},
};
use crate::{
    convert::{can_be_hurt, player_entity_id, point, position},
    fighters::Fighters,
};

const ADOPTION_INTERVAL: Tick = 10;
const LUNGE_LIFT: f64 = 0.25;
/// A push of one block per tick carries a mob about this far.
const BLOCKS_PER_PUSH: f64 = 4.0;

type Fights = HashMap<i32, Fight>;

/// Drives all enemies of the first world.
pub struct Enemies {
    library: Library,
    fights: Mutex<Fights>,
    farewell: Farewell,
    busy: AtomicBool,
}

/// What others may show of an enemy.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Watched {
    /// Share of the full health.
    pub share: f32,
    pub phase: usize,
}

/// Everything an enemy needs to act in this tick.
struct Moment<'a> {
    world: &'a World,
    fighters: &'a Fighters,
    players: &'a [Player],
    now: Tick,
}

impl Enemies {
    pub fn load() -> Result<Self, String> {
        Ok(Self {
            library: Library::load()?,
            fights: Mutex::default(),
            farewell: Farewell::default(),
            busy: AtomicBool::default(),
        })
    }

    pub const fn library(&self) -> &Library {
        &self.library
    }

    /// Share of a push that moves this entity. Everything that is no enemy moves as usual.
    pub fn push_share(&self, id: i32) -> f64 {
        self.fights()
            .get(&id)
            .map_or(1.0, |fight| fight.enemy.push_share())
    }

    /// The state of the first enemy of this kind.
    pub fn watch(&self, key: &str) -> Option<Watched> {
        let description = self.library.find(key)?;
        self.fights()
            .values()
            .find(|fight| fight.enemy.is_a(&description))
            .map(|fight| Watched {
                share: fight.shown_health.unwrap_or(1.0),
                phase: fight.enemy.phase(),
            })
    }

    /// Removes all enemies of this kind together with their marks.
    pub fn dismiss(&self, world: &World, key: &str) {
        let Some(description) = self.library.find(key) else {
            return;
        };
        let ids: Vec<i32> = self
            .fights()
            .iter()
            .filter(|(_, fight)| fight.enemy.is_a(&description))
            .map(|(id, _)| *id)
            .collect();
        for id in ids {
            self.farewell.remove(world, vec![id]);
            self.forget(world, id);
        }
    }

    pub fn is_being_hit(&self, id: i32) -> bool {
        self.fights()
            .get(&id)
            .is_some_and(|fight| fight.is_being_hit)
    }

    pub(super) fn mark_hit(&self, id: i32, is_being_hit: bool) {
        if let Some(fight) = self.fights().get_mut(&id) {
            fight.is_being_hit = is_being_hit;
        }
    }

    pub(super) fn known_ids(&self) -> Vec<i32> {
        self.fights().keys().copied().collect()
    }

    /// Pumpkin does not wait for the previous tick of a task, so overlapping calls are dropped.
    pub async fn tick(&self, server: &Server, fighters: &Fighters) {
        if self.busy.swap(true, Ordering::Acquire) {
            return;
        }
        if let Some(world) = server.get_all_worlds().into_iter().next() {
            self.tick_world(server, &world, fighters).await;
        }
        self.busy.store(false, Ordering::Release);
    }

    async fn tick_world(&self, server: &Server, world: &World, fighters: &Fighters) {
        let now = world.get_world_age();
        if now % ADOPTION_INTERVAL == 0 {
            self.refresh(world).await;
        }
        self.farewell.repeat(&server.get_all_players(), now).await;
        let ids = self.known_ids();
        if ids.is_empty() {
            return;
        }
        let (players, targets) = find_targets(server, world);
        let moment = Moment {
            world,
            fighters,
            players: &players,
            now,
        };
        for id in ids {
            match world.get_entity_by_id(id).filter(|body| !body.is_dead()) {
                Some(body) => self.act(&moment, id, &body, &targets).await,
                None => self.forget(world, id),
            }
        }
    }

    async fn refresh(&self, world: &World) {
        let adopted = adopt_new(world, &self.library, |id| self.fights().contains_key(&id)).await;
        self.fights().extend(
            adopted
                .into_iter()
                .map(|(id, description)| (id, Fight::new(description))),
        );
        let leftovers = find_leftovers(world, |id| {
            self.fights().values().any(|fight| {
                fight
                    .warnings
                    .iter()
                    .any(|warning| warning.contains_part(id))
            })
        });
        self.farewell.remove(world, leftovers);
    }

    async fn act(&self, moment: &Moment<'_>, id: i32, body: &Entity, targets: &[Target<i32>]) {
        let Some(living) = body.as_living() else {
            return;
        };
        let place = point(body.get_position());
        let Some(action) = self.decide(moment, id, body, &living, place, targets) else {
            return;
        };
        match action {
            Action::Approach(goal) => {
                if let Some(mob) = body.as_mob() {
                    mob.navigate_to_pos(position(goal), self.speed_of(id));
                }
            }
            Action::Prowl {
                goal,
                watched,
                pace,
            } => {
                if let Some(mob) = body.as_mob() {
                    mob.navigate_to_pos(position(goal), self.speed_of(id) * pace);
                    mob.look_at(position(watched));
                }
            }
            Action::GiveUp => {
                if let Some(fight) = self.fights().get_mut(&id) {
                    fight.reset(&living);
                }
            }
            Action::ChangePhase(phase) => {
                tracing::info!("enemy {id} enters phase {phase}");
                if let Some(sound) = self.phase_sound(id, phase) {
                    effects::play_at(moment.world, &sound, place);
                }
            }
            Action::Announce { attack, areas, .. } => {
                prepare_strike(body, &areas);
                effects::announce(moment.world, &attack, &areas);
                self.draw_warnings(moment.world, id, &areas, attack.wind_up)
                    .await;
            }
            Action::Strike { attack, areas } => {
                self.erase_warnings(moment.world, id);
                effects::strike(moment.world, &attack, &areas);
                living.swing_hand(Hand::Right).await;
                finish_strike(body, &attack, &areas);
            }
            Action::Hit { attack, victims } => {
                let Some(enemy) = self.name_of(id) else {
                    return;
                };
                let hit = moment
                    .players
                    .iter()
                    .filter(|player| victims.contains(&player_entity_id(player)));
                for player in hit {
                    moment
                        .fighters
                        .receive(player, &enemy, &attack, place, moment.now)
                        .await;
                }
            }
        }
    }

    fn decide(
        &self,
        moment: &Moment<'_>,
        id: i32,
        body: &Entity,
        living: &LivingEntity,
        place: Point,
        targets: &[Target<i32>],
    ) -> Option<Action<i32>> {
        let mut fights = self.fights();
        let fight = fights.get_mut(&id)?;
        for warning in &mut fight.warnings {
            warning.tick(moment.world);
        }
        let leash = fight.enemy.description().leash;
        let nearby: Vec<_> = targets
            .iter()
            .filter(|target| place.horizontal_distance(target.position) <= leash)
            .copied()
            .collect();
        fight.count_dropouts(living, &nearby);
        let share = living.get_health() / living.get_max_health();
        if fight.shown_health != Some(share) {
            body::show_health(body, &fight.enemy.description().name, share);
            fight.shown_health = Some(share);
        }
        let action = fight.enemy.update(
            moment.now,
            &Senses {
                position: place,
                health: f64::from(share),
                targets,
            },
        );
        if fight.enemy.is_engaged() {
            fight.begin(living, &nearby);
        }
        action
    }

    async fn draw_warnings(&self, world: &World, id: i32, areas: &[Area], duration: Tick) {
        for area in areas {
            let warning = Warning::draw(world, area, duration).await;
            match self.fights().get_mut(&id) {
                Some(fight) => fight.warnings.push(warning),
                None => self.farewell.remove(world, warning.into_parts()),
            }
        }
    }

    fn erase_warnings(&self, world: &World, id: i32) {
        let warnings = self
            .fights()
            .get_mut(&id)
            .map(|fight| std::mem::take(&mut fight.warnings))
            .unwrap_or_default();
        let parts = warnings.into_iter().flat_map(Warning::into_parts).collect();
        self.farewell.remove(world, parts);
    }

    fn forget(&self, world: &World, id: i32) {
        self.erase_warnings(world, id);
        self.fights().remove(&id);
    }

    fn speed_of(&self, id: i32) -> f64 {
        self.fights()
            .get(&id)
            .map_or(1.0, |fight| fight.enemy.description().speed)
    }

    fn phase_sound(&self, id: i32, phase: usize) -> Option<String> {
        let fights = self.fights();
        let phases = &fights.get(&id)?.enemy.description().phases;
        phases.get(phase)?.sound.clone()
    }

    fn name_of(&self, id: i32) -> Option<String> {
        let fights = self.fights();
        fights
            .get(&id)
            .map(|fight| fight.enemy.description().name.clone())
    }

    fn fights(&self) -> MutexGuard<'_, Fights> {
        self.fights.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn prepare_strike(body: &Entity, areas: &[Area]) {
    if let (Some(mob), Some(area)) = (body.as_mob(), areas.first()) {
        mob.stop_navigation();
        mob.look_at(position(area.origin.moved(area.facing, 1.0)));
    }
    body.set_glowing(true);
}

fn finish_strike(body: &Entity, attack: &Attack, areas: &[Area]) {
    body.set_glowing(false);
    if let Some(area) = areas.first().filter(|_| attack.lunge > 0.0) {
        let push = attack.lunge / BLOCKS_PER_PUSH;
        body.set_velocity((area.facing.x * push, LUNGE_LIFT, area.facing.z * push));
    }
}

fn find_targets(server: &Server, world: &World) -> (Vec<Player>, Vec<Target<i32>>) {
    let world_name = world.get_name();
    let players: Vec<Player> = server
        .get_all_players()
        .into_iter()
        .filter(|player| player.get_world().get_name() == world_name && can_be_hurt(player))
        .collect();
    let targets = players
        .iter()
        .map(|player| Target {
            id: player_entity_id(player),
            position: point(player.get_position()),
        })
        .collect();
    (players, targets)
}
