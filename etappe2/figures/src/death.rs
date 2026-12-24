//! What is recorded about a death, and what a new figure may keep.

use serde::{Deserialize, Serialize};

use crate::{item::SlotItem, rules::lag::TickReport, state::Belongings};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeathReport {
    pub cause: String,
    pub killer: Option<String>,
    pub disconnected: bool,
    pub ping_ms: u32,
    pub ticks: TickReport,
    pub hits: Vec<Hit>,
    pub place: (f64, f64, f64),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Hit {
    pub seconds_before_death: f32,
    pub damage: f32,
    pub health_before: f32,
    pub kind: String,
    pub attacker: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Loss {
    Lost,
    Kept,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeathRules {
    pub money: Loss,
    pub storage: Loss,
}

impl Default for DeathRules {
    fn default() -> Self {
        Self {
            money: Loss::Lost,
            storage: Loss::Lost,
        }
    }
}

/// What the next figure of the same account starts with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Heritage {
    pub money: u64,
    pub storage: Vec<SlotItem>,
}

impl DeathRules {
    /// Splits the belongings, so that nothing is both lost and inherited.
    #[must_use]
    pub fn settle(self, mut belongings: Belongings) -> (Belongings, Heritage) {
        let mut heritage = Heritage::default();
        if self.money == Loss::Kept {
            heritage.money = std::mem::take(&mut belongings.money);
        }
        if self.storage == Loss::Kept {
            heritage.storage = std::mem::take(&mut belongings.storage);
        }
        (belongings, heritage)
    }
}
