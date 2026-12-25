//! Helpers that every item handler needs.

use pumpkin_plugin_api::{ItemStack, PlayerInventory, TextComponent, command::CommandError};

pub fn failed(message: &str) -> CommandError {
    CommandError::CommandFailed(TextComponent::text(message))
}

/// A stack of a known item. `ItemStack::new` turns an unknown id into air without an error,
/// so a typo would hand out nothing: check the key the server reports back.
pub async fn stack_of(item: &str, count: u8) -> Result<ItemStack, String> {
    let stack = ItemStack::new(item, count);
    let key = stack.get_registry_key().await;
    if key == item { Ok(stack) } else { Err(format!("{item} is not an item (the server made {key} of it)")) }
}

/// Free slots among the 36 storage slots (hotbar and main inventory, without armour and off hand).
pub fn free_slots(inventory: &PlayerInventory) -> usize {
    inventory.get_storage_contents().iter().filter(|slot| slot.is_none()).count()
}

/// Gives `amount` of an item in stacks of at most its maximum stack size; what does not fit
/// is dropped at the player's feet.
pub async fn give_many(inventory: &PlayerInventory, item: &str, amount: u32) -> Result<(), String> {
    let max = u32::from(stack_of(item, 1).await?.get_max_count().await.max(1));
    let mut left = amount;
    while left > 0 {
        let count = left.min(max);
        // `count` is at most `max`, which came from a `u8`.
        inventory.give_item(stack_of(item, u8::try_from(count).unwrap_or(u8::MAX)).await?, true).await;
        left -= count;
    }
    Ok(())
}
