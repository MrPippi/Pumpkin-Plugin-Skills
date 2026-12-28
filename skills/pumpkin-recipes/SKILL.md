---
name: pumpkin-recipes
description: "在 Pumpkin（Rust 寫的 Minecraft 伺服器）插件裡新增合成配方：有序、無序、用標籤或多種物品當材料，並限制誰可以合成。Use when a Pumpkin plugin adds a crafting recipe, when a registered recipe is never offered, when a shaped recipe works only one way round, when the crafted item has lost its custom name, when a furnace ignores a plugin's smelting recipe, or when only some players may craft something. Uses ShapedRecipeBuilder, ShapelessRecipeBuilder, Ingredient, RecipeManager and CraftItemEvent of pumpkin-plugin-api. Not for Paper/Spigot/Bukkit (NamespacedKey, Bukkit.addRecipe, PrepareItemCraftEvent), not for data pack JSON and not for shop menus."
---

# Pumpkin Recipes

## Purpose

Add crafting recipes from a plugin and decide who may use them. Registering almost never fails,
and that is the trap: a recipe with a misspelled result, a smelting recipe, or one that competes
with a vanilla recipe is accepted with `Ok` and then does nothing. The project in
`assets/template/` adds a shaped recipe that works both ways round and is for permitted players
only, and a shapeless recipe with a tag as its ingredient. It is compiled, loaded into the pinned
server release, and played by a test client that lays the items into the grid and takes the result.

## Triggers

- 合成配方、自訂配方、新增配方 / crafting recipe, custom recipe, add a recipe
- 有序配方、無序配方、左右擺法 / shaped recipe, shapeless recipe, mirrored pattern
- 配方註冊成功卻合不出來 / recipe registered but nothing is offered
- 熔煉、高爐、煙燻爐配方沒反應 / smelting, blasting or smoking recipe does nothing
- 限制誰可以合成、禁止合成 / restrict who may craft, forbid crafting
- `ShapedRecipeBuilder`, `ShapelessRecipeBuilder`, `Ingredient`, `get_recipe_manager`, `CraftItemEvent`

## When not to use

- Buying or trading by clicking a button: that is a menu.
- Making or marking an item in code, without the crafting grid: that is item handling.
- Paper, Spigot or Bukkit: `NamespacedKey`, `Bukkit.addRecipe` and `PrepareItemCraftEvent` do not exist here.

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
| Recipe | yes | Ingredients, their places or that the order does not matter, the result and its count |
| Who | no | Whether everyone may craft it or a permission is needed |

## What the server does

| Fact | Consequence | Checked |
|---|---|---|
| **Cooking recipes of plugins have no effect.** `smelting`, `blasting` and `smoking` return `Ok`, are listed in the recipe book, and the furnace, blast furnace and smoker leave input and fuel untouched. A vanilla recipe smelts in the same setup | Do not offer a smelting recipe. Use a crafting recipe, or tell the user it is not possible on this release | run |
| **The result keeps only its item and count.** A sword with a custom name was registered; the crafted one had none | A recipe cannot make a named or marked item. Hand such items out by a command or a menu | run (custom name); lore, enchantments and plugin data not run |
| A pattern matches only as written, not mirrored (vanilla accepts both) | Register a lopsided pattern twice, the second one mirrored | run |
| An unknown result becomes air: `register` returns `Ok` and the recipe is never offered. An unknown ingredient is accepted as well | Check the result as `output` below does | run |
| Registering an id again does not replace anything: both recipes work, also with an id of vanilla (`minecraft:stick`) | A vanilla recipe cannot be replaced or removed this way, and there is no call to remove one | run |
| For the same ingredients the recipe registered first wins, and vanilla comes before every plugin | Check that vanilla does not already use the pattern | run |
| `CraftItemEvent.recipe_id` holds the **item that is made** without `minecraft:` (`flint`), not the id of the recipe | It cannot tell two recipes with the same result apart | run |
| Cancelling `CraftItemEvent` stops a shift click, a left click, a number key and the drop key; the ingredients stay. The result is still shown in the slot. It covers vanilla recipes too | The handler has to be registered as blocking (`true`); otherwise `update` returns an error and the item is crafted | run |
| One shift click that crafts several times fires one event | Do not count crafted items by counting events | run (3 crafts, 1 event) |
| A pattern smaller than the grid may lie anywhere in it, in the player's own grid and in a crafting table | No need for one recipe per position | run |
| `minecraft:` may be left out in ingredients and results; `Ingredient::tag` and `Ingredient::one_of` accept several items for one place | Use a tag instead of one recipe per wool colour or wood kind | run |
| A recipe registered while players are online works at once; their recipe book is told only when they join again | Register in `on_load` | run |
| A missing key and more than nine ingredients are errors of `register` | Pass the error on; do not ignore the `Result` | run |

