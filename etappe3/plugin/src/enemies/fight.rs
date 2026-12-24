use std::{collections::HashSet, sync::Arc};

use combat_rules::enemy::{Description, Enemy, Group, Target};
use pumpkin_plugin_api::LivingEntity;

use super::{body::set_full_health, warning::Warning};

/// One enemy together with its current fight. Targets are entity ids of players.
pub struct Fight {
    pub enemy: Enemy<i32>,
    pub warnings: Vec<Warning>,
    pub shown_health: Option<f32>,
    /// Whether the wave of a player is being dealt right now.
    pub is_being_hit: bool,
    group: Option<Group>,
    members: HashSet<i32>,
}

impl Fight {
    pub fn new(description: Arc<Description>) -> Self {
        Self {
            enemy: Enemy::new(description),
            warnings: Vec::new(),
            shown_health: None,
            is_being_hit: false,
            group: None,
            members: HashSet::new(),
        }
    }

    /// The first announcement or step towards a player starts the fight with everybody nearby.
    pub fn begin(&mut self, body: &LivingEntity, nearby: &[Target<i32>]) {
        let Some(scaling) = self
            .enemy
            .description()
            .group
            .filter(|_| self.group.is_none())
        else {
            return;
        };
        self.members = nearby.iter().map(|target| target.id).collect();
        let group = Group::new(scaling, self.enemy.description().health, self.members.len());
        set_full_health(body, group.full_health());
        body.set_health(group.full_health() as f32);
        self.group = Some(group);
    }

    /// Whoever dies, leaves or runs away is out for the rest of the fight.
    pub fn count_dropouts(&mut self, body: &LivingEntity, nearby: &[Target<i32>]) {
        let Some(group) = &mut self.group else { return };
        self.members
            .retain(|member| nearby.iter().any(|target| target.id == *member));
        if self.members.len() >= group.players() || self.members.is_empty() {
            return;
        }
        let left = group.shrink_to(self.members.len(), f64::from(body.get_health()));
        body.set_health(left as f32);
        set_full_health(body, group.full_health());
    }

    pub fn reset(&mut self, body: &LivingEntity) {
        self.group = None;
        self.members.clear();
        let health = self.enemy.description().health;
        set_full_health(body, health);
        body.set_health(health as f32);
    }
}
