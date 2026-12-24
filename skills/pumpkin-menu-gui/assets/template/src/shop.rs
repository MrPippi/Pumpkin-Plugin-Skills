//! What the shop sells and how a purchase is paid. Replace this with your own offers and economy.

use pumpkin_plugin_api::{ItemStack, Player};

// A permission node must start with the plugin name and a colon, or the plugin fails to load.
pub const PERMISSION: &str = concat!(env!("CARGO_PKG_NAME"), ":shop");
// Item ids are written without the `minecraft:` namespace: that is how the server reports them,
// and `Inventory::count_item` finds nothing when given a namespaced id.
pub const CURRENCY: &str = "emerald";

pub struct Offer {
    pub item: &'static str,
    pub count: u8,
    pub price: u32,
}

pub const OFFERS: &[Offer] = &[
    Offer { item: "bread", count: 8, price: 1 },
    Offer { item: "cooked_beef", count: 8, price: 2 },
    Offer { item: "torch", count: 16, price: 1 },
    Offer { item: "oak_log", count: 16, price: 2 },
    Offer { item: "iron_ingot", count: 4, price: 3 },
    Offer { item: "gold_ingot", count: 2, price: 3 },
    Offer { item: "diamond", count: 1, price: 5 },
    Offer { item: "ender_pearl", count: 2, price: 4 },
    Offer { item: "arrow", count: 16, price: 1 },
    Offer { item: "bookshelf", count: 4, price: 3 },
    Offer { item: "saddle", count: 1, price: 6 },
];

/// Checks everything again at the moment of the purchase. What the menu showed when it was
/// opened proves nothing: the player may have spent the emeralds or lost the permission since.
pub async fn buy(player: &Player, offer: usize) -> Result<&'static Offer, &'static str> {
    let offer = OFFERS.get(offer).ok_or("That offer is gone.")?;
    if !player.has_permission(PERMISSION.to_string()).await {
        return Err("You may not use the shop.");
    }
    let inventory = player.get_inventory();
    let storage = inventory.as_inventory();
    if !storage.has_space_for(ItemStack::new(offer.item, offer.count)).await {
        return Err("Your inventory is full.");
    }
    if storage.count_item(CURRENCY) < offer.price {
        return Err("You cannot afford that.");
    }
    // The removal is the real payment check: give back what was taken when it falls short.
    let missing = storage.remove_by_id(CURRENCY.to_string(), offer.price).await;
    if missing > 0 {
        refund(player, offer.price - missing).await;
        return Err("You cannot afford that.");
    }
    inventory.give_item(ItemStack::new(offer.item, offer.count), true).await;
    inventory.sync();
    Ok(offer)
}

async fn refund(player: &Player, amount: u32) {
    let inventory = player.get_inventory();
    let mut left = amount;
    while left > 0 {
        let count = left.min(64) as u8;
        inventory.give_item(ItemStack::new(CURRENCY, count), true).await;
        left -= u32::from(count);
    }
    inventory.sync();
}
