mod home;
mod state;

use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, Result,
    command::{ArgumentType, Command, CommandNode, StringType},
    permission::{Permission, PermissionDefault, PermissionLevel},
    register_plugin,
};

// A permission node must start with the plugin name and a colon, or the plugin fails to load.
const HOME: &str = concat!(env!("CARGO_PKG_NAME"), ":home");
const STAFF: &str = concat!(env!("CARGO_PKG_NAME"), ":staff");

struct MyPlayer;

impl Plugin for MyPlayer {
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
            node: HOME.to_string(),
            description: "Set a home and return to it".to_string(),
            default: PermissionDefault::Allow,
            children: Vec::new(),
        })?;
        context.register_permission(&Permission {
            node: STAFF.to_string(),
            description: "Heal yourself and switch your game mode".to_string(),
            default: PermissionDefault::Op(PermissionLevel::Two),
            children: Vec::new(),
        })?;

        let home = Command::new(&["home".to_string()], "Return to your home")
            .execute(home::Go)
            .then(CommandNode::literal("set").execute(home::Set));
        context.register_command(home, HOME.to_string()).await;

        let heal = Command::new(&["heal".to_string()], "Restore your health and hunger").execute(state::Heal);
        context.register_command(heal, STAFF.to_string()).await;

        let mode = CommandNode::argument(state::MODE, &ArgumentType::String(StringType::SingleWord)).execute(state::Mode);
        let gm = Command::new(&["gm".to_string()], "Switch your game mode").then(mode);
        context.register_command(gm, STAFF.to_string()).await;

        tracing::info!("{} {} loaded", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        Ok(())
    }
}

register_plugin!(MyPlayer);
