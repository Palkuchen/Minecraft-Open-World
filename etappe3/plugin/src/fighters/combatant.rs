use std::sync::Arc;

use combat_rules::{
    Tick,
    fighter::{FIRST_FIGHTER, Fighter, MoveKeys, Weapon},
};

/// A strike the rules allowed. Pumpkin then runs its usual attack with these values.
#[derive(Clone, Copy)]
pub struct Blow {
    pub target: i32,
    pub damage: f32,
    pub knockback: f64,
    pub has_pushed: bool,
}

/// A player together with what the server has to remember between events.
pub struct Combatant {
    pub fighter: Fighter,
    pub entity_id: i32,
    pub keys: MoveKeys,
    pub is_sneaking: bool,
    pub blow: Option<Blow>,
    pub last_attack: Tick,
    pub open_swing: Option<Tick>,
    /// The name of the enemy whose hit is being dealt right now.
    pub hit_by: Option<String>,
    /// The level plugin already knows who dealt that hit.
    pub is_death_explained: bool,
    /// How far a retreat from a boss is, from 0 to 1.
    pub retreat: Option<f64>,
    pub shown: Option<(String, Tick)>,
}

impl Combatant {
    pub const fn new(entity_id: i32, weapon: Arc<Weapon>) -> Self {
        Self {
            fighter: Fighter::new(FIRST_FIGHTER, weapon),
            entity_id,
            keys: MoveKeys {
                forward: false,
                backward: false,
                left: false,
                right: false,
            },
            is_sneaking: false,
            blow: None,
            last_attack: 0,
            open_swing: None,
            hit_by: None,
            is_death_explained: false,
            retreat: None,
            shown: None,
        }
    }

    /// The client reports every swing, also those that hit. Only a swing without an attack in
    /// the same moment is a miss.
    pub fn settle_swing(&mut self, now: Tick) {
        if let Some(swung_at) = self.open_swing.take_if(|swung_at| *swung_at < now)
            && (swung_at - self.last_attack).abs() > 1
        {
            self.fighter.miss(swung_at);
        }
    }
}
