mod marker;
mod place;

use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, Result,
    command::{ArgumentType, Command, CommandNode, StringType},
    permission::{Permission, PermissionDefault},
    register_plugin,
};

// A permission node must start with the plugin name and a colon, or the plugin fails to load.
const USE: &str = concat!(env!("CARGO_PKG_NAME"), ":marker");

struct EvalPlugin;

impl Plugin for EvalPlugin {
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
        context.register_permission(&Permission {
            node: USE.to_string(),
            description: "Place a column of blocks with /marker".to_string(),
            default: PermissionDefault::Allow,
            children: Vec::new(),
        })?;

        // Greedy: a single-word argument cannot contain the colon of `minecraft:`.
        let block = CommandNode::argument(marker::BLOCK, &ArgumentType::String(StringType::Greedy)).execute(marker::Place);
        let height = CommandNode::argument(marker::HEIGHT, &ArgumentType::Integer((Some(marker::MIN_HEIGHT), Some(marker::MAX_HEIGHT))))
            .then(block);
        let command = Command::new(&["marker".to_string()], "Place a column of blocks").then(height);
        context.register_command(command, USE.to_string()).await;

        tracing::info!("{} {} loaded", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        Ok(())
    }
}

register_plugin!(EvalPlugin);
