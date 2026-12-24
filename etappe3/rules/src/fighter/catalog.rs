use super::{ComboStep, Dash, FighterProfile, StaminaProfile, Weapon};

/// The balanced weapon. Twelve ticks match the charge display of an iron sword.
pub const KEEL_BLADE: Weapon = Weapon {
    steps: &[
        ComboStep {
            damage: 5.0,
            knockback: 0.3,
        },
        ComboStep {
            damage: 6.0,
            knockback: 0.3,
        },
        ComboStep {
            damage: 10.0,
            knockback: 1.4,
        },
    ],
    recovery: 12,
    chain_window: 14,
};

/// Start values for trying out how it feels.
pub const FIRST_FIGHTER: FighterProfile = FighterProfile {
    weapon: KEEL_BLADE,
    stamina: StaminaProfile {
        max: 100.0,
        per_tick: 1.0,
        pause_after_use: 15,
    },
    dash: Dash {
        speed: 0.9,
        lift: 0.15,
    },
    dodge_cost: 35.0,
    dodge_cooldown: 12,
    evade_time: 8,
    evade_refund: 20.0,
    opening_time: 40,
    opening_bonus: 1.5,
    early_tolerance: 2,
    mercy_time: 10,
};
