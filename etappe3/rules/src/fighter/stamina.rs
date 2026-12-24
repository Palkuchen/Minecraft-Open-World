use crate::Tick;

#[derive(Clone, Copy, Debug)]
pub struct StaminaProfile {
    pub max: f64,
    pub per_tick: f64,
    pub pause_after_use: Tick,
}

/// Refills by itself, so nobody has to update it every tick.
#[derive(Clone, Copy, Debug)]
pub struct Stamina {
    profile: StaminaProfile,
    stored: f64,
    refills_from: Tick,
}

impl Stamina {
    pub const fn full(profile: StaminaProfile) -> Self {
        Self {
            profile,
            stored: profile.max,
            refills_from: 0,
        }
    }

    pub fn amount(&self, now: Tick) -> f64 {
        let refilled = (now - self.refills_from).max(0) as f64 * self.profile.per_tick;
        (self.stored + refilled).min(self.profile.max)
    }

    pub fn fraction(&self, now: Tick) -> f64 {
        self.amount(now) / self.profile.max
    }

    /// Takes the cost, or changes nothing when there is too little.
    pub fn spend(&mut self, now: Tick, cost: f64) -> bool {
        let left = self.amount(now) - cost;
        if left < 0.0 {
            return false;
        }
        self.stored = left;
        self.refills_from = now + self.profile.pause_after_use;
        true
    }

    pub fn give(&mut self, now: Tick, amount: f64) {
        self.stored = (self.amount(now) + amount).min(self.profile.max);
        self.refills_from = self.refills_from.max(now);
    }
}
