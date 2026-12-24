use std::sync::Arc;

use super::{ComboStep, Dash, Stamina, StaminaProfile, Surge, Weapon};
use crate::Tick;

#[derive(Clone, Copy, Debug)]
pub struct FighterProfile {
    pub stamina: StaminaProfile,
    pub dash: Dash,
    pub surge: Surge,
    pub dodge_cooldown: Tick,
    /// Time until a newly drawn weapon can strike.
    pub draw_time: Tick,
    /// During this time after a dodge no hit counts.
    pub evade_time: Tick,
    pub evade_refund: f64,
    /// After an evaded hit, the next strike within this time is stronger.
    pub opening_time: Tick,
    pub opening_bonus: f32,
    /// Strikes this much too early still count, because the ping varies.
    pub early_tolerance: Tick,
    /// After a hit no second one counts for this long.
    pub mercy_time: Tick,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Strike {
    Lands {
        step: usize,
        damage: f32,
        knockback: f64,
        finisher: bool,
        used_opening: bool,
    },
    /// The combo starts over, but waiting does not take longer.
    TooEarly,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Dodge {
    Dashes(Dash),
    OnCooldown,
    Exhausted,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Defence {
    Hit,
    Evaded,
    Spared,
}

/// Everything a display may show.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Status {
    pub stamina: f64,
    pub can_dodge: bool,
    /// How many strikes of the running combo have landed.
    pub combo: usize,
    pub combo_length: usize,
    pub has_opening: bool,
}

#[derive(Clone, Debug)]
pub struct Fighter {
    pub(super) weapon: Arc<Weapon>,
    pub(super) profile: FighterProfile,
    pub(super) stamina: Stamina,
    pub(super) next_step: usize,
    pub(super) ready_at: Tick,
    pub(super) chain_until: Tick,
    pub(super) surge_ready_at: Tick,
    dodge_ready_at: Tick,
    evades_until: Tick,
    dodge_paid_off: bool,
    opening_until: Tick,
    mercy_until: Tick,
}

impl Fighter {
    pub const fn new(profile: FighterProfile, weapon: Arc<Weapon>) -> Self {
        Self {
            weapon,
            profile,
            stamina: Stamina::full(profile.stamina),
            next_step: 0,
            ready_at: 0,
            chain_until: 0,
            surge_ready_at: 0,
            dodge_ready_at: 0,
            evades_until: 0,
            dodge_paid_off: false,
            opening_until: 0,
            mercy_until: 0,
        }
    }

    pub const fn weapon(&self) -> &Arc<Weapon> {
        &self.weapon
    }

    /// Drawing another weapon ends the combo and the opening, and never saves waiting time.
    pub fn draw(&mut self, now: Tick, weapon: Arc<Weapon>) {
        self.weapon = weapon;
        self.next_step = 0;
        self.opening_until = now;
        self.ready_at = self.ready_at.max(now + self.profile.draw_time);
    }

    /// The figure hits an enemy with its weapon.
    pub fn strike(&mut self, now: Tick) -> Strike {
        if self.is_early(now) {
            self.next_step = 0;
            return Strike::TooEarly;
        }
        let step = self.current_step(now);
        let ComboStep { damage, knockback } = self.weapon.steps[step];
        let (bonus, used_opening) = self.use_opening(now);
        self.next_step = (step + 1) % self.weapon.steps.len();
        self.recover(now);
        Strike::Lands {
            step,
            damage: damage * bonus,
            knockback,
            finisher: self.next_step == 0,
            used_opening,
        }
    }

    /// The figure swings at the air. That costs time but keeps the combo.
    pub fn miss(&mut self, now: Tick) {
        if !self.is_early(now) {
            self.next_step = self.current_step(now);
            self.recover(now);
        }
    }

    pub fn dodge(&mut self, now: Tick) -> Dodge {
        if now < self.dodge_ready_at {
            return Dodge::OnCooldown;
        }
        if !self.stamina.spend(now, self.weapon.dodge_cost) {
            return Dodge::Exhausted;
        }
        self.dodge_ready_at = now + self.profile.dodge_cooldown;
        self.evades_until = now + self.profile.evade_time;
        self.dodge_paid_off = false;
        Dodge::Dashes(self.profile.dash)
    }

    /// An enemy attack reaches the figure.
    pub fn defend(&mut self, now: Tick) -> Defence {
        if now < self.evades_until {
            if !std::mem::replace(&mut self.dodge_paid_off, true) {
                self.stamina.give(now, self.profile.evade_refund);
                self.opening_until = now + self.profile.opening_time;
            }
            return Defence::Evaded;
        }
        if now < self.mercy_until {
            return Defence::Spared;
        }
        self.mercy_until = now + self.profile.mercy_time;
        Defence::Hit
    }

    pub fn status(&self, now: Tick) -> Status {
        Status {
            stamina: self.stamina.fraction(now),
            can_dodge: now >= self.dodge_ready_at
                && self.stamina.amount(now) >= self.weapon.dodge_cost,
            combo: self.current_step(now),
            combo_length: self.weapon.steps.len(),
            has_opening: now < self.opening_until,
        }
    }

    /// Returns the factor for the damage and whether there was an opening.
    pub(super) const fn use_opening(&mut self, now: Tick) -> (f32, bool) {
        if now >= self.opening_until {
            return (1.0, false);
        }
        self.opening_until = now;
        (self.profile.opening_bonus, true)
    }

    const fn is_early(&self, now: Tick) -> bool {
        now + self.profile.early_tolerance < self.ready_at
    }

    pub(super) const fn current_step(&self, now: Tick) -> usize {
        if now <= self.chain_until {
            self.next_step
        } else {
            0
        }
    }

    /// Counts from the regular time, so tolerated early strikes never add up to a faster weapon.
    fn recover(&mut self, now: Tick) {
        self.ready_at = now.max(self.ready_at) + self.weapon.recovery;
        self.chain_until = self.ready_at + self.weapon.chain_window;
    }
}
