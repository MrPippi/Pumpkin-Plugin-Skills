//! Test fixture: registers one recipe per question about the server and logs what each call
//! returned. Crafting them is up to the test client. It is no negative control: it must load.
mod late;

use std::sync::atomic::Ordering;

use pumpkin_plugin_api::{
    Context, ItemStack, Plugin, PluginMetadata, Result, TextComponent,
    command::{Command, CommandNode},
    events::{CraftItemEvent, EventHandler, EventPriority, EventRef, FurnaceSmeltEvent},
    permission::{Permission, PermissionDefault},
    recipe::{CookingRecipeBuilder, Ingredient, RecipeCategory, RecipeError, RecipeManager, ShapedRecipeBuilder, ShapelessRecipeBuilder},
    register_plugin,
};

const USE: &str = concat!(env!("CARGO_PKG_NAME"), ":use");

pub fn report(what: &str, result: core::result::Result<(), RecipeError>) {
    match result {
        Ok(()) => tracing::info!("recipe {what}: ok"),
        Err(error) => tracing::info!("recipe {what}: error {error}"),
    }
}

/// A shapeless recipe of `count` times `input`.
pub fn shapeless(id: &str, input: &str, count: usize, output: ItemStack) -> ShapelessRecipeBuilder {
    ShapelessRecipeBuilder::new(id, output).ingredient_count(input, count)
}

async fn crafting(manager: &RecipeManager) {
    report("shapeless", shapeless("recipe-probe:flint", "minecraft:gravel", 3, ItemStack::new("minecraft:flint", 1)).category(RecipeCategory::Misc).register(manager).await);
    report("bare names", shapeless("recipe-probe:bare", "dirt", 2, ItemStack::new("emerald", 2)).register(manager).await);
    report("shaped", ShapedRecipeBuilder::new("recipe-probe:gem", ItemStack::new("minecraft:diamond", 1)).pattern(["CC", "CC"]).key('C', "minecraft:cobblestone").register(manager).await);
    // Not the same when mirrored
    report("lopsided", ShapedRecipeBuilder::new("recipe-probe:lopsided", ItemStack::new("minecraft:clock", 1)).pattern(["GB", " B"]).key('G', "minecraft:glass").key('B', "minecraft:bone").register(manager).await);
    report("tag", ShapelessRecipeBuilder::new("recipe-probe:tagged", ItemStack::new("minecraft:apple", 1)).ingredient(Ingredient::tag("minecraft:logs")).ingredient("minecraft:stick").register(manager).await);
    report("one of", ShapelessRecipeBuilder::new("recipe-probe:either", ItemStack::new("minecraft:arrow", 1)).ingredient(Ingredient::one_of(["feather", "minecraft:paper"])).ingredient("minecraft:stick").register(manager).await);

    let named = ItemStack::new("minecraft:iron_sword", 1);
    named.set_custom_name(Some(TextComponent::text("Forged Blade"))).await;
    tracing::info!("named output before registering: {:?}", named.get_custom_name().await.map(|name| name.get_text()));
    report("named output", shapeless("recipe-probe:blade", "minecraft:netherrack", 2, named).register(manager).await);
}

/// What a careful server might refuse.
async fn doubtful(manager: &RecipeManager) {
    report("unknown output", shapeless("recipe-probe:no-output", "minecraft:red_sand", 2, ItemStack::new("minecraft:no_such_item", 1)).register(manager).await);
    report("unknown input", shapeless("recipe-probe:no-input", "minecraft:no_such_item", 2, ItemStack::new("minecraft:bone", 1)).register(manager).await);
    report("id without namespace", shapeless("plainid", "minecraft:sand", 2, ItemStack::new("minecraft:gold_ingot", 1)).register(manager).await);
    report("same id again", shapeless("recipe-probe:flint", "minecraft:clay_ball", 2, ItemStack::new("minecraft:brick", 1)).register(manager).await);
    report("same input again", shapeless("recipe-probe:flint-rival", "minecraft:gravel", 3, ItemStack::new("minecraft:bone", 1)).register(manager).await);
    report("vanilla id", shapeless("minecraft:stick", "minecraft:snowball", 2, ItemStack::new("minecraft:string", 1)).register(manager).await);
    report("vanilla input", ShapedRecipeBuilder::new("recipe-probe:stick-rival", ItemStack::new("minecraft:bone", 1)).pattern(["P", "P"]).key('P', "minecraft:oak_planks").register(manager).await);
    report("missing key", ShapedRecipeBuilder::new("recipe-probe:broken", ItemStack::new("minecraft:diamond", 1)).pattern(["AB"]).key('A', "minecraft:dirt").register(manager).await);
    report("ten inputs", shapeless("recipe-probe:many", "minecraft:dirt", 10, ItemStack::new("minecraft:diamond", 1)).register(manager).await);
}

