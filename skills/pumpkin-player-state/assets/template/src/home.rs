//! A place saved on the player, and the way back to it.

use pumpkin_plugin_api::{
    Player, Server, TextComponent,
    command::{CommandError, CommandSender, ConsumedArgs},
    commands::CommandHandler,
    persistent_data::PersistentDataHolder,
};

// Namespace and keys of the saved place. The namespace keeps plugins apart; use the plugin name.
const NAMESPACE: &str = env!("CARGO_PKG_NAME");
const HOME_X: &str = "home_x";
const HOME_Y: &str = "home_y";
const HOME_Z: &str = "home_z";
const HOME_WORLD: &str = "home_world";

fn failed(message: &str) -> CommandError {
    CommandError::CommandFailed(TextComponent::text(message))
}

/// A position together with the world it is in: coordinates alone name a place in every world.
struct Place {
    position: (f64, f64, f64),
    world: String,
}

async fn saved(player: &Player) -> Option<Place> {
    let x = player.get_double(NAMESPACE, HOME_X).await?;
    let y = player.get_double(NAMESPACE, HOME_Y).await?;
    let z = player.get_double(NAMESPACE, HOME_Z).await?;
    let world = player.get_string(NAMESPACE, HOME_WORLD).await?;
    Some(Place { position: (x, y, z), world })
}

pub struct Set;

impl CommandHandler for Set {
    async fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        let Some(player) = sender.as_player() else {
            return Err(failed("Only a player has a home."));
        };
        // Where the player stands is a place they can stand: no search for safe ground is needed.
        let (x, y, z) = player.get_position();
        player.set_double(NAMESPACE, HOME_X, x).await;
        player.set_double(NAMESPACE, HOME_Y, y).await;
        player.set_double(NAMESPACE, HOME_Z, z).await;
        player.set_string(NAMESPACE, HOME_WORLD, &player.get_world().get_dimension()).await;
        sender.send_message(TextComponent::text("Home set."));
        Ok(1)
    }
}

pub struct Go;

impl CommandHandler for Go {
    async fn handle(&self, sender: CommandSender, server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        let Some(player) = sender.as_player() else {
            return Err(failed("Only a player has a home."));
        };
        let Some(home) = saved(&player).await else {
            return Err(failed("You have no home. Set one with /home set"));
        };
        // The world is looked up by name every time: it may not exist any more.
        let Some(world) = server.get_world_by_name(&home.world) else {
            return Err(failed("The world of your home is not there any more."));
        };
        // `None` keeps the direction the player looks in.
        player.teleport(home.position, None, None, world).await;
        // A teleport into another world may not be finished here: this handle can report the
        // old or the new world. Say where the player was sent, do not read it back.
        sender.send_message(TextComponent::text("Welcome home."));
        Ok(1)
    }
}
