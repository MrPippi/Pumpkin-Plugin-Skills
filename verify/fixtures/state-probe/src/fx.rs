//! `/probe fx <action>`: one sound or particle call each, at places measured from the player.

use pumpkin_plugin_api::{
    Player, Server,
    host::sounds::{Sound, SoundCategory},
    particles::Particle,
};

/// A resource pack sound no client has: only the packet can be checked.
const CUSTOM_SOUND: &str = "probe:hello";
/// Further than any sound carries and further than the client's view distance.
const FAR: f64 = 1000.0;
const SPREAD: (f64, f64, f64) = (0.25, 0.5, 0.75);
const NO_SPREAD: (f64, f64, f64) = (0.0, 0.0, 0.0);

const DUST_RED: u32 = 0x00FF_0000;

/// The extra data of a dust particle as the Java protocol writes it: colour as RGB, then size.
fn dust(rgb: u32, scale: f32) -> Vec<u8> {
    [rgb.to_be_bytes(), scale.to_be_bytes()].concat()
}

#[derive(Clone, Copy)]
pub enum Fx {
    Ding,
    DingAt,
    Bell,
    BellFar,
    Custom,
    WorldCustom,
    Stop,
    StopOne,
    StopCustom,
    StopAll,
    Spark,
    Ring,
    RingFar,
    RingNone,
    Dust,
    Raw,
    DustRaw,
    Seed,
    EntitySound,
    Sounds,
}

pub fn run(fx: Fx, player: &Player, server: &Server) -> String {
    let (x, y, z) = player.get_position();
    let here = (x, y, z);
    let above = (x, y + 2.0, z);
    let far = (x + FAR, y, z);
    let world = player.get_world();
    match fx {
        Fx::Ding => player.play_sound(Sound::EntityExperienceOrbPickup, SoundCategory::Players, 1.0, 1.0),
        Fx::DingAt => player.play_sound_at(above, Sound::BlockAnvilLand, SoundCategory::Blocks, 0.5, 2.0),
        Fx::Bell => world.play_sound(Sound::BlockNoteBlockPling, SoundCategory::Records, here, 1.0, 0.5),
        Fx::BellFar => world.play_sound(Sound::BlockNoteBlockPling, SoundCategory::Records, far, 1.0, 0.5),
        Fx::Custom => player.play_custom_sound(CUSTOM_SOUND, SoundCategory::Master, 1.0, 1.0),
        Fx::WorldCustom => world.play_custom_sound(CUSTOM_SOUND, SoundCategory::Master, here, 1.0, 1.0),
        Fx::Stop => player.stop_sound(None, None),
        Fx::StopOne => player.stop_sound(Some(Sound::BlockNoteBlockPling), Some(SoundCategory::Records)),
        Fx::StopCustom => player.stop_custom_sound(Some(CUSTOM_SOUND), None),
        Fx::StopAll => player.stop_all_sounds(),
        Fx::Spark => player.spawn_particles(Particle::Flame, above, 7, SPREAD, 0.1),
        Fx::Ring => world.spawn_particle(Particle::HappyVillager, above, SPREAD, 0.1, 9),
        Fx::RingFar => world.spawn_particle(Particle::HappyVillager, far, SPREAD, 0.1, 9),
        Fx::RingNone => world.spawn_particle(Particle::HappyVillager, above, NO_SPREAD, 0.0, 0),
        // Dust needs a colour and a size, which this call has no argument for.
        Fx::Dust => world.spawn_particle(Particle::Dust, above, NO_SPREAD, 0.0, 5),
        Fx::Raw => world.spawn_particle_raw(Particle::Flame, true, above, NO_SPREAD, 0.0, 2, &[]),
        Fx::DustRaw => world.spawn_particle_raw(Particle::Dust, false, above, NO_SPREAD, 0.0, 3, &dust(DUST_RED, 1.0)),
        Fx::Seed => world.play_sound_with_seed(Sound::EntityPlayerLevelup, SoundCategory::Players, here, 1.0, 1.0, 42),
        Fx::EntitySound => {
            // The entity id is `u32` here and `i32` there.
            player.play_entity_sound(player.as_entity().get_id() as i32, Sound::EntityPlayerLevelup, SoundCategory::Players, 1.0, 1.0, 7);
        }
        Fx::Sounds => {
            let sounds = server.list_sounds();
            let pling = sounds.iter().find(|sound| sound.name.ends_with("note_block.pling")).map(|sound| sound.name.clone());
            return format!("{} sounds, pling is {pling:?}", sounds.len());
        }
    }
    "fx sent".to_string()
}
