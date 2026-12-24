use serde::Deserialize;
use thiserror::Error;

use crate::Tick;

/// One weapon, read from a file in `etappe3/weapons`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Weapon {
    /// Shown to players.
    pub name: String,
    /// Minecraft item that lends its looks. The rules do not use it.
    pub look: String,
    pub hint: String,
    /// How far a strike goes, in blocks. The server and the client check it.
    pub reach: f64,
    /// Time until the next strike counts.
    pub recovery: Tick,
    /// How long after the recovery the combo can still be continued.
    pub chain_window: Tick,
    /// Stamina for one dodge with this weapon in the hand.
    pub dodge_cost: f64,
    /// Pitch of the first strike. The rules do not use it.
    pub pitch: f32,
    pub steps: Vec<ComboStep>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ComboStep {
    pub damage: f32,
    /// Multiplies the usual push of a hit.
    pub knockback: f64,
}

#[derive(Debug, Error)]
pub enum WeaponError {
    #[error("not a valid weapon: {0}")]
    Syntax(#[from] toml::de::Error),
    #[error("reach, recovery and pitch must be positive, chain window and dodge cost not negative")]
    Values,
    #[error("the combo needs steps with positive damage and no negative knockback")]
    Steps,
}

impl Weapon {
    pub fn parse(text: &str) -> Result<Self, WeaponError> {
        let weapon: Self = toml::from_str(text)?;
        weapon.check()?;
        Ok(weapon)
    }

    fn check(&self) -> Result<(), WeaponError> {
        let has_positive = self.reach > 0.0 && self.recovery > 0 && self.pitch > 0.0;
        if !has_positive || self.chain_window < 0 || self.dodge_cost < 0.0 {
            return Err(WeaponError::Values);
        }
        let is_usable = |step: &ComboStep| step.damage > 0.0 && step.knockback >= 0.0;
        if self.steps.is_empty() || !self.steps.iter().all(is_usable) {
            return Err(WeaponError::Steps);
        }
        Ok(())
    }
}
