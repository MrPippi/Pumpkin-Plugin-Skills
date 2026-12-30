//! The arena's world: made or loaded, set up, and unloaded.

use pumpkin_plugin_api::{
    GameRule, Server, TextComponent, World,
    command::{CommandError, CommandSender, ConsumedArgs},
    commands::CommandHandler,
    host::{common::BlockPos, server::Dimension, world::BlockFlags},
};

use crate::travel;

/// The folder of the world inside the server's world folder. The plugin name keeps it apart from the
/// server's own folders there and from the worlds of other plugins. Never empty: see the skill.
const NAME: &str = concat!(env!("CARGO_PKG_NAME"), "_arena");
/// Counts only the first time. A folder that exists keeps the seed it was made with.
const SEED: i64 = 42;

const FLOOR_Y: i32 = 199;
/// The floor reaches exactly to the border: 12 blocks to every side of the corner at 0, 0.
const RADIUS: i32 = 12;
const NOON: u64 = 6000;
pub const ENTRANCE: (f64, f64, f64) = (0.5, 200.0, 0.5);

fn failed(message: &str) -> CommandError {
    CommandError::CommandFailed(TextComponent::text(message))
}

/// The arena, if it is open. A world that was not loaded since the server started is not in the
/// server's list, even though its folder is there.
pub fn world(server: &Server) -> Option<World> {
    server.get_world_by_name(NAME)
}

/// What is saved with the world and what is not differs: everything is set each time it is opened.
async fn prepare(world: &World) {
    world.set_game_rule_bool(GameRule::SpawnMobs, false);
    world.set_game_rule_bool(GameRule::KeepInventory, true);
    world.set_game_rule_bool(GameRule::AdvanceTime, false);
    // Not saved: a loaded world starts at time 0 and without a border.
    world.set_time_of_day(NOON);
    let border = world.get_world_border();
    border.set_center(0.0, 0.0);
    border.set_diameter(f64::from(RADIUS * 2), None);

    // A block set in a chunk that is not loaded is lost without an error. Loading is not enough:
    // where nobody is, the server unloads the chunk again, now and then before the floor is done.
    for (x, z) in [(-1, -1), (-1, 0), (0, -1), (0, 0)] {
        world.set_chunk_force_loaded(x, z, true);
        world.load_chunk(x, z, true).await;
    }
    for x in -RADIUS..RADIUS {
        for z in -RADIUS..RADIUS {
            world.set_block_by_name(BlockPos { x, y: FLOOR_Y, z }, "stone".to_string(), BlockFlags::NOTIFY_LISTENERS).await;
        }
    }
}

pub struct Open;

impl CommandHandler for Open {
    async fn handle(&self, sender: CommandSender, server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        if world(&server).is_some() {
            return Err(failed("The arena is already open."));
        }
        // Makes the folder, or loads it when it is there.
        let world = server.create_world_with_seed(NAME.to_string(), Dimension::Overworld, Some(SEED)).await;
        prepare(&world).await;
        sender.send_message(TextComponent::text("The arena is open."));
        Ok(1)
    }
}

pub struct Close;

impl CommandHandler for Close {
    async fn handle(&self, sender: CommandSender, server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        let Some(world) = world(&server) else {
            return Err(failed("The arena is not open."));
        };
        // A world with a player in it cannot be unloaded. `send_back` has moved the player when it returns.
        for player in server.get_players_in_world(world) {
            travel::send_back(&server, &player).await;
        }
        // Saves the world first. Somebody may have entered meanwhile: the error says so.
        if let Err(error) = server.unload_world(NAME.to_string()).await {
            tracing::warn!("the arena stays open: {error}");
            return Err(failed("The arena could not be closed. Try again."));
        }
        sender.send_message(TextComponent::text("The arena is closed."));
        Ok(1)
    }
}
