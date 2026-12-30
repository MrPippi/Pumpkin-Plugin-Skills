//! The recipes. All of them are crafting recipes: the server ignores cooking recipes of plugins.

use pumpkin_plugin_api::{
    ItemStack,
    recipe::{Ingredient, RecipeCategory, RecipeManager, ShapedRecipeBuilder, ShapelessRecipeBuilder},
};

/// What the restricted recipe makes, as `CraftItemEvent` names it: without `minecraft:`.
pub const BOTTLE: &str = "experience_bottle";
const STRING_PER_WOOL: u8 = 4;

/// Recipe ids are `namespace:name`. The plugin name as namespace keeps plugins apart.
fn id(name: &str) -> String {
    format!("{}:{name}", env!("CARGO_PKG_NAME"))
}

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

/// Wool of any colour, anywhere in the grid.
async fn string(manager: &RecipeManager) -> Result<(), String> {
    ShapelessRecipeBuilder::new(id("string"), output("string", STRING_PER_WOOL).await?)
        .ingredient(Ingredient::tag("minecraft:wool"))
        .category(RecipeCategory::Misc)
        .register(manager)
        .await
        .map_err(|error| format!("recipe string: {error}"))
}

/// Registers everything. Called when the plugin loads, so on every server start.
pub async fn register(manager: &RecipeManager) -> Result<(), String> {
    bottle(manager).await?;
    string(manager).await
}
