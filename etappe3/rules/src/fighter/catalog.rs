use super::{Dash, FighterProfile, StaminaProfile};

/// Start values for trying out how it feels.
pub const FIRST_FIGHTER: FighterProfile = FighterProfile {
    stamina: StaminaProfile {
        max: 100.0,
        per_tick: 1.0,
        pause_after_use: 15,
    },
    dash: Dash {
        speed: 0.9,
        lift: 0.15,
    },
    dodge_cooldown: 12,
    draw_time: 12,
    evade_time: 8,
    evade_refund: 20.0,
    opening_time: 40,
    opening_bonus: 1.5,
    early_tolerance: 2,
    mercy_time: 10,
};
