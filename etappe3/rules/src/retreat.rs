use crate::Tick;

/// Leaving a boss fight. Standing at the exit fills it up, everywhere else it drains as fast, so
/// a player who has to dodge does not start over.
#[derive(Clone, Copy, Debug)]
pub struct Retreat {
    needed: Tick,
    gathered: Tick,
    updated_at: Tick,
}

impl Retreat {
    pub const fn new(now: Tick, needed: Tick) -> Self {
        Self {
            needed,
            gathered: 0,
            updated_at: now,
        }
    }

    /// The time since the last call counts for where the player is now.
    pub fn update(&mut self, now: Tick, is_at_exit: bool) {
        let passed = now - self.updated_at;
        let change = if is_at_exit { passed } else { -passed };
        self.gathered = (self.gathered + change).clamp(0, self.needed);
        self.updated_at = now;
    }

    /// From 0 to 1. The player may leave at 1.
    pub fn progress(&self) -> f64 {
        self.gathered as f64 / self.needed as f64
    }

    pub const fn is_done(&self) -> bool {
        self.gathered >= self.needed
    }
}
