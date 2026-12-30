//! The pet: an ordinary pig with the owner's UUID stored on it. The world is the only list of
//! pets, so nothing has to be saved or brought back in line after a restart.

use pumpkin_plugin_api::{
    Player, TextComponent,
    host::{
        entity_types::EntityType,
        world::{Entity, Mob},
    },
    persistent_data::PersistentDataHolder,
};

const KIND: EntityType = EntityType::Pig;
// Namespace and key of the mark. The namespace keeps plugins apart; use the plugin name.
const NAMESPACE: &str = env!("CARGO_PKG_NAME");
const OWNER: &str = "owner";
/// Pets are looked for this far from their owner, in blocks.
const RANGE: f64 = 32.0;

/// The UUID of the owner, or `None` when this is not a pet.
pub async fn owner(entity: &Entity) -> Option<String> {
    entity.get_string(NAMESPACE, OWNER).await
}

/// The player's pets in range. Only mobs in loaded chunks are in the world.
pub async fn near(player: &Player) -> Vec<Mob> {
    let (x, y, z) = player.get_position();
    let id = player.get_id().to_string();
    let world = player.get_world();
    let mut pets = Vec::new();
    for entity in world.get_entities_in_box((x - RANGE, y - RANGE, z - RANGE), (x + RANGE, y + RANGE, z + RANGE)) {
        if owner(&entity).await.is_some_and(|owner| owner == id) {
            pets.extend(entity.as_mob());
        }
    }
    pets
}

/// Calls the pet that is in range, or makes one.
pub async fn summon(player: &Player) -> Result<&'static str, &'static str> {
    if let Some(pet) = near(player).await.first() {
        pet.set_ai_disabled(false);
        return Ok("Your pet comes along.");
    }
    let world = player.get_world();
    let entity = world.spawn_entity(KIND, player.get_position()).await;
    // A handle that looks fine comes back even when another plugin cancelled the spawn.
    if world.get_entity_by_uuid(entity.get_uuid()).is_none() {
        return Err("A pet cannot appear here.");
    }
    entity.set_string(NAMESPACE, OWNER, &player.get_id().to_string()).await;
    // A mob with a name does not despawn when players are far away.
    entity.set_custom_name(TextComponent::text(&format!("{}'s pet", player.get_name())));
    entity.set_custom_name_visible(true);
    entity.set_invulnerable(true);
    Ok("A pet joins you.")
}

pub async fn dismiss(player: &Player) -> Result<&'static str, &'static str> {
    let pets = near(player).await;
    if pets.is_empty() {
        return Err("Your pet is not near.");
    }
    for pet in pets {
        pet.as_entity().remove();
    }
    Ok("Your pet is gone.")
}
