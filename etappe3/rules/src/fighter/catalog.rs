use super::{Dash, FighterProfile, StaminaProfile, Surge};
use crate::geometry::Shape;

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
    surge: Surge {
        shape: Shape::Cone {
            length: 5.0,
            degrees: 120.0,
        },
        damage: 8.0,
        knockback: 1.1,
        cost: 40.0,
        cooldown: 120,
        recovery: 8,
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
