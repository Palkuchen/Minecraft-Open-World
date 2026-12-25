use combat_rules::{
    enemy::Attack,
    geometry::{Area, Point},
};
use pumpkin_plugin_api::{host::sounds::SoundCategory, particles::Particle, world::World};

use crate::convert::position;

const VOLUME: f32 = 1.2;
const PITCH: f32 = 1.0;
const STILL: (f64, f64, f64) = (0.0, 0.0, 0.0);

pub fn announce(world: &World, attack: &Attack, areas: &[Area]) {
    play(world, &attack.warning_sound, areas);
}

pub fn strike(world: &World, attack: &Attack, areas: &[Area]) {
    play(world, &attack.strike_sound, areas);
    for point in areas.iter().flat_map(Area::outline) {
        world.spawn_particle(Particle::Crit, position(point), STILL, 0.0, 1);
    }
}

fn play(world: &World, sound: &str, areas: &[Area]) {
    for area in areas {
        play_at(world, sound, area.origin);
    }
}

pub fn play_at(world: &World, sound: &str, place: Point) {
    world.play_custom_sound(
        sound,
        SoundCategory::Hostile,
        position(place),
        VOLUME,
        PITCH,
    );
}
