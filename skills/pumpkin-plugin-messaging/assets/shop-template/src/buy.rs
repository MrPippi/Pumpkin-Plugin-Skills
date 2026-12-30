//! `/buy`: bread for coins.

use pumpkin_plugin_api::{
    ItemStack, Server, TextComponent,
    command::{CommandError, CommandSender, ConsumedArgs},
    commands::CommandHandler,
};

use crate::bank::{self, Answer};

const PRICE: u32 = 10;
const BREAD: u8 = 8;

fn failed(message: &str) -> CommandError {
    CommandError::CommandFailed(TextComponent::text(message))
}

pub struct Buy;

impl CommandHandler for Buy {
    async fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        let player = sender.as_player().ok_or_else(|| failed("Only a player can buy."))?;
        // Paid first: the other way round a crash of the bank gives bread away.
        match bank::take(&player, PRICE).await {
            Answer::Balance(left) => {
                player.get_inventory().give_item(ItemStack::new("bread", BREAD), true).await;
                sender.send_message(TextComponent::text(&format!("Enjoy your bread. {left} coins left.")));
                Ok(1)
            }
            Answer::Refused(reason) => Err(failed(&format!("The bank says: {reason}."))),
            Answer::Broken => Err(failed("The shop is closed right now.")),
        }
    }
}
