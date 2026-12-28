# Pumpkin Recipes: Examples

## Example 1: "My recipe is registered but nothing shows up in the result slot"

`register` returned `Ok`, so look at what it does not check, in this order:

1. The result. `ItemStack::new` turns an unknown name into air, and a recipe for air is never offered.
2. The ingredients. A misspelled one is accepted too, and no item ever matches it.
3. The pattern. It matches only as written; the mirrored arrangement needs its own recipe.
4. The station. A cooking recipe is accepted and never used.

The first one can be caught in code:

```rust
async fn output(item: &str, count: u8) -> Result<ItemStack, String> {
    let stack = ItemStack::new(item, count);
    if stack.get_registry_key().await == "air" {
        return Err(format!("there is no item {item}"));
    }
    Ok(stack)
}
```

If the wrong item is offered instead, another recipe has the same ingredients: vanilla comes
first, then the plugin recipes in the order they were registered.

## Example 2: "Let players smelt dirt into an emerald"

```rust,bad
// Returns Ok, appears in the recipe book, and no furnace ever uses it.
CookingRecipeBuilder::smelting("my-recipes:melt", "minecraft:dirt", ItemStack::new("minecraft:emerald", 1))
    .register(&manager)
    .await?;
```

On this server release that does nothing in a furnace, a blast furnace or a smoker. Say so, and
offer what works: a crafting recipe, for example dirt together with coal in the grid. Do not leave
the cooking recipe registered: players see it in their recipe book and burn time on it.

## Example 3: "Crafting should give the Forged Blade, a sword with its own name"

The crafted item is a plain sword: the name set on the result is dropped. Ways that keep the name:

- a command or a menu that takes the ingredients from the inventory and gives the finished item;
- the recipe makes a plain item that the player then trades for the named one.

Do not try to rename the item from `CraftItemEvent`: the event carries the item's name only, not
the stack.

## Example 4: "Only the smith may craft this"

A permission, and a handler that cancels:

```rust
        // Despite its name `recipe_id` holds the item that is made, not the id of the recipe:
        // this covers every recipe that makes a bottle.
        if craft.recipe_id != BOTTLE || craft.player.has_permission(BOTTLE_PERMISSION.to_string()).await {
            return;
        }
        // Works only in a handler registered as blocking. The ingredients stay in the grid.
        if event.update(|craft| craft.cancelled = true).is_err() {
            tracing::error!("the crafting handler is not registered as blocking and cannot cancel");
            return;
        }
```

- `recipe_id` is the result's item name without `minecraft:`. A comparison with
  `my-recipes:bottle` never matches, and the restriction silently does nothing.
- The result stays visible in the slot. Tell the player why nothing happens, as the template does
  with a chat line.
- To forbid a vanilla recipe the same handler is enough; there is no recipe to register.