async fn cooking(manager: &RecipeManager) {
    let emerald = || ItemStack::new("minecraft:emerald", 1);
    report("smelting", CookingRecipeBuilder::smelting("recipe-probe:melt", "minecraft:dirt", emerald()).cooking_time(20).experience(0.5).register(manager).await);
    report("blasting", CookingRecipeBuilder::blasting("recipe-probe:blast", "minecraft:dirt", emerald()).cooking_time(20).register(manager).await);
    report("smoking", CookingRecipeBuilder::smoking("recipe-probe:smoke", "minecraft:dirt", emerald()).cooking_time(20).register(manager).await);
}

struct Crafted;

impl EventHandler<CraftItemEvent> for Crafted {
    async fn handle(&self, _server: pumpkin_plugin_api::Server, event: EventRef<'_, CraftItemEvent>) {
        let Ok(craft) = event.get() else { return };
        late::EVENTS.fetch_add(1, Ordering::Relaxed);
        tracing::info!("event craft {:?} by {}", craft.recipe_id, craft.player.get_name());
        if late::DENY.load(Ordering::Relaxed) {
            let denied = event.update(|craft| craft.cancelled = true).is_ok();
            tracing::info!("event craft cancelled: {denied}");
        }
    }
}

struct Smelted;

impl EventHandler<FurnaceSmeltEvent> for Smelted {
    async fn handle(&self, _server: pumpkin_plugin_api::Server, event: EventRef<'_, FurnaceSmeltEvent>) {
        let Ok(smelt) = event.get() else { return };
        tracing::info!("event smelt {:?} to {:?}", smelt.source_item, smelt.result_item);
    }
}

struct RecipeProbe;

impl Plugin for RecipeProbe {
    fn new() -> Self {
        Self
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: env!("CARGO_PKG_NAME").into(),
            version: env!("CARGO_PKG_VERSION").into(),
            authors: Vec::new(),
            description: env!("CARGO_PKG_DESCRIPTION").into(),
            dependencies: Vec::new(),
            permissions: Vec::new(),
        }
    }

    async fn on_load(&self, context: Context) -> Result<()> {
        let manager = context.get_recipe_manager();
        crafting(&manager).await;
        doubtful(&manager).await;
        cooking(&manager).await;

        context.register_event_handler::<CraftItemEvent, _>(Crafted, EventPriority::Normal, true);
        context.register_event_handler::<FurnaceSmeltEvent, _>(Smelted, EventPriority::Normal, false);

        context.register_permission(&Permission {
            node: USE.to_string(),
            description: "Use /recipes".to_string(),
            default: PermissionDefault::Allow,
            children: Vec::new(),
        })?;
        let command = Command::new(&["recipes".to_string()], "Recipes while the server runs")
            .then(CommandNode::literal("late").execute(late::Late))
            .then(CommandNode::literal("count").execute(late::Count))
            .then(CommandNode::literal("deny").execute(late::Deny))
            .then(CommandNode::literal("names").execute(late::Names));
        context.register_command(command, USE.to_string()).await;
        tracing::info!("{} {} loaded", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        Ok(())
    }
}

register_plugin!(RecipeProbe);
