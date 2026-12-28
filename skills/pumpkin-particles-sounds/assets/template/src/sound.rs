//! Sounds: for one player, for everyone near a place, and stopping them.

use pumpkin_plugin_api::{
    Player, World,
    host::sounds::{Sound, SoundCategory},
};

/// 1.0 is the normal loudness and the normal pitch; pitch 0.5 is an octave lower, 2.0 one higher.
const NORMAL: f32 = 1.0;
const LOW_PITCH: f32 = 0.5;

/// Heard by this player only, where the player stands.
pub fn ding(player: &Player) {
    // The category is the volume slider of the client that applies, not who hears it.
    player.play_sound(Sound::EntityExperienceOrbPickup, SoundCategory::Players, NORMAL, NORMAL);
}

/// Heard by every player of the world who is near `at`. A player far away is not sent it at all.
pub fn bell(world: &World, at: (f64, f64, f64)) {
    // The position comes third here and first in `Player::play_sound_at`.
    world.play_sound(Sound::BlockNoteBlockPling, SoundCategory::Records, at, NORMAL, LOW_PITCH);
}

/// Stops everything this player hears, also sounds the plugin did not start.
pub fn quiet(player: &Player) {
    player.stop_all_sounds();
}
