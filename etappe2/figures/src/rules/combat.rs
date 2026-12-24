//! Remembers the last hits of a figure and whether it is fighting. Time is counted in ticks.

use std::collections::VecDeque;

use crate::death::Hit;

const TICKS_PER_SECOND: u64 = 20;
const REMEMBERED_HITS: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CombatRules {
    /// How long after the last hit, given or taken, a figure still counts as fighting.
    pub combat_ticks: u64,
    /// How long a figure stays in the world after its connection broke during a fight.
    pub linger_ticks: u64,
}

impl Default for CombatRules {
    fn default() -> Self {
        Self {
            combat_ticks: 10 * TICKS_PER_SECOND,
            linger_ticks: 10 * TICKS_PER_SECOND,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct HitTaken {
    pub tick: u64,
    pub damage: f32,
    pub health_before: f32,
    pub kind: String,
    pub attacker: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct CombatLog {
    last_action: Option<u64>,
    hits: VecDeque<HitTaken>,
}

impl CombatLog {
    pub fn hit_given(&mut self, tick: u64) {
        self.last_action = Some(tick);
    }

    pub fn hit_taken(&mut self, hit: HitTaken) {
        self.last_action = Some(hit.tick);
        if self.hits.len() == REMEMBERED_HITS {
            self.hits.pop_front();
        }
        self.hits.push_back(hit);
    }

    /// The game reports the attacker separately, right after the hit itself.
    pub fn name_attacker(&mut self, name: String) {
        if let Some(hit) = self.hits.back_mut() {
            hit.attacker = Some(name);
        }
    }

    #[must_use]
    pub fn is_fighting(&self, tick: u64, rules: CombatRules) -> bool {
        self.last_action
            .is_some_and(|last| tick.saturating_sub(last) < rules.combat_ticks)
    }

    #[must_use]
    pub fn last_hit(&self) -> Option<&HitTaken> {
        self.hits.back()
    }

    #[must_use]
    pub fn hits_before(&self, tick: u64) -> Vec<Hit> {
        self.hits
            .iter()
            .map(|hit| Hit {
                seconds_before_death: tick.saturating_sub(hit.tick) as f32
                    / TICKS_PER_SECOND as f32,
                damage: hit.damage,
                health_before: hit.health_before,
                kind: hit.kind.clone(),
                attacker: hit.attacker.clone(),
            })
            .collect()
    }
}
