//! Health, hunger and game mode.

use pumpkin_plugin_api::{
    Server, TextComponent,
    command::{Arg, CommandError, CommandSender, ConsumedArgs},
    commands::CommandHandler,
    host::common::GameMode,
};

pub const MODE: &str = "mode";

const FULL_FOOD: u8 = 20;
const FULL_SATURATION: f32 = 5.0;

fn failed(message: &str) -> CommandError {
    CommandError::CommandFailed(TextComponent::text(message))
}

pub struct Heal;

impl CommandHandler for Heal {
    async fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        let Some(player) = sender.as_player() else {
            return Err(failed("Only a player can be healed."));
        };
        // The maximum is not always 20: read it. A value above it is cut down to it anyway.
        player.set_health(player.get_max_health());
        player.set_food_level(FULL_FOOD).await;
        player.set_saturation(FULL_SATURATION);
        sender.send_message(TextComponent::text("Healed."));
        Ok(1)
    }
}

fn mode_named(name: &str) -> Option<GameMode> {
    match name {
        "survival" => Some(GameMode::Survival),
        "creative" => Some(GameMode::Creative),
        "adventure" => Some(GameMode::Adventure),
        "spectator" => Some(GameMode::Spectator),
        _ => None,
    }
}

pub struct Mode;

impl CommandHandler for Mode {
    async fn handle(&self, sender: CommandSender, _server: Server, args: ConsumedArgs) -> Result<i32, CommandError> {
        let Some(player) = sender.as_player() else {
            return Err(failed("Only a player has a game mode."));
        };
        let Arg::Simple(name) = args.get_value(MODE) else {
            return Err(failed("Say which mode."));
        };
        let Some(mode) = mode_named(&name) else {
            return Err(failed("The mode is survival, creative, adventure or spectator."));
        };
        // `false`: the player already was in that mode, nothing was sent.
        if !player.set_gamemode(mode).await {
            return Err(failed(&format!("You are already in {name}.")));
        }
        sender.send_message(TextComponent::text(&format!("Game mode set to {name}.")));
        Ok(1)
    }
}
