use combat_rules::{
    fighter::Surge,
    geometry::{Area, Direction},
};
use pumpkin_plugin_api::{
    DamageType,
    world::{Entity, World},
};

use super::keeper::Enemies;
use crate::convert::point;

const LIFT: f64 = 0.25;

impl Enemies {
    /// The wave of a player reaches every enemy in the area.
    /// Returns whether it reached anybody.
    pub async fn receive_surge(&self, world: &World, area: &Area, surge: &Surge) -> bool {
        let mut has_reached = false;
        for id in self.known_ids() {
            let reached = world
                .get_entity_by_id(id)
                .filter(|body| !body.is_dead() && area.contains(point(body.get_position())));
            if let Some(body) = reached {
                self.mark_hit(id, true);
                deal(&body, area, surge, self.push_share(id)).await;
                self.mark_hit(id, false);
                has_reached = true;
            }
        }
        has_reached
    }
}

async fn deal(body: &Entity, area: &Area, surge: &Surge, push_share: f64) {
    let Some(living) = body.as_living() else {
        return;
    };
    living.set_no_damage_ticks(0);
    living.damage(surge.damage, DamageType::PlayerAttack).await;
    let away = Direction::between(area.origin, point(body.get_position())).unwrap_or(area.facing);
    let speed = surge.knockback * push_share;
    if speed > 0.0 {
        body.set_velocity((away.x * speed, LIFT * push_share, away.z * speed));
    }
}
