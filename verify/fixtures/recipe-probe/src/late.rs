//! `/recipes late` registers a recipe while players are online, `/recipes names` reads back the
//! custom names of what the player holds, `/recipes deny` cancels every craft
//! from then on, `/recipes count` says how many craft events arrived.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use pumpkin_plugin_api::{
    ItemStack, Server, TextComponent,
    command::{CommandError, CommandSender, ConsumedArgs},
    commands::CommandHandler,
};

use crate::{report, shapeless};

/// Whether `CraftItemEvent` is cancelled: `/recipes deny`.
pub static DENY: AtomicBool = AtomicBool::new(false);
/// How many `CraftItemEvent`s arrived: `/recipes count`.
pub static EVENTS: AtomicU32 = AtomicU32::new(0);

pub struct Count;

impl CommandHandler for Count {
    async fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        sender.send_message(TextComponent::text(&format!("recipes: {} craft event(s)", EVENTS.load(Ordering::Relaxed))));
        Ok(1)
    }
}

pub struct Deny;

impl CommandHandler for Deny {
    async fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        DENY.store(true, Ordering::Relaxed);
        sender.send_message(TextComponent::text("recipes: crafting denied"));
        Ok(1)
    }
}

pub struct Late;

impl CommandHandler for Late {
    async fn handle(&self, sender: CommandSender, server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        let recipe = shapeless("recipe-probe:late", "minecraft:flint", 2, ItemStack::new("minecraft:gunpowder", 1));
        report("late", recipe.register(&server.get_recipe_manager()).await);
        sender.send_message(TextComponent::text("recipes: late registered"));
        Ok(1)
    }
}

pub struct Names;

impl CommandHandler for Names {
    async fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        let Some(player) = sender.as_player() else {
            return Err(CommandError::CommandFailed(TextComponent::text("Only a player holds items.")));
        };
        for stack in player.get_inventory().get_storage_contents().into_iter().flatten() {
            let name = stack.get_custom_name().await.map(|name| name.get_text());
            sender.send_message(TextComponent::text(&format!("recipes: {} named {name:?}", stack.get_registry_key().await)));
        }
        Ok(1)
    }
}
