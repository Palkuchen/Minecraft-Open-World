use std::sync::{
    Arc, Mutex, MutexGuard, PoisonError,
    atomic::{AtomicBool, Ordering},
};

use combat_rules::Tick;
use plugin_messages::stand_in_account;
use pumpkin_plugin_api::{
    Player, Server,
    common::{BlockPos, Position},
    world::World,
};

use super::{
    display::{self, Display},
    entrance::Entrance,
    plan::Plan,
    session::{Session, Stage, Step},
};
use crate::{
    Combat,
    convert::{can_be_hurt, player_key, point, position},
    enemies::{Watched, summon},
};

const BOSS: &str = "testboss";
const GROUP_RADIUS: f64 = 12.0;
const LARGEST_GROUP: usize = 8;
const OPENING_TIME: Tick = 60;
const LEAVING_TIME: Tick = 120;
const TOWARDS_BOSS: f32 = 180.0;
const EXIT_HINT: &str = "Rückzug: 4 s auf Grün stehen";
/// Holds at most one fight at a time.
pub struct Room {
    plan: Plan,
    /// Without it, only the command leads into the room.
    entrance: Option<Entrance>,
    session: Mutex<Option<Session>>,
    is_preparing: AtomicBool,
}

impl Room {
    pub fn load() -> Result<Self, String> {
        Ok(Self {
            plan: Plan::load()?,
            entrance: Entrance::load()?,
            session: Mutex::default(),
            is_preparing: AtomicBool::default(),
        })
    }

    /// Builds in advance what players of this level will need, while nobody has to wait for it.
    pub async fn prepare(&self, server: &Server) {
        if let (Some(entrance), Some(world)) =
            (&self.entrance, server.get_all_worlds().into_iter().next())
        {
            self.plan.build(&world).await;
            entrance.build(&world).await;
        }
    }

