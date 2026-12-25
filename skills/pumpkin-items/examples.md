# Pumpkin Items: Examples

## Example 1: "The reward command runs, but the player gets nothing"

Cause: the id is not an item. `ItemStack::new` then makes air, and giving air shows nothing.

```rust,bad
inventory.give_item(ItemStack::new("golden_aple", 3), true).await; // air, no error
```

Fix: build every stack through one function that compares the key.

```rust
pub async fn stack_of(item: &str, count: u8) -> Result<ItemStack, String> {
    let stack = ItemStack::new(item, count);
    let key = stack.get_registry_key().await;
    if key == item { Ok(stack) } else { Err(format!("{item} is not an item (the server made {key} of it)")) }
}
```

For ids that come from a settings file, call it once when the plugin loads and fail the load on an
error, so that the typo shows up at start and not when the first player earns the reward.

## Example 2: "`count_item` is always 0 although the player has the item"

Cause: the id has a namespace.

```rust,bad
let coins = storage.count_item("minecraft:gold_nugget"); // 0
```

`count_item` and `contains_item` compare with the key as the server stores it, which has no
namespace. `remove_by_id` accepts both forms, so code that removes without counting seems to work.
Write the id once, bare:

```rust
// Without `minecraft:`, see kit.rs.
const GOODS: &str = "diamond";
const PAY: &str = "emerald";
```

## Example 3: A wand that does something when used

Request: "Give admins a magic wand; right-clicking with it launches the player."

- Build the wand like the template's sword and mark it with custom data.
- In the handler of the interaction event, take the held item and call the recognition function.
  Do not compare the display name: anyone can rename a stick.

```rust
async fn is_blade(stack: &ItemStack) -> bool {
    stack.get_string(NAMESPACE, ITEM_MARK).await.as_deref() == Some(BLADE)
}
```

- Use one mark key for the plugin and a different value per item kind (`wand`, `blade`), so that
  one read tells which of your items it is.

Which interaction event fires for a right click with an item, and with which fields, is not
covered here (not run).

## Example 4: Taking a price that may not be there

Request: "`/upgrade` costs 5 iron ingots."

```rust,bad
if storage.remove_by_id("iron_ingot".to_string(), 5).await == 5 { /* wrong: 5 means none was removed */ }
```

Count first and refuse without touching anything when there are fewer than 5. Then remove, and
treat a result other than 0 as "the inventory changed in between": give back what was removed
(5 minus the result) and refuse.
