use enemy_rules::area::Area;
use pumpkin_plugin_api::{
    host::sounds::{Sound, SoundCategory},
    particles::Particle,
    world::World,
};

use crate::arena::position;

const VOLUME: f32 = 1.0;
const PITCH: f32 = 1.0;
const PARTICLES_PER_STRIKE: i32 = 12;
/// Particles scatter normally around the centre, so half the radius fills the area.
const SPREAD: f64 = 0.5;

pub fn play_announcement(world: &World, area: &Area) {
    play(world, area, Sound::EntityWardenSonicCharge);
}

pub fn play_strike(world: &World, area: &Area) {
    play(world, area, Sound::ItemMaceSmashGroundHeavy);
    let spread = area.radius * SPREAD;
    world.spawn_particle(
        Particle::Explosion,
        position(area.center),
        (spread, 0.0, spread),
        0.0,
        PARTICLES_PER_STRIKE,
    );
}

fn play(world: &World, area: &Area, sound: Sound) {
    let center = position(area.center);
    world.play_sound(sound, SoundCategory::Hostile, center, VOLUME, PITCH);
}
