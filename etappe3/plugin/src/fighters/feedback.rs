use pumpkin_plugin_api::{
    Player,
    host::sounds::{Sound, SoundCategory},
    particles::Particle,
};

const VOLUME: f32 = 0.8;
const NORMAL_PITCH: f32 = 1.0;
const PITCH_PER_STEP: f32 = 0.2;
const CLOUD_SPREAD: (f64, f64, f64) = (0.2, 0.1, 0.2);
const CLOUD_SPEED: f32 = 0.03;
const CLOUD_PARTICLES: i32 = 10;
const SPARK_PARTICLES: i32 = 14;
const CHEST_HEIGHT: f64 = 1.0;

/// The pitch rises with the combo, so the rhythm can be heard. Heavy weapons sound deeper.
pub fn strike(player: &Player, step: usize, is_finisher: bool, weapon_pitch: f32) {
    let pitch = PITCH_PER_STEP.mul_add(step as f32, weapon_pitch);
    play(player, Sound::BlockNoteBlockBass, pitch);
    if is_finisher {
        play(player, Sound::EntityPlayerAttackCrit, NORMAL_PITCH);
    }
}

pub fn dash(player: &Player) {
    play(player, Sound::EntityBreezeJump, NORMAL_PITCH);
    player.get_world().spawn_particle(
        Particle::Cloud,
        player.get_position(),
        CLOUD_SPREAD,
        CLOUD_SPEED,
        CLOUD_PARTICLES,
    );
}

pub fn exhausted(player: &Player) {
    play(player, Sound::BlockWoolHit, NORMAL_PITCH);
}

pub fn evaded(player: &Player) {
    play(player, Sound::BlockAmethystBlockChime, NORMAL_PITCH);
    let (x, y, z) = player.get_position();
    player.get_world().spawn_particle(
        Particle::EndRod,
        (x, y + CHEST_HEIGHT, z),
        CLOUD_SPREAD,
        CLOUD_SPEED,
        SPARK_PARTICLES,
    );
}

fn play(player: &Player, sound: Sound, pitch: f32) {
    let place = player.get_position();
    player
        .get_world()
        .play_sound(sound, SoundCategory::Players, place, VOLUME, pitch);
}
