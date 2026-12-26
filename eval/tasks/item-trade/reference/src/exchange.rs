//! `/exchange`: every iron ingot for three arrows.

use pumpkin_plugin_api::{
    Server, TextComponent,
    command::{CommandError, CommandSender, ConsumedArgs},
    commands::CommandHandler,
};

use crate::stacks::{failed, give_many};

// Without `minecraft:`: `count_item` finds nothing for a namespaced id.
const PRICE: &str = "iron_ingot";
const GOODS: &str = "arrow";
const RATE: u32 = 3;

pub struct Exchange;

impl CommandHandler for Exchange {
    async fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        let Some(player) = sender.as_player() else {
            return Err(failed("Only a player can exchange."));
        };
        let inventory = player.get_inventory();
        let storage = inventory.as_inventory();
        let wanted = storage.count_item(PRICE);
        if wanted == 0 {
            return Err(failed("You have no iron ingots."));
        }
        // The result is how many could NOT be removed.
        let missing = storage.remove_by_id(PRICE.to_string(), wanted).await;
        let taken = wanted.saturating_sub(missing);
        let arrows = taken.saturating_mul(RATE);
        if let Err(error) = give_many(&inventory, GOODS, arrows).await {
            tracing::error!("cannot hand out {arrows} {GOODS}: {error}");
            return Err(failed("The exchange failed; see the server log."));
        }
        sender.send_message(TextComponent::text(&format!("Exchanged {taken} iron ingot(s) for {arrows} arrow(s).")));
        Ok(i32::try_from(taken).unwrap_or(i32::MAX))
    }
}
