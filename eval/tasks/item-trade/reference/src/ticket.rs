//! `/ticket` hands out a marked paper, `/claim` trades the held one for a diamond.

use pumpkin_plugin_api::{
    ItemStack, Server, TextComponent,
    command::{CommandError, CommandSender, ConsumedArgs},
    commands::CommandHandler,
    persistent_data::PersistentDataHolder,
};

use crate::stacks::{failed, stack_of};

const NAMESPACE: &str = env!("CARGO_PKG_NAME");
const MARK: &str = "item";
const TICKET: &str = "prize_ticket";

async fn ticket() -> Result<ItemStack, String> {
    let stack = stack_of("paper", 1).await?;
    stack.set_custom_name(Some(TextComponent::text("Prize Ticket"))).await;
    stack.set_string(NAMESPACE, MARK, TICKET).await;
    Ok(stack)
}

async fn is_ticket(stack: &ItemStack) -> bool {
    stack.get_string(NAMESPACE, MARK).await.as_deref() == Some(TICKET)
}

pub struct Ticket;

impl CommandHandler for Ticket {
    async fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        let Some(player) = sender.as_player() else {
            return Err(failed("Only a player can take a ticket."));
        };
        let ticket = match ticket().await {
            Ok(ticket) => ticket,
            Err(error) => {
                tracing::error!("the ticket cannot be built: {error}");
                return Err(failed("No ticket is available; see the server log."));
            }
        };
        player.get_inventory().give_item(ticket, true).await;
        sender.send_message(TextComponent::text("Here is your ticket."));
        Ok(1)
    }
}

pub struct Claim;

impl CommandHandler for Claim {
    async fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        let Some(player) = sender.as_player() else {
            return Err(failed("Only a player can claim."));
        };
        let inventory = player.get_inventory();
        let held = match inventory.get_main_hand() {
            Some(stack) if is_ticket(&stack).await => stack,
            _ => return Err(failed("That is not a prize ticket.")),
        };
        let reward = match stack_of("diamond", 1).await {
            Ok(reward) => reward,
            Err(error) => {
                tracing::error!("the reward cannot be built: {error}");
                return Err(failed("No reward is available; see the server log."));
            }
        };
        let left = held.get_count().await.saturating_sub(1);
        let rest = if left == 0 { None } else { Some(held.with_count(left).await) };
        inventory.set_main_hand(rest).await;
        inventory.sync();
        inventory.give_item(reward, true).await;
        sender.send_message(TextComponent::text("You claimed 1 diamond."));
        Ok(1)
    }
}
