mod pillar;
mod place;

use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, Result,
    command::{ArgumentType, Command, CommandNode, StringType},
    permission::{Permission, PermissionDefault, PermissionLevel},
    register_plugin,
};

// A permission node must start with the plugin name and a colon, or the plugin fails to load.
const USE: &str = concat!(env!("CARGO_PKG_NAME"), ":blocks");

struct MyBlocks;

impl Plugin for MyBlocks {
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
            description: "Place and remove pillars with /blocks".to_string(),
            default: PermissionDefault::Op(PermissionLevel::Two),
            children: Vec::new(),
        })?;

        let height = CommandNode::argument(pillar::HEIGHT, &ArgumentType::Integer((Some(pillar::MIN_HEIGHT), Some(pillar::MAX_HEIGHT))))
            .execute(pillar::Build);
        let block = CommandNode::argument(pillar::BLOCK, &ArgumentType::String(StringType::SingleWord)).then(height);
        let command = Command::new(&["blocks".to_string()], "Place and remove a pillar of blocks")
            .then(CommandNode::literal("pillar").then(block))
            .then(CommandNode::literal("clear").execute(pillar::Clear))
            .then(CommandNode::literal("look").execute(pillar::Look));
        context.register_command(command, USE.to_string()).await;

        tracing::info!("{} {} loaded", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        Ok(())
    }
}

register_plugin!(MyBlocks);
