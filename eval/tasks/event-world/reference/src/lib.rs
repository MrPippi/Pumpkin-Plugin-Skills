mod arena;
mod travel;

use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, Result,
    command::{Command, CommandNode},
    events::{EventPriority, PlayerJoinEvent},
    permission::{Permission, PermissionDefault, PermissionLevel},
    register_plugin,
};

// A permission node must start with the plugin name and a colon, or the plugin fails to load.
const JOIN: &str = concat!(env!("CARGO_PKG_NAME"), ":join");
const STAFF: &str = concat!(env!("CARGO_PKG_NAME"), ":staff");

struct EvalPlugin;

impl Plugin for EvalPlugin {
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
            node: JOIN.to_string(),
            description: "Enter and leave the arena".to_string(),
            default: PermissionDefault::Allow,
            children: Vec::new(),
        })?;
        context.register_permission(&Permission {
            node: STAFF.to_string(),
            description: "Open and close the arena".to_string(),
            default: PermissionDefault::Op(PermissionLevel::Two),
            children: Vec::new(),
        })?;

        let arena = Command::new(&["event".to_string()], "Enter or leave the event")
            .then(CommandNode::literal("join").execute(travel::Join))
            .then(CommandNode::literal("leave").execute(travel::Leave));
        context.register_command(arena, JOIN.to_string()).await;

        let admin = Command::new(&["event-admin".to_string()], "Start or stop the event")
            .then(CommandNode::literal("start").execute(arena::Open))
            .then(CommandNode::literal("stop").execute(arena::Close));
        context.register_command(admin, STAFF.to_string()).await;

        context.register_event_handler::<PlayerJoinEvent, _>(travel::BringBack, EventPriority::Normal, false);

        tracing::info!("{} {} loaded", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        Ok(())
    }
}

register_plugin!(EvalPlugin);
