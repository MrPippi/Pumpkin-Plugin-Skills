//! An item the plugin can recognise later: the mark is custom data, not the name.

use pumpkin_plugin_api::{
    ItemStack, Server, TextComponent,
    command::{CommandError, CommandSender, ConsumedArgs},
    commands::CommandHandler,
    enchantment::Enchantment,
    persistent_data::PersistentDataHolder,
};

use crate::stacks::{failed, free_slots, stack_of};

// Namespace and keys of the marks. The namespace keeps plugins apart; use the plugin name.
const NAMESPACE: &str = env!("CARGO_PKG_NAME");
const ITEM_MARK: &str = "kit_item";
const CLAIMED: &str = "kit_claimed";

const BLADE: &str = "blade";
const BLADE_NAME: &str = "Starter Blade";
// Item ids are written without `minecraft:`: that is how the server reports them, and
// `Inventory::count_item` finds nothing when given a namespaced id.
const BLADE_ITEM: &str = "diamond_sword";
const FOOD_ITEM: &str = "bread";
const FOOD_COUNT: u8 = 16;
const KIT_SLOTS: usize = 2;

async fn blade() -> Result<ItemStack, String> {
    let stack = stack_of(BLADE_ITEM, 1).await?;
    stack.set_custom_name(Some(TextComponent::text(BLADE_NAME))).await;
    stack.set_lore(vec![TextComponent::text("Given to new players")]).await;
    stack.add_enchantment(Enchantment::Sharpness, 2).await;
    stack.set_unbreakable(true).await;
    // Players can rename any sword on an anvil. Only the plugin can write this.
    stack.set_string(NAMESPACE, ITEM_MARK, BLADE).await;
    Ok(stack)
}

async fn is_blade(stack: &ItemStack) -> bool {
    stack.get_string(NAMESPACE, ITEM_MARK).await.as_deref() == Some(BLADE)
}

pub struct Take;

impl CommandHandler for Take {
    async fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        let Some(player) = sender.as_player() else {
            return Err(failed("Only a player can take the kit."));
        };
        if player.get_bool(NAMESPACE, CLAIMED).await == Some(true) {
            return Err(failed("You already took the kit."));
        }
        let inventory = player.get_inventory();
        // Check the room first: a kit handed out in part cannot be taken back cleanly.
        if free_slots(&inventory) < KIT_SLOTS {
            return Err(failed("You need 2 free slots for the kit."));
        }
        let (blade, food) = match (blade().await, stack_of(FOOD_ITEM, FOOD_COUNT).await) {
            (Ok(blade), Ok(food)) => (blade, food),
            (Err(error), _) | (_, Err(error)) => {
                tracing::error!("the kit cannot be built: {error}");
                return Err(failed("The kit is not available; see the server log."));
            }
        };
        // `give_item` hands back what did not fit; with `true` it drops that instead.
        inventory.give_item(blade, true).await;
        inventory.give_item(food, true).await;
        player.set_bool(NAMESPACE, CLAIMED, true).await;
        sender.send_message(TextComponent::text("Kit received."));
        Ok(1)
    }
}

pub struct Check;

impl CommandHandler for Check {
    async fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        let Some(player) = sender.as_player() else {
            return Err(failed("Only a player holds something."));
        };
        let held = player.get_inventory().get_main_hand();
        let holds_blade = match &held {
            Some(stack) => is_blade(stack).await,
            None => false,
        };
        if holds_blade {
            sender.send_message(TextComponent::text("You hold the Starter Blade."));
            Ok(1)
        } else {
            Err(failed("That is not the Starter Blade."))
        }
    }
}
