use handover::snapshot::Effect;
use pumpkin_plugin_api::host::status_effect::{StatusEffectInstance, StatusEffectType as Kind};

const KINDS: [Kind; 39] = [
    Kind::Speed,
    Kind::Slowness,
    Kind::Haste,
    Kind::MiningFatigue,
    Kind::Strength,
    Kind::InstantHealth,
    Kind::InstantDamage,
    Kind::JumpBoost,
    Kind::Nausea,
    Kind::Regeneration,
    Kind::Resistance,
    Kind::FireResistance,
    Kind::WaterBreathing,
    Kind::Invisibility,
    Kind::Blindness,
    Kind::NightVision,
    Kind::Hunger,
    Kind::Weakness,
    Kind::Poison,
    Kind::Wither,
    Kind::HealthBoost,
    Kind::Absorption,
    Kind::Saturation,
    Kind::Glowing,
    Kind::Levitation,
    Kind::Luck,
    Kind::Unluck,
    Kind::SlowFalling,
    Kind::ConduitPower,
    Kind::DolphinsGrace,
    Kind::BadOmen,
    Kind::HeroOfTheVillage,
    Kind::Darkness,
    Kind::TrialOmen,
    Kind::RaidOmen,
    Kind::WindCharged,
    Kind::Weaving,
    Kind::Oozing,
    Kind::Infested,
];

pub fn capture_effect(effect: &StatusEffectInstance) -> Effect {
    Effect {
        kind: name(effect.effect_type),
        duration: effect.duration,
        amplifier: effect.amplifier,
        ambient: effect.ambient,
        show_particles: effect.show_particles,
        show_icon: effect.show_icon,
    }
}

pub fn restore_effect(effect: &Effect) -> Option<StatusEffectInstance> {
    let effect_type = KINDS.into_iter().find(|kind| name(*kind) == effect.kind)?;
    Some(StatusEffectInstance {
        effect_type,
        duration: effect.duration,
        amplifier: effect.amplifier,
        ambient: effect.ambient,
        show_particles: effect.show_particles,
        show_icon: effect.show_icon,
    })
}

fn name(kind: Kind) -> String {
    format!("{kind:?}")
}
