//! What belongs to this plugin: every entity it makes carries a kind and a group. The world is
//! the only list, so nothing has to be saved or brought back in line after a restart.

use pumpkin_plugin_api::{
    World,
    host::{common::Position, entity_types::EntityType, world::Entity},
    persistent_data::PersistentDataHolder,
};

// The namespace keeps plugins apart; use the plugin name.
const NAMESPACE: &str = env!("CARGO_PKG_NAME");
/// Entities with the same group are one thing: a stand is an item and a box.
const GROUP: &str = "group";
/// What the entity shows: the text as it was written, or the id of the item.
const CONTENT: &str = "content";

pub async fn content(entity: &Entity) -> Option<String> {
    entity.get_string(NAMESPACE, CONTENT).await
}

pub async fn set_content(entity: &Entity, value: &str) {
    entity.set_string(NAMESPACE, CONTENT, value).await;
}

async fn group(entity: &Entity) -> Option<String> {
    entity.get_string(NAMESPACE, GROUP).await
}

/// Makes an entity of this plugin. `None` when another plugin cancelled the spawn.
pub async fn spawn(world: &World, kind: EntityType, position: Position, group: &str, content: &str) -> Option<Entity> {
    let entity = world.spawn_entity(kind, position).await;
    // The handle looks fine even then, so ask the world.
    world.get_entity_by_uuid(entity.get_uuid())?;
    entity.set_string(NAMESPACE, GROUP, group).await;
    set_content(&entity, content).await;
    Some(entity)
}

fn distance(entity: &Entity, to: Position) -> f64 {
    let at = entity.get_position();
    (at.0 - to.0).hypot(at.1 - to.1).hypot(at.2 - to.2)
}

/// Every entity of this plugin in range, the nearest first. Only loaded chunks are searched.
pub async fn near(world: &World, center: Position, range: f64) -> Vec<Entity> {
    let (x, y, z) = center;
    let mut found = Vec::new();
    for entity in world.get_entities_in_box((x - range, y - range, z - range), (x + range, y + range, z + range)) {
        if group(&entity).await.is_some() {
            found.push(entity);
        }
    }
    found.sort_by(|a, b| distance(a, center).total_cmp(&distance(b, center)));
    found
}

/// Removes the nearest thing with all its parts. `false` when there is none in range.
pub async fn remove_nearest(world: &World, center: Position, range: f64) -> bool {
    let found = near(world, center, range).await;
    let Some(nearest) = found.first() else { return false };
    let wanted = group(nearest).await;
    for entity in &found {
        if group(entity).await == wanted {
            entity.remove();
        }
    }
    true
}
