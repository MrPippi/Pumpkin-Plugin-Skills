//! A score on the sidebar. The server keeps the scoreboard across restarts: it is the only copy.

use pumpkin_plugin_api::{
    Player, Server, TextComponent,
    command::{Arg, CommandError, CommandSender, ConsumedArgs},
    command_wit::Number,
    commands::CommandHandler,
    host::scoreboard::{DisplaySlot, RenderType, Scoreboard},
};

pub const AMOUNT: &str = "amount";
pub const MIN_AMOUNT: i32 = 1;
pub const MAX_AMOUNT: i32 = 100;

const OBJECTIVE: &str = "coins";
const OBJECTIVE_TITLE: &str = "Coins";
const OVERWORLD: &str = "minecraft:overworld";

fn failed(message: &str) -> CommandError {
    CommandError::CommandFailed(TextComponent::text(message))
}

/// The one scoreboard every command and every player sees.
fn scoreboard(server: &Server) -> Result<Scoreboard, String> {
    let world = server.get_world_by_name(OVERWORLD).ok_or_else(|| format!("there is no world {OVERWORLD}"))?;
    Ok(world.get_scoreboard())
}

/// Creates the objective and puts it on the sidebar. Called when the plugin loads.
pub fn prepare(server: &Server) -> Result<(), String> {
    let scoreboard = scoreboard(server)?;
    // The objective is kept across restarts, so on every start but the first it is already there.
    // Adding an objective that exists only logs a warning and keeps the old one.
    if !scoreboard.has_objective(OBJECTIVE) {
        scoreboard.add_objective(OBJECTIVE, TextComponent::text(OBJECTIVE_TITLE), RenderType::Integer, None);
    }
    scoreboard.set_display_slot(DisplaySlot::Sidebar, OBJECTIVE);
    Ok(())
}

/// Gives a new player a line and returns the coins of the joiner. Called when a player joins.
pub fn welcome(server: &Server, player: &Player) -> Result<i32, String> {
    let scoreboard = scoreboard(server)?;
    // A Bedrock client that joins is not sent the display slot of an existing objective.
    scoreboard.set_display_slot(DisplaySlot::Sidebar, OBJECTIVE);
    let name = player.get_name();
    // Scores are kept across restarts. Writing the starting value on every join would wipe them:
    // only a player without a score gets one.
    if let Some(coins) = scoreboard.get_score(&name, OBJECTIVE) {
        return Ok(coins);
    }
    scoreboard.update_score(&name, OBJECTIVE, 0, None);
    Ok(0)
}

pub struct Add;

impl CommandHandler for Add {
    async fn handle(&self, sender: CommandSender, server: Server, args: ConsumedArgs) -> Result<i32, CommandError> {
        let Some(player) = sender.as_player() else {
            return Err(failed("Only a player has coins."));
        };
        let Arg::Num(Ok(Number::Int32(amount))) = args.get_value(AMOUNT) else {
            return Err(failed("The amount is not a whole number in range."));
        };
        let scoreboard = scoreboard(&server).map_err(|error| failed(&error))?;
        // `add_score` on a missing objective changes nothing and still returns the amount:
        // read the score back instead of trusting the result.
        scoreboard.add_score(&player.get_name(), OBJECTIVE, amount);
        let Some(coins) = scoreboard.get_score(&player.get_name(), OBJECTIVE) else {
            return Err(failed("The coins could not be counted; see the server log."));
        };
        // Above the hotbar, gone after a few seconds, not in the chat history.
        player.show_actionbar(TextComponent::text(&format!("Coins: {coins}")));
        Ok(coins)
    }
}
