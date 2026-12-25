mod kit;
mod sell;
mod stacks;

use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, Result,
    command::{Command, CommandNode},
    permission::{Permission, PermissionDefault},
    register_plugin,
};

// A permission node must start with the plugin name and a colon, or the plugin fails to load.
const USE: &str = concat!(env!("CARGO_PKG_NAME"), ":use");

struct MyItems;

impl Plugin for MyItems {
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
        context.register_permission(&Permission {
            node: USE.to_string(),
            description: "Use /kit and /sell".to_string(),
            default: PermissionDefault::Allow,
            children: Vec::new(),
        })?;

        let kit = Command::new(&["kit".to_string()], "Take the starter kit")
            .execute(kit::Take)
            .then(CommandNode::literal("check").execute(kit::Check));
        context.register_command(kit, USE.to_string()).await;
        let sell = Command::new(&["sell".to_string()], "Sell every diamond for emeralds").execute(sell::Sell);
        context.register_command(sell, USE.to_string()).await;

        tracing::info!("{} {} loaded", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        Ok(())
    }
}

register_plugin!(MyItems);
