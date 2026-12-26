//! Everybody an enemy can hit: players, and the stand-ins of players who lost their connection.

use combat_rules::{
    Tick,
    enemy::{Attack, Target},
    geometry::Point,
};
use plugin_messages::{ToLevel, stand_in_account};
use pumpkin_plugin_api::{
    DamageType, Player, Server,
    world::{Entity, World},
};

use crate::{
    convert::{can_be_hurt, entity_id, player_entity_id, point},
    fighters::Fighters,
    level_link,
};

enum Body {
    Player(Player),
    StandIn(Entity),
}

pub struct Victim {
    pub target: Target<i32>,
    body: Body,
}

impl Victim {
    /// Everybody in this world who can be hurt.
    pub fn find_all(server: &Server, world: &World) -> Vec<Self> {
        let world_name = world.get_name();
        let players = server
            .get_all_players()
            .into_iter()
            .filter(|player| player.get_world().get_name() == world_name && can_be_hurt(player))
            .map(|player| Self {
                target: Target {
                    id: player_entity_id(&player),
                    position: point(player.get_position()),
                },
                body: Body::Player(player),
            });
        let stand_ins = world
            .get_entities()
            .into_iter()
            .filter(|entity| {
                stand_in_account(&entity.get_scoreboard_tags()).is_some() && !entity.is_dead()
            })
            .map(|entity| Self {
                target: Target {
                    id: entity_id(&entity),
                    position: point(entity.get_position()),
                },
                body: Body::StandIn(entity),
            });
        players.chain(stand_ins).collect()
    }

    pub async fn receive(
        &self,
        fighters: &Fighters,
        enemy: &str,
        attack: &Attack,
        from: Point,
        now: Tick,
    ) {
        match &self.body {
            Body::Player(player) => fighters.receive(player, enemy, attack, from, now).await,
            Body::StandIn(entity) => {
                let Some(living) = entity.as_living() else {
                    return;
                };
                level_link::tell(ToLevel::Attacked {
                    victim: self.target.id,
                    enemy: enemy.to_owned(),
                })
                .await;
                living.set_no_damage_ticks(0);
                living.damage(attack.damage, DamageType::MobAttack).await;
            }
        }
    }
}
