---
name: pumpkin-items
description: "在 Pumpkin（Rust 寫的 Minecraft 伺服器）插件裡建立、發放、辨識與收回物品：自訂名稱、說明、附魔、不會損壞，用自訂資料標記物品以便之後認出，計算與移除背包裡的物品，處理背包已滿。Use when a Pumpkin plugin gives items to a player (kit, reward, custom tool), must recognise its own item later, counts or takes items from an inventory, or when a given item is missing, turns out to be air, or a count is always 0. Uses ItemStack, PlayerInventory and Inventory of pumpkin-plugin-api. Not for Paper/Spigot/Bukkit (ItemMeta, ItemStack of Material) and not for chest menus."
---

# Pumpkin Items

## Purpose

Build item stacks, hand them out, recognise them later and take items back, without the mistakes
this API does not report: an unknown id that silently becomes air, a count that is 0 because the
id has a namespace, and a result that means "not removed" where "removed" is expected. The project
in `assets/template/` is a one-time starter kit with a marked sword, a command that tells whether
the held item is that sword, and a command that sells every diamond for emeralds. It is compiled,
loaded into the pinned server release, and played by a test client that reports what it holds.

## Triggers

- 給玩家物品、新手禮包、獎勵 / give items to a player, starter kit, reward
- 自訂物品、物品名稱與說明、附魔 / custom item, item name and lore, enchantment
- 辨識自己的物品、物品標記 / recognise a plugin item, item tag
- 計算或扣除背包物品、背包滿了 / count or remove inventory items, inventory full
- `ItemStack`, `give_item`, `count_item`, `remove_by_id`, `set_custom_name`, `get_main_hand`

## When not to use

- A menu with clickable buttons: that is a chest GUI with click handlers.
- Reacting to a click or a use of the item: that is an event handler; the recognition shown here
  is what such a handler calls.
- Paper, Spigot or Bukkit: `ItemMeta`, `Material` and `PersistentDataContainer` do not exist here.

## Versions

| Item | Value |
|---|---|
| Server | Pumpkin 0.3.1 (release `0.3.1+26.4.1-26.70`) |
| API crate | `pumpkin-plugin-api = "=0.3.0"` (MIT OR Apache-2.0) |
| Compilation target | `wasm32-wasip3` |
| Toolchain | Rust 1.97 or newer, stable channel |

## Inputs

| Input | Required | Notes |
|---|---|---|
| Items | yes | Ids, counts, and what makes an item special (name, lore, enchantments, mark) |
| When the inventory is full | no | Refuse, or drop what does not fit |

## What the server does

| Fact | Consequence | Checked |
|---|---|---|
| `ItemStack::new` with an unknown id gives a stack of `air` with the requested count, no error | A typo hands out nothing. Compare `get_registry_key()` with the id once | run |
| The server reports keys without namespace: `bread`, not `minecraft:bread` | Compare with the bare id | run |
| `ItemStack::new`, `first_by_id` and `remove_by_id` accept both forms; `count_item` and `contains_item` find nothing for `minecraft:bread` | Write ids without namespace everywhere | run |
| `remove_by_id(id, amount)` returns how many could **not** be removed | 0 means all were removed. Removed = asked - result | run |
| `ItemStack::new` takes any count up to 255, also above the item's maximum stack size | `give_item(_, true)` splits it: 210 arrows in one stack arrived as 64 + 64 + 64 + 18. For `add_item`, `set_item` and menus split by `get_max_count()` yourself | run (`give_item`, client inventory); not run (the others) |
| `give_item(stack, false)` returns what did not fit; with `true` it drops that at the player and returns `None` | Decide which one you want; ignoring the result of `false` loses items | run |
| `has_space_for(stack)` is `false` on a full inventory; `Inventory::add_item` returns the rest like `give_item(_, false)` | Check before handing out several things | run |
| Storage is 36 slots: hotbar 0-8, then the main inventory | Armour and off hand are separate (`get_armor_contents`, `get_off_hand`) | run (size), source only (order) |
| Items given with `give_item` or `add_item` show up on the client without `sync()` | `sync()` is not needed after these two | run |
| Name, lore, enchantments, unbreakable and custom data are still on the item after the player rejoined and after a server restart | An item mark is permanent | run |
| `is_similar` is `false` between a plain item and one with a name or data | Marked items do not stack with plain ones | run |
| Stack methods are `async` and work on the stack you hold; a stack read from a slot is a handle to that slot's item | Build the stack completely, then give it | run (build then give) |

