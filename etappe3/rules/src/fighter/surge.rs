use super::Fighter;
use crate::{Tick, geometry::Shape};

/// The ability in the slot for attack or help: a wave that hits everything in front of the figure.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surge {
    /// Starts at the figure and points where it looks.
    pub shape: Shape,
    pub damage: f32,
    /// Push away from the figure, in blocks per tick.
    pub knockback: f64,
    pub cost: f64,
    pub cooldown: Tick,
    /// Time until the weapon can strike again. A running combo waits for it.
    pub recovery: Tick,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SurgeOutcome {
    /// The damage already contains the bonus of an opening.
    Bursts {
        surge: Surge,
        used_opening: bool,
    },
    OnCooldown,
    Exhausted,
}

impl Fighter {
    pub fn surge(&mut self, now: Tick) -> SurgeOutcome {
        let surge = self.profile.surge;
        if now < self.surge_ready_at {
            return SurgeOutcome::OnCooldown;
        }
        if !self.stamina.spend(now, surge.cost) {
            return SurgeOutcome::Exhausted;
        }
        self.surge_ready_at = now + surge.cooldown;
        let (bonus, used_opening) = self.use_opening(now);
        self.next_step = self.current_step(now);
        self.ready_at = self.ready_at.max(now + surge.recovery);
        self.chain_until = self.ready_at + self.weapon.chain_window;
        SurgeOutcome::Bursts {
            surge: Surge {
                damage: surge.damage * bonus,
                ..surge
            },
            used_opening,
        }
    }
}
