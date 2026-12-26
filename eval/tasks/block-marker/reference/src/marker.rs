//! `/marker <height> <block>`: a column of blocks two to the east of the player.

use pumpkin_plugin_api::{
    Server, TextComponent,
    command::{Arg, CommandError, CommandSender, ConsumedArgs},
    command_wit::Number,
    commands::CommandHandler,
};

use crate::place::{feet_of, known_block, offset, place};

pub const BLOCK: &str = "block";
pub const HEIGHT: &str = "height";
pub const MIN_HEIGHT: i32 = 1;
pub const MAX_HEIGHT: i32 = 8;

const EAST: i32 = 2;

fn failed(message: &str) -> CommandError {
    CommandError::CommandFailed(TextComponent::text(message))
}

pub struct Place;

impl CommandHandler for Place {
    async fn handle(&self, sender: CommandSender, _server: Server, args: ConsumedArgs) -> Result<i32, CommandError> {
        let Some(player) = sender.as_player() else {
            return Err(failed("Only a player can place a marker."));
        };
        let (Arg::Msg(wanted) | Arg::Simple(wanted)) = args.get_value(BLOCK) else {
            return Err(failed("Say which block."));
        };
        let Arg::Num(Ok(Number::Int32(height))) = args.get_value(HEIGHT) else {
            return Err(failed("The height is not a whole number in range."));
        };
        let Some(block) = known_block(&wanted) else {
            return Err(failed(&format!("Unknown block: {wanted}")));
        };

        let world = player.as_entity().get_world();
        let base = offset(feet_of(&player), EAST, 0, 0);
        let mut placed = 0;
        for dy in 0..height {
            if place(&world, offset(base, 0, dy, 0), &block).await {
                placed += 1;
            }
        }
        sender.send_message(TextComponent::text(&format!("Placed {placed} of {height} block(s) of {block}.")));
        Ok(placed)
    }
}
