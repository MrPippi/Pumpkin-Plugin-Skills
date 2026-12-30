mod recipes;
mod restrict;

use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, Result,
    events::{CraftItemEvent, EventPriority},
    permission::{Permission, PermissionDefault, PermissionLevel},
    register_plugin,
};

// A permission node must start with the plugin name and a colon, or the plugin fails to load.
pub const BOTTLE_PERMISSION: &str = concat!(env!("CARGO_PKG_NAME"), ":craft.bottle");

struct MyRecipes;

impl Plugin for MyRecipes {
    fn new() -> Self {
        Self
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: env!("CARGO_PKG_NAME").into(),
            version: env!("CARGO_PKG_VERSION").into(),
            authors: env!("CARGO_PKG_AUTHORS")
                .split(':')
                .filter(|author| !author.is_empty())
                .map(Into::into)
                .collect(),
            description: env!("CARGO_PKG_DESCRIPTION").into(),
            dependencies: Vec::new(),
            permissions: Vec::new(),
        }
    }

    async fn on_load(&self, context: Context) -> Result<()> {
        recipes::register(&context.get_recipe_manager()).await?;

        context.register_permission(&Permission {
            node: BOTTLE_PERMISSION.to_string(),
            description: "Craft a bottle o' enchanting".to_string(),
            default: PermissionDefault::Op(PermissionLevel::Two),
            children: Vec::new(),
        })?;
        // `true`: a blocking handler, the only kind that may cancel.
        context.register_event_handler::<CraftItemEvent, _>(restrict::Restrict, EventPriority::Normal, true);

        tracing::info!("{} {} loaded", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        Ok(())
    }
}

register_plugin!(MyRecipes);
