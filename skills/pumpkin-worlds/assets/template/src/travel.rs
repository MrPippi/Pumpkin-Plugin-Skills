//! Into the arena, and back to where the player came from.

use pumpkin_plugin_api::{
    Player, Server, TextComponent, World,
    command::{CommandError, CommandSender, ConsumedArgs},
    commands::CommandHandler,
    events::{EventHandler, EventRef, PlayerJoinEvent},
    persistent_data::PersistentDataHolder,
    scheduler,
};

use crate::arena;

// Namespace and keys of the place to return to. While they are there, the player is in the arena.
const NAMESPACE: &str = env!("CARGO_PKG_NAME");
const BACK_X: &str = "back_x";
const BACK_Y: &str = "back_y";
const BACK_Z: &str = "back_z";
const BACK_WORLD: &str = "back_world";

const MAIN_WORLD: &str = "minecraft:overworld";
/// Ticks from the join event, when the player is in no world yet, to the way back.
const JOIN_DELAY: u64 = 1;

fn failed(message: &str) -> CommandError {
    CommandError::CommandFailed(TextComponent::text(message))
}

/// Whether both handles are the same world. `Uuid` has no `==`; the dimension is no answer, because
/// the arena has that of the main world.
fn same(a: &World, b: &World) -> bool {
    a.get_uuid().to_string() == b.get_uuid().to_string()
}

/// The name that finds this world again. The server's own three worlds share one name and differ in
/// the dimension; a world made by a plugin has the dimension of one of them and differs in the name.
fn key(server: &Server, world: &World) -> String {
    let dimension = world.get_dimension();
    let own = server.get_world_by_name(&dimension).is_some_and(|found| same(&found, world));
    if own { dimension } else { world.get_name() }
}

async fn remember(server: &Server, player: &Player) {
    let (x, y, z) = player.get_position();
    player.set_double(NAMESPACE, BACK_X, x).await;
    player.set_double(NAMESPACE, BACK_Y, y).await;
    player.set_double(NAMESPACE, BACK_Z, z).await;
    player.set_string(NAMESPACE, BACK_WORLD, &key(server, &player.get_world())).await;
}

/// The remembered place, or the spawn point of the main world when its world is gone.
async fn way_back(server: &Server, player: &Player) -> Option<((f64, f64, f64), World)> {
    let x = player.get_double(NAMESPACE, BACK_X).await?;
    let y = player.get_double(NAMESPACE, BACK_Y).await?;
    let z = player.get_double(NAMESPACE, BACK_Z).await?;
    let name = player.get_string(NAMESPACE, BACK_WORLD).await?;
    if let Some(world) = server.get_world_by_name(&name) {
        return Some(((x, y, z), world));
    }
    let world = server.get_world_by_name(MAIN_WORLD)?;
    let spawn = world.get_spawn_location().pos;
    // The height of the spawn location is not the ground: it can be 200 blocks up. Look for the
    // top block, which is only known in a loaded chunk.
    world.load_chunk(spawn.x >> 4, spawn.z >> 4, true).await;
    let ground = world.get_top_block_y(spawn.x, spawn.z);
    Some(((f64::from(spawn.x) + 0.5, f64::from(ground) + 1.0, f64::from(spawn.z) + 0.5), world))
}

/// Moves the player back and forgets the place. Returns whether there was one.
pub async fn send_back(server: &Server, player: &Player) -> bool {
    let Some((position, world)) = way_back(server, player).await else {
        return false;
    };
    // Unlike `teleport`, this returns when the player has changed worlds.
    player.teleport_world(world, position, None, None).await;
    for key in [BACK_X, BACK_Y, BACK_Z, BACK_WORLD] {
        player.remove_custom_data(NAMESPACE, key).await;
    }
    true
}

pub struct Join;

impl CommandHandler for Join {
    async fn handle(&self, sender: CommandSender, server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        let Some(player) = sender.as_player() else {
            return Err(failed("Only a player can enter the arena."));
        };
        let Some(arena) = arena::world(&server) else {
            return Err(failed("The arena is not open."));
        };
        if same(&player.get_world(), &arena) {
            return Err(failed("You are already in the arena."));
        }
        // Before the teleport: afterwards the place is overwritten.
        remember(&server, &player).await;
        player.teleport_world(arena, arena::ENTRANCE, None, None).await;
        sender.send_message(TextComponent::text("Welcome to the arena."));
        Ok(1)
    }
}

pub struct Leave;

impl CommandHandler for Leave {
    async fn handle(&self, sender: CommandSender, server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        let Some(player) = sender.as_player() else {
            return Err(failed("Only a player can leave the arena."));
        };
        if !send_back(&server, &player).await {
            return Err(failed("You are not in the arena."));
        }
        sender.send_message(TextComponent::text("You left the arena."));
        Ok(1)
    }
}

/// A player who left the server inside the arena comes back at the same coordinates in the main
/// world: the server saves the dimension of a player, not the world. This puts them back.
pub struct BringBack;

impl EventHandler<PlayerJoinEvent> for BringBack {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerJoinEvent>) {
        let Ok(join) = event.get() else { return };
        let id = join.player.get_id();
        // The player is not in a world yet. A handle must not be kept either: look them up later.
        scheduler::schedule_delayed_task(JOIN_DELAY, move |server| async move {
            let Some(player) = server.get_player_by_uuid(id) else { return };
            if send_back(&server, &player).await {
                player.send_system_message(TextComponent::text("You were in the arena when you left."), false);
            }
        });
    }
}