## Shaped, both ways round

```rust
/// The result of a recipe. `ItemStack::new` turns an unknown name into air, and a recipe that
/// makes air is registered without an error and never offered: find the typo here.
async fn output(item: &str, count: u8) -> Result<ItemStack, String> {
    let stack = ItemStack::new(item, count);
    if stack.get_registry_key().await == "air" {
        return Err(format!("there is no item {item}"));
    }
    Ok(stack)
}

/// Lapis and a glass bottle, corner to corner. The server matches a pattern only as it is
/// written, so a lopsided one is registered a second time, mirrored.
async fn bottle(manager: &RecipeManager) -> Result<(), String> {
    for (name, pattern) in [("bottle", ["L ", " G"]), ("bottle_mirrored", [" L", "G "])] {
        ShapedRecipeBuilder::new(id(name), output(BOTTLE, 1).await?)
            .pattern(pattern)
            .key('L', "minecraft:lapis_lazuli")
            .key('G', "minecraft:glass_bottle")
            .category(RecipeCategory::Misc)
            .register(manager)
            .await
            .map_err(|error| format!("recipe {name}: {error}"))?;
    }
    Ok(())
}
```

A pattern has one string per row and one character per place; a space is an empty place.

## Shapeless, with a tag

```rust
/// Wool of any colour, anywhere in the grid.
async fn string(manager: &RecipeManager) -> Result<(), String> {
    ShapelessRecipeBuilder::new(id("string"), output("string", STRING_PER_WOOL).await?)
        .ingredient(Ingredient::tag("minecraft:wool"))
        .category(RecipeCategory::Misc)
        .register(manager)
        .await
        .map_err(|error| format!("recipe string: {error}"))
}
```

Several of one ingredient: `ingredient_count("minecraft:gravel", 3)`. One of a few items:
`Ingredient::one_of(["feather", "paper"])`.

## Registering

In `on_load`; an error stops the plugin from loading with a message that names the recipe:

```rust
        recipes::register(&context.get_recipe_manager()).await?;
```

## Only for permitted players

```rust
        let Ok(craft) = event.get() else { return };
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
        craft.player.send_system_message(TextComponent::text("You may not craft that."), false);
    }
```

```rust
        // `true`: a blocking handler, the only kind that may cancel.
        context.register_event_handler::<CraftItemEvent, _>(restrict::Restrict, EventPriority::Normal, true);
```

The event names the result, so this covers every recipe that makes that item, vanilla ones
included. The crafter block was not run: do not rely on this to keep an item out of the game.

## Checklist

1. No cooking recipe is promised.
2. The result is a plain item: no custom name, no plugin data.
3. The result was checked not to be air, and every ingredient name was tried in game.
4. A lopsided pattern is registered mirrored as well.
5. Vanilla has no recipe with the same ingredients in the same places.
6. The `Result` of every `register` is handled.
7. A handler that cancels is registered with `true` and compares `recipe_id` with an item name without `minecraft:`.
8. Crafted once by hand, in the player's own grid or at a table.

## Verification status

| Behaviour | Status |
|---|---|
| Template compiles and loads | compiled and run on the server |
| The shapeless recipe makes 4 string from red wool; the shaped one works in the player's own grid and, mirrored, in the corner of a crafting table | played by the test client, which clicks the items into the grid |
| A player without the permission is refused and keeps the ingredients; an operator crafts it | played by the test client |
| Cooking recipes ignored by furnace, blast furnace and smoker, with a vanilla recipe as the control | played by the test client, 300 ticks each |
| Lost custom name, no mirroring, unknown result, same id, vanilla id, same ingredients, late registration | played by the test client |
| Cancelling for four ways of taking the result, and for a vanilla recipe | played by the test client |
| Campfire recipes, the crafter block, clicking a recipe in the recipe book, `show_notification`, `group` | not run |
| How the recipe book looks on a real client | not run: the test client prints what it is sent |
| Bedrock: crafting a plugin's recipe | not run |
