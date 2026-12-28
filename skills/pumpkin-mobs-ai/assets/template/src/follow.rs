//! What the pet does. This server release never runs an `AiGoal` of a plugin, so a repeating task
//! steers the pet.

use std::{
    collections::HashMap,
    sync::{Mutex, PoisonError},
};

use pumpkin_plugin_api::{
    Player, Server,
    host::world::{BuiltinAiGoal, Mob},
};

use crate::pet;

pub const PERIOD_TICKS: u64 = 20;
/// Nearer than this it stands still, further than `TELEPORT` it is brought to the owner.
const NEAR: f64 = 3.0;
const TELEPORT: f64 = 16.0;
const SPEED: f64 = 1.2;
const LOOK_RANGE: f32 = 8.0;

/// Owner's UUID and the runtime id of the pet whose goals were replaced.
static PREPARED: Mutex<Option<HashMap<String, u32>>> = Mutex::new(None);

/// Takes the pig's own behaviour away. The server gives it back whenever the mob is loaded again,
/// and the mob then has a new runtime id: that is how this notices.
async fn prepare(owner: &str, pet: &Mob) {
    let id = pet.as_entity().get_id();
    let known = {
        let mut prepared = PREPARED.lock().unwrap_or_else(PoisonError::into_inner);
        prepared.get_or_insert_with(HashMap::new).insert(owner.to_string(), id)
    };
    if known == Some(id) {
        return;
    }
    pet.clear_ai_goals().await;
    // Clearing the goals does not end a walk that has begun.
    pet.stop_navigation();
    pet.add_ai_goal(0, BuiltinAiGoal::Swim);
    pet.add_ai_goal(1, BuiltinAiGoal::LookAtPlayer(LOOK_RANGE));
}

async fn steer(player: &Player, pet: &Mob) {
    // Told to wait
    if pet.is_ai_disabled() {
        return;
    }
    prepare(&player.get_id().to_string(), pet).await;

    let entity = pet.as_entity();
    let (from, to) = (entity.get_position(), player.get_position());
    let distance = (from.0 - to.0).hypot(from.1 - to.1).hypot(from.2 - to.2);
    if distance > TELEPORT && player.as_entity().is_on_ground() {
        entity.teleport(to, player.get_world()).await;
    } else if distance > NEAR {
        // Walks to where the player is now and does not keep following: call it again and again.
        pet.navigate_to_entity(player.as_entity(), SPEED);
    } else {
        pet.stop_navigation();
    }
}

/// The repeating task.
pub async fn tick(server: Server) {
    for player in server.get_all_players() {
        let mut pets = pet::near(&player).await.into_iter();
        if let Some(pet) = pets.next() {
            steer(&player, &pet).await;
        }
        // Left behind somewhere and replaced since: one pet for each player.
        for spare in pets {
            spare.as_entity().remove();
        }
    }
}
