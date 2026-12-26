use combat_rules::{
    Tick,
    enemy::Attack,
    fighter::{Defence, Dodge, Strike, Surge, SurgeOutcome},
    geometry::{Area, Direction, Point},
};
use plugin_messages::ToLevel;
use pumpkin_plugin_api::{DamageType, Player};

use super::{Blow, Fighters, feedback};
use crate::{
    convert::{player_entity_id, point},
    level_link,
};

const HIT_LIFT: f64 = 0.25;

impl Fighters {
    /// Asks the rules about a strike at an entity. Returns whether it may go on.
    pub fn strike(&self, player: &Player, target: i32, now: Tick) -> bool {
        let strike = self.with(player, |combatant| {
            combatant.last_attack = now;
            combatant.blow = None;
            let strike = combatant.fighter.strike(now);
            if let Strike::Lands {
                damage, knockback, ..
            } = strike
            {
                combatant.blow = Some(Blow {
                    target,
                    damage,
                    knockback,
                    has_pushed: false,
                });
            }
            strike
        });
        let Strike::Lands { step, finisher, .. } = strike else {
            return false;
        };
        let pitch = self.with(player, |combatant| combatant.fighter.weapon().pitch);
        feedback::strike(player, step, finisher, pitch);
        true
    }

    pub fn dodge(&self, player: &Player, now: Tick) {
        let yaw = f64::from(player.get_yaw());
        let (dodge, direction) = self.with(player, |combatant| {
            (combatant.fighter.dodge(now), combatant.keys.direction(yaw))
        });
        match dodge {
            Dodge::Dashes(dash) => {
                push(player, direction, dash.speed, dash.lift);
                feedback::dash(player);
            }
            Dodge::Exhausted => feedback::exhausted(player),
            Dodge::OnCooldown => {}
        }
    }

    /// The area and strength of a wave in the direction the player looks.
    pub fn surge(&self, player: &Player, now: Tick) -> Option<(Area, Surge)> {
        match self.with(player, |combatant| combatant.fighter.surge(now)) {
            SurgeOutcome::Bursts { surge, .. } => {
                let area = Area {
                    shape: surge.shape,
                    origin: point(player.get_position()),
                    facing: Direction::from_yaw(player.get_yaw().into()),
                };
                feedback::surge(player, &area);
                for look in self.armory().looks() {
                    player.set_item_cooldown(look, surge.cooldown as i32);
                }
                Some((area, surge))
            }
            SurgeOutcome::Exhausted => {
                feedback::exhausted(player);
                None
            }
            SurgeOutcome::OnCooldown => None,
        }
    }

    /// An announced attack reaches the player.
    pub async fn receive(
        &self,
        player: &Player,
        enemy: &str,
        attack: &Attack,
        from: Point,
        now: Tick,
    ) {
        match self.with(player, |combatant| combatant.fighter.defend(now)) {
            Defence::Evaded => feedback::evaded(player),
            Defence::Spared => {}
            Defence::Hit => {
                self.with(player, |combatant| {
                    combatant.hit_by = Some(enemy.to_owned())
                });
                let is_explained = level_link::tell(ToLevel::Attacked {
                    victim: player_entity_id(player),
                    enemy: enemy.to_owned(),
                })
                .await;
                self.with(player, |combatant| {
                    combatant.is_death_explained = is_explained;
                });
                if let Some(living) = player.as_entity().as_living() {
                    // The rules already decided about a pause between hits.
                    living.set_no_damage_ticks(0);
                }
                player.damage(attack.damage, DamageType::MobAttack).await;
                self.with(player, |combatant| combatant.hit_by = None);
                let away = Direction::between(from, point(player.get_position()));
                if let Some(away) = away.filter(|_| player.get_health() > 0.0) {
                    push(player, away, attack.knockback, HIT_LIFT);
                }
            }
        }
    }
}

fn push(player: &Player, direction: Direction, speed: f64, lift: f64) {
    player.set_velocity((direction.x * speed, lift, direction.z * speed));
}
