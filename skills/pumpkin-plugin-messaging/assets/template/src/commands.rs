//! `/coins` for players and `/coins-give <player> <amount>` for staff and the console.

use pumpkin_plugin_api::{
    Server, TextComponent,
    command::{Arg, CommandError, CommandSender, ConsumedArgs},
    command_wit::Number,
    commands::CommandHandler,
};

use crate::accounts;

pub const PLAYER: &str = "player";
pub const AMOUNT: &str = "amount";

fn failed(message: &str) -> CommandError {
    CommandError::CommandFailed(TextComponent::text(message))
}

pub struct Show;

impl CommandHandler for Show {
    async fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        let player = sender.as_player().ok_or_else(|| failed("Only a player has coins."))?;
        let coins = accounts::change(&player, 0).await.unwrap_or(0);
        sender.send_message(TextComponent::text(&format!("You have {coins} coins.")));
        Ok(1)
    }
}

pub struct Give;

impl CommandHandler for Give {
    async fn handle(&self, sender: CommandSender, server: Server, args: ConsumedArgs) -> Result<i32, CommandError> {
        let Arg::Simple(name) = args.get_value(PLAYER) else {
            return Err(CommandError::InvalidConsumption(Some(PLAYER.into())));
        };
        let Arg::Num(Ok(Number::Int32(amount))) = args.get_value(AMOUNT) else {
            return Err(CommandError::InvalidConsumption(Some(AMOUNT.into())));
        };
        let player = server.get_player_by_name(&name).ok_or_else(|| failed("That player is not online."))?;
        let coins = accounts::change(&player, i64::from(amount)).await.ok_or_else(|| failed("That is too much."))?;
        sender.send_message(TextComponent::text(&format!("{name} has {coins} coins now.")));
        Ok(1)
    }
}
