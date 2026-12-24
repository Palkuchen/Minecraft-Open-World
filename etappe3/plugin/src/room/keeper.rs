use std::sync::{
    Arc, Mutex, MutexGuard, PoisonError,
    atomic::{AtomicBool, Ordering},
};

use combat_rules::Tick;
use pumpkin_plugin_api::{
    Player, Server, TextComponent,
    boss_bar::{BossBar, BossBarColor},
    common::{BlockPos, Position},
    text::NamedColor,
};

use super::{
    plan,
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
/// One color for every phase.
const PHASE_COLORS: [BossBarColor; 3] = [
    BossBarColor::Yellow,
    BossBarColor::Purple,
    BossBarColor::Red,
];

/// Holds at most one fight at a time.
#[derive(Default)]
pub struct Room {
    session: Mutex<Option<Session>>,
    is_preparing: AtomicBool,
}

impl Room {
    /// Brings the player and everybody nearby into the room. The boss follows a little later.
    pub async fn enter(
        &self,
        server: &Server,
        combat: &Combat,
        player: &Player,
    ) -> Result<(), &'static str> {
        if !can_be_hurt(player) {
            return Err("Nur im Überlebensmodus möglich.");
        }
        let Some(world) = server.get_all_worlds().into_iter().next() else {
            return Err("Es gibt keine Welt.");
        };
        if self.session().is_some() || self.is_preparing.swap(true, Ordering::AcqRel) {
            return Err("Im Raum läuft schon ein Kampf.");
        }
        let group = group_around(server, player);
        combat.enemies.dismiss(&world, BOSS);
        plan::build(&world).await;
        let now = world.get_world_age();
        let mut session = Session::new(&combat.enemies.name_of_kind(BOSS), now + OPENING_TIME);
        let size = group.len();
        for (index, member) in group.into_iter().enumerate() {
            session.admit(player_key(&member), member.get_position(), now);
            let place = position(plan::entrance(index, size));
            member
                .teleport(place, Some(TOWARDS_BOSS), Some(0.0), member.get_world())
                .await;
            member.set_health(member.get_max_health());
            announce(&member, "Mach dich bereit", NamedColor::Gold, EXIT_HINT);
            session.bar.add_player(member).await;
        }
        *self.session() = Some(session);
        self.is_preparing.store(false, Ordering::Release);
        Ok(())
    }

    pub async fn tick(&self, server: &Server, combat: &Combat) {
        if self.session().is_none() {
            self.free_the_stranded(server).await;
            return;
        }
        let Some(world) = server.get_all_worlds().into_iter().next() else {
            return;
        };
        let now = world.get_world_age();
        let players = server.get_all_players();
        self.follow_members(combat, players, now).await;
        if self.is_deserted() {
            combat.enemies.dismiss(&world, BOSS);
            *self.session() = None;
            return;
        }
        let watched = combat.enemies.watch(BOSS);
        match self.advance(watched, now) {
            Some(Turn::BossAppears) => {
                summon(server, combat.enemies.library(), BOSS, plan::center()).await;
            }
            Some(Turn::Won(bar)) => {
                bar.set_health(0.0).await;
                for member in bar.get_players().await {
                    announce(
                        &member,
                        "Geschafft!",
                        NamedColor::Green,
                        "Gleich geht es zurück",
                    );
                }
            }
            Some(Turn::Changed { bar, share, color }) => {
                bar.set_health(share).await;
                if let Some(color) = color {
                    bar.set_color(color).await;
                }
            }
            None => {}
        }
    }

    /// After a restart of the server nobody else would let these players out.
    async fn free_the_stranded(&self, server: &Server) {
        if self.is_preparing.load(Ordering::Acquire) {
            return;
        }
        for player in server.get_all_players() {
            if can_be_hurt(&player) && plan::contains(point(player.get_position())) {
                let spawn = player.get_world().get_spawn_location().pos;
                send_back(&player, on_top_of(spawn)).await;
            }
        }
    }

    async fn follow_members(&self, combat: &Combat, players: Vec<Player>, now: Tick) {
        let online: Vec<String> = players.iter().map(player_key).collect();
        if let Some(session) = &mut *self.session() {
            session.keep_only(&online);
        }
        for (player, key) in players.into_iter().zip(&online) {
            let is_alive = player.get_health() > 0.0;
            let step = self.session().as_mut().and_then(|session| {
                let step = session.follow(key, player.get_position(), is_alive, now)?;
                Some((step, Arc::clone(&session.bar)))
            });
            let Some((step, bar)) = step else { continue };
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
                bar.remove_player(player).await;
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
                Some(Turn::Won(Arc::clone(&session.bar)))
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
        bar: Arc<BossBar>,
        share: f32,
        /// Only when a new phase started.
        color: Option<BossBarColor>,
    },
    Won(Arc<BossBar>),
}

impl Session {
    fn show(&mut self, boss: Watched) -> Option<Turn> {
        let before = self.shown.replace(boss);
        if before == Some(boss) {
            return None;
        }
        let is_new_phase = before.is_none_or(|before| before.phase != boss.phase);
        Some(Turn::Changed {
            bar: Arc::clone(&self.bar),
            share: boss.share,
            color: is_new_phase.then(|| PHASE_COLORS[boss.phase.min(PHASE_COLORS.len() - 1)]),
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
    player
        .teleport(origin, None, None, player.get_world())
        .await;
    player.set_health(player.get_max_health());
}

fn on_top_of(block: BlockPos) -> Position {
    let middle = |coordinate: i32| f64::from(coordinate) + 0.5;
    (middle(block.x), f64::from(block.y), middle(block.z))
}

fn announce(player: &Player, title: &str, color: NamedColor, subtitle: &str) {
    player.show_subtitle(TextComponent::text(subtitle).color_named(NamedColor::White));
    player.show_title(TextComponent::text(title).color_named(color));
}