## A stack of a known item

```rust
pub async fn stack_of(item: &str, count: u8) -> Result<ItemStack, String> {
    let stack = ItemStack::new(item, count);
    let key = stack.get_registry_key().await;
    if key == item { Ok(stack) } else { Err(format!("{item} is not an item (the server made {key} of it)")) }
}
```

## An item the plugin recognises later

A name is not an identity: a player can give any sword that name on an anvil. Custom data on the
stack can only be written by plugins.

```rust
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
```

`set_string` and `get_string` come from the trait `persistent_data::PersistentDataHolder`, which
has to be in scope. The item in the main hand:

```rust
        let held = player.get_inventory().get_main_hand();
        let holds_blade = match &held {
            Some(stack) => is_blade(stack).await,
            None => false,
        };
```

## Handing out

Check the room before the first item; a kit handed out in part cannot be taken back cleanly.

```rust
pub fn free_slots(inventory: &PlayerInventory) -> usize {
    inventory.get_storage_contents().iter().filter(|slot| slot.is_none()).count()
}
```

```rust
        // Check the room first: a kit handed out in part cannot be taken back cleanly.
        if free_slots(&inventory) < KIT_SLOTS {
            return Err(failed("You need 2 free slots for the kit."));
        }
```

```rust
        // `give_item` hands back what did not fit; with `true` it drops that instead.
        inventory.give_item(blade, true).await;
        inventory.give_item(food, true).await;
        player.set_bool(NAMESPACE, CLAIMED, true).await;
```

The "already taken" flag is on the player, so it survives a restart. More than one stack of an
item is given in pieces:

```rust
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
```

## Counting and taking

```rust
        let inventory = player.get_inventory();
        let storage = inventory.as_inventory();
        let wanted = storage.count_item(GOODS);
        if wanted == 0 {
            return Err(failed("You have no diamonds."));
        }
        // The result is how many could NOT be removed, not how many were.
        let missing = storage.remove_by_id(GOODS.to_string(), wanted).await;
        let sold = wanted.saturating_sub(missing);
```

Pay for `sold`, not for `wanted`: between counting and removing the handler was suspended at an
`.await`, and the inventory may have changed.

## Checklist

1. Every item id is written without `minecraft:` and checked once with `get_registry_key()`.
2. Counts above the maximum stack size are split, except when handed out with `give_item`, which splits them itself.
3. The result of `give_item(_, false)` and of `add_item` is used; or `true` is passed on purpose.
4. Room is checked before a set of items is handed out.
5. Plugin items are recognised by custom data, never by name or lore.
6. The result of `remove_by_id` is read as "missing".
7. What is paid or granted follows what was really removed.
8. Commands that need an inventory answer the console with an error (`sender.as_player()` is `None`).

## Verification status

| Behaviour | Status |
|---|---|
| Template compiles and loads; the console is refused | compiled and run on the server |
| The kit arrives once: sword and 16 bread, a second `/kit` is refused | played by the test client, which reports what it holds |
| The held kit sword is recognised, a plain diamond sword is not | played by the test client |
| The sword is still recognised and the kit still refused after rejoining and after a server restart | played by the test client |
| A full inventory refuses the kit and nothing is handed out | played by the test client |
| 70 diamonds become 64 + 6 emeralds, no diamond is left | played by the test client |
| Unknown id becomes air; namespaced ids in `count_item`; leftovers of `give_item` | run once by hand, not part of the repeated checks |
| The name, lore and enchantment as the client displays them | not run: read back on the server only |
| One stack of 210 arrows given with `give_item(_, true)` arrives as 64 + 64 + 64 + 18 | run once with the test client, not part of the repeated checks |
| An oversized stack put into a slot with `set_item` or `add_item`, as the client shows it | not run |
| Armour and off-hand slots, the ender chest, items in containers | not run |
| Item components beyond those used here (attributes, custom enchantments, models) | not run |
| Bedrock: the kit is given once and the held sword is recognised (answers in chat; the inventory was not read) | played by a headless Bedrock client (join, chat, commands, received screen packets); menu clicks, blocks, movement not run |
