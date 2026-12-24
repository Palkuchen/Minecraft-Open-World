use super::GroupScaling;

/// Health of a boss for the group that started the fight.
#[derive(Clone, Copy, Debug)]
pub struct Group {
    scaling: GroupScaling,
    base_health: f64,
    players: usize,
}

impl Group {
    pub const fn new(scaling: GroupScaling, base_health: f64, players: usize) -> Self {
        Self {
            scaling,
            base_health,
            players,
        }
    }

    pub const fn players(&self) -> usize {
        self.players
    }

    pub fn full_health(&self) -> f64 {
        let extra = self.players.saturating_sub(self.scaling.players) as f64;
        self.base_health * (1.0 + self.scaling.health_per_extra_player * extra)
    }

    /// Somebody dropped out. Nobody can join later. Returns what is left of the given health, so
    /// that the share of the full health stays the same.
    pub fn shrink_to(&mut self, players: usize, health: f64) -> f64 {
        if players == 0 || players >= self.players {
            return health;
        }
        let share = health / self.full_health();
        self.players = players;
        share * self.full_health()
    }
}
