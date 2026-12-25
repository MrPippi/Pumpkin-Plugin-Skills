//! Counting and taking items by id, and paying out more than one stack.

use pumpkin_plugin_api::{
    Server, TextComponent,
    command::{CommandError, CommandSender, ConsumedArgs},
    commands::CommandHandler,
};

use crate::stacks::{failed, give_many};

// Without `minecraft:`, see kit.rs.
const GOODS: &str = "diamond";
const PAY: &str = "emerald";

pub struct Sell;

impl CommandHandler for Sell {
    async fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        let Some(player) = sender.as_player() else {
            return Err(failed("Only a player can sell."));
        };
        let inventory = player.get_inventory();
        let storage = inventory.as_inventory();
        let wanted = storage.count_item(GOODS);
        if wanted == 0 {
            return Err(failed("You have no diamonds."));
        }
        // The result is how many could NOT be removed, not how many were.
        let missing = storage.remove_by_id(GOODS.to_string(), wanted).await;
        let sold = wanted.saturating_sub(missing);
        if let Err(error) = give_many(&inventory, PAY, sold).await {
            tracing::error!("cannot pay for {sold} {GOODS}: {error}");
            return Err(failed("The payment failed; see the server log."));
        }
        sender.send_message(TextComponent::text(&format!("Sold {sold} diamond(s) for {sold} emerald(s).")));
        Ok(i32::try_from(sold).unwrap_or(i32::MAX))
    }
}