    /// Brings the player and everybody nearby into the room.
    pub async fn enter_with_neighbours(
        &self,
        server: &Server,
        combat: &Combat,
        player: &Player,
    ) -> Result<(), &'static str> {
        if !can_be_hurt(player) {
            return Err("Nur im Überlebensmodus möglich.");
        }
        self.enter(server, combat, group_around(server, player))
            .await
    }

    /// Brings the group into the room. The boss follows a little later.
    async fn enter(
        &self,
        server: &Server,
        combat: &Combat,
        group: Vec<Player>,
    ) -> Result<(), &'static str> {
        let Some(world) = server.get_all_worlds().into_iter().next() else {
            return Err("Es gibt keine Welt.");
        };
        if self.session().is_some() || self.is_preparing.swap(true, Ordering::AcqRel) {
            return Err("Im Raum läuft schon ein Kampf.");
        }
        let Some(boss) = combat.enemies.library().find(BOSS) else {
            self.is_preparing.store(false, Ordering::Release);
            return Err("Der Boss fehlt.");
        };
        combat.enemies.dismiss(&world, BOSS);
        self.plan.build(&world).await;
        let now = world.get_world_age();
        let mut session = Session::new(boss, now + OPENING_TIME);
        let size = group.len();
        for (index, member) in group.into_iter().enumerate() {
            session.admit(player_key(&member), member.get_position(), now);
            let place = position(self.plan.entrance(index, size));
            member
                .teleport(place, Some(TOWARDS_BOSS), Some(0.0), member.get_world())
                .await;
            member.set_health(member.get_max_health());
            display::welcome(&member, EXIT_HINT);
            session.display.add(member).await;
        }
        *self.session() = Some(session);
        self.is_preparing.store(false, Ordering::Release);
        Ok(())
    }

    pub async fn tick(&self, server: &Server, combat: &Combat) {
        let Some(world) = server.get_all_worlds().into_iter().next() else {
            return;
        };
        let now = world.get_world_age();
        self.watch_entrance(server, combat, &world, now).await;
        if self.session().is_none() {
            self.free_the_stranded(server).await;
            return;
        }
        let players = server.get_all_players();
        self.count_present(&world, &players, now);
        self.admit_returning(server.get_all_players(), now).await;
        self.follow_members(combat, players, now).await;
        if self.is_deserted() {
            combat.enemies.dismiss(&world, BOSS);
            *self.session() = None;
            return;
        }
        let watched = combat.enemies.watch(BOSS);
        match self.advance(watched, now) {
            Some(Turn::BossAppears) => {
                summon(server, combat.enemies.library(), BOSS, self.plan.center()).await;
            }
            Some(Turn::Won(display)) => display.celebrate().await,
            Some(Turn::Changed {
                display,
                before,
                boss,
            }) => display.update(before, boss).await,
            None => {}
        }
    }

    /// After a restart of the server nobody else would let these players out.
    async fn free_the_stranded(&self, server: &Server) {
        if self.is_preparing.load(Ordering::Acquire) {
            return;
        }
        for player in server.get_all_players() {
            if can_be_hurt(&player) && self.plan.contains(point(player.get_position())) {
                bring(&player, self.way_out_for(&player)).await;
            }
        }
    }

    fn way_out_for(&self, player: &Player) -> Position {
        match &self.entrance {
            Some(entrance) => entrance.way_out(),
            None => on_top_of(player.get_world().get_spawn_location().pos),
        }
    }

    async fn watch_entrance(&self, server: &Server, combat: &Combat, world: &World, now: Tick) {
        let Some(entrance) = &self.entrance else {
            return;
        };
        let Some(mut group) = entrance.gather(world, &self.plan, server.get_all_players(), now)
        else {
            return;
        };
        for left_out in group.split_off(group.len().min(LARGEST_GROUP)) {
            display::refuse(&left_out, "Höchstens acht passen in den Raum.");
        }
        let keys: Vec<_> = group.iter().map(player_key).collect();
        if let Err(reason) = self.enter(server, combat, group).await {
            for player in server.get_all_players() {
                if keys.contains(&player_key(&player)) {
                    display::refuse(&player, reason);
                }
            }
        }
    }

    /// Who lost the connection stays in the fight as long as the stand-in does.
    fn count_present(&self, world: &World, players: &[Player], now: Tick) {
        let online: Vec<_> = players.iter().map(player_key).collect();
        let stand_ins: Vec<_> = world
            .get_entities()
            .iter()
            .filter_map(|entity| stand_in_account(&entity.get_scoreboard_tags()).map(str::to_owned))
            .collect();
        if let Some(session) = &mut *self.session() {
            session.count_present(&online, &stand_ins, now);
        }
    }

    /// Whoever comes back into a running fight takes part again.
    async fn admit_returning(&self, players: Vec<Player>, now: Tick) {
        for player in players {
            if !can_be_hurt(&player) || !self.plan.contains(point(player.get_position())) {
                continue;
            }
            let display = self.session().as_mut().and_then(|session| {
                let way_out = || self.way_out_for(&player);
                let is_missing = session.readmit(player_key(&player), way_out, now);
                is_missing.then(|| Arc::clone(&session.display))
            });
            if let Some(display) = display {
                display.add(player).await;
            }
        }
    }

    async fn follow_members(&self, combat: &Combat, players: Vec<Player>, now: Tick) {
        for player in players {
            let key = &player_key(&player);
            let is_alive = player.get_health() > 0.0;
            let step = self.session().as_mut().and_then(|session| {
                let step = session.follow(&self.plan, key, player.get_position(), is_alive, now)?;
                Some((step, Arc::clone(&session.display)))
            });
            let Some((step, display)) = step else {
                continue;
            };
            let retreat = match step {
                Step::Stays { retreat } => (retreat > 0.0).then_some(retreat),
                Step::Gone | Step::GoesBack(_) => None,
            };
            combat
                .fighters
                .with(&player, |combatant| combatant.retreat = retreat);
            if let Step::GoesBack(origin) = step {
                send_back(&player, origin).await;
            }
            if !matches!(step, Step::Stays { .. }) {
                display.remove(player).await;
            }
        }
    }

    fn advance(&self, watched: Option<Watched>, now: Tick) -> Option<Turn> {
        let mut session = self.session();
        let session = session.as_mut()?;
        match (session.stage, watched) {
            (Stage::Opening(at), _) if now >= at => {
                session.stage = Stage::Fighting;
                Some(Turn::BossAppears)
            }
            (Stage::Fighting, Some(boss)) => session.show(boss),
            (Stage::Fighting, None) if session.has_seen_boss() => {
                session.stage = Stage::Leaving(now + LEAVING_TIME);
                Some(Turn::Won(Arc::clone(&session.display)))
            }
            _ => None,
        }
    }

    fn is_deserted(&self) -> bool {
        self.session().as_ref().is_some_and(Session::is_empty)
    }

    fn session(&self) -> MutexGuard<'_, Option<Session>> {
        self.session.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// What happens to the fight itself in this tick.
enum Turn {
    BossAppears,
    Changed {
        display: Arc<Display>,
        before: Option<Watched>,
        boss: Watched,
    },
    Won(Arc<Display>),
}

impl Session {
    fn show(&mut self, boss: Watched) -> Option<Turn> {
        let before = self.shown.replace(boss);
        if before == Some(boss) {
            return None;
        }
        Some(Turn::Changed {
            display: Arc::clone(&self.display),
            before,
            boss,
        })
    }
}

/// The nearest players come along, the one who asked first.
fn group_around(server: &Server, player: &Player) -> Vec<Player> {
    let center = point(player.get_position());
    let world = player.get_world().get_name();
    let mut group: Vec<_> = server
        .get_all_players()
        .into_iter()
        .filter(|other| can_be_hurt(other) && other.get_world().get_name() == world)
        .map(|other| {
            (
                center.horizontal_distance(point(other.get_position())),
                other,
            )
        })
        .filter(|(distance, _)| *distance <= GROUP_RADIUS)
        .collect();
    group.sort_by(|(left, _), (right, _)| left.total_cmp(right));
    group
        .into_iter()
        .take(LARGEST_GROUP)
        .map(|(_, member)| member)
        .collect()
}

async fn send_back(player: &Player, origin: Position) {
    bring(player, origin).await;
    player.set_health(player.get_max_health());
}

async fn bring(player: &Player, place: Position) {
    player.teleport(place, None, None, player.get_world()).await;
}

fn on_top_of(block: BlockPos) -> Position {
    let middle = |coordinate: i32| f64::from(coordinate) + 0.5;
    (middle(block.x), f64::from(block.y), middle(block.z))
}
