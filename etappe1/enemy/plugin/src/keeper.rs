use std::{
    collections::HashMap,
    sync::{
        Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
};

use enemy_rules::enemy::{Action, Enemy, Profile, Target};
use pumpkin_plugin_api::{
    DamageType, Player, Server,
    world::{Entity, World},
};

use crate::{
    adoption::{adopt_new, remove_leftover_warnings},
    arena::{find_targets, point, position},
    effects, warning,
};

const PROFILE: Profile = Profile {
    sight: 24.0,
    reach: 5.0,
    radius: 3.0,
    half_height: 2.0,
    wind_up: 30,
    recovery: 40,
    path_interval: 10,
};
const DAMAGE: f32 = 6.0;
const WALK_SPEED: f64 = 1.0;
const ADOPTION_INTERVAL: i64 = 10;

struct Kept {
    enemy: Enemy,
    warning: Vec<i32>,
}

type Enemies = HashMap<i32, Kept>;

/// Drives all test enemies of the first world.
#[derive(Default)]
pub struct EnemyKeeper {
    enemies: Mutex<Enemies>,
    busy: AtomicBool,
}

impl EnemyKeeper {
    /// Pumpkin does not wait for the previous tick of a task, so overlapping calls are dropped.
    pub async fn tick(&self, server: &Server) {
        if self.busy.swap(true, Ordering::Acquire) {
            return;
        }
        if let Some(world) = server.get_all_worlds().into_iter().next() {
            self.tick_world(server, &world).await;
        }
        self.busy.store(false, Ordering::Release);
    }

    async fn tick_world(&self, server: &Server, world: &World) {
        let now = world.get_world_age();
        if now % ADOPTION_INTERVAL == 0 {
            self.refresh(world).await;
        }
        let ids: Vec<i32> = self.enemies().keys().copied().collect();
        if ids.is_empty() {
            return;
        }
        let (players, targets) = find_targets(server, world);
        for id in ids {
            match world.get_entity_by_id(id).filter(|body| !body.is_dead()) {
                Some(body) => self.act(world, now, id, &body, &players, &targets).await,
                None => self.forget(world, id),
            }
        }
    }

    async fn refresh(&self, world: &World) {
        let adopted = adopt_new(world, |id| self.enemies().contains_key(&id)).await;
        self.enemies().extend(adopted.into_iter().map(|id| {
            let kept = Kept {
                enemy: Enemy::new(PROFILE),
                warning: Vec::new(),
            };
            (id, kept)
        }));
        remove_leftover_warnings(world, |id| {
            self.enemies()
                .values()
                .any(|kept| kept.warning.contains(&id))
        });
    }

    async fn act(
        &self,
        world: &World,
        now: i64,
        id: i32,
        body: &Entity,
        players: &[Player],
        targets: &[Target<usize>],
    ) {
        let place = point(body.get_position());
        let action = self
            .enemies()
            .get_mut(&id)
            .and_then(|kept| kept.enemy.update(now, place, targets));
        match action {
            Some(Action::Approach(target)) => {
                if let Some(mob) = body.as_mob() {
                    mob.navigate_to_pos(position(target), WALK_SPEED);
                }
            }
            Some(Action::Announce(area)) => {
                if let Some(mob) = body.as_mob() {
                    mob.stop_navigation();
                    mob.look_at(position(area.center));
                }
                body.set_glowing(true);
                effects::play_announcement(world, &area);
                let parts = warning::draw(world, &area).await;
                if let Some(kept) = self.enemies().get_mut(&id) {
                    kept.warning = parts;
                }
            }
            Some(Action::Strike { area, victims }) => {
                body.set_glowing(false);
                self.erase_warning(world, id);
                effects::play_strike(world, &area);
                for victim in victims {
                    players[victim].damage(DAMAGE, DamageType::MobAttack).await;
                }
            }
            None => {}
        }
    }

    fn forget(&self, world: &World, id: i32) {
        self.erase_warning(world, id);
        self.enemies().remove(&id);
    }

    fn erase_warning(&self, world: &World, id: i32) {
        let parts = self
            .enemies()
            .get_mut(&id)
            .map(|kept| std::mem::take(&mut kept.warning))
            .unwrap_or_default();
        warning::erase(world, &parts);
    }

    fn enemies(&self) -> MutexGuard<'_, Enemies> {
        self.enemies.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
