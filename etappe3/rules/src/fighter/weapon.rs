use crate::Tick;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ComboStep {
    pub damage: f32,
    /// Multiplies the usual push of a hit.
    pub knockback: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Weapon {
    pub steps: &'static [ComboStep],
    /// Time until the next strike counts.
    pub recovery: Tick,
    /// How long after the recovery the combo can still be continued.
    pub chain_window: Tick,
}
