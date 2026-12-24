mod points;
mod tree;

use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, Result,
    permission::{Permission, PermissionDefault, PermissionLevel},
    register_plugin,
};

// A permission node must start with the plugin name and a colon, or the plugin fails to load.
const USE: &str = concat!(env!("CARGO_PKG_NAME"), ":points");
pub const MANAGE: &str = concat!(env!("CARGO_PKG_NAME"), ":points.manage");

struct MyCommands;

impl Plugin for MyCommands {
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
        // Register the nodes before the command that uses them.
        context.register_permission(&Permission {
            node: USE.to_string(),
            description: "Use /points".to_string(),
            default: PermissionDefault::Allow,
            children: Vec::new(),
        })?;
        context.register_permission(&Permission {
            node: MANAGE.to_string(),
            description: "Give points with /points add".to_string(),
            default: PermissionDefault::Op(PermissionLevel::Two),
            children: Vec::new(),
        })?;

        // One permission guards the whole command; subcommands check their own in the handler.
        context.register_command(tree::build(), USE.to_string()).await;

        tracing::info!("{} {} loaded", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        Ok(())
    }
}

register_plugin!(MyCommands);
