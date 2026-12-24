mod countdown;
mod tip;

use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, Result,
    command::{ArgumentType, Command, CommandNode},
    events::{EventPriority, PlayerJoinEvent},
    permission::{Permission, PermissionDefault},
    register_plugin,
};

// A permission node must start with the plugin name and a colon, or the plugin fails to load.
const PERMISSION: &str = concat!(env!("CARGO_PKG_NAME"), ":countdown");

struct MyScheduler;

impl Plugin for MyScheduler {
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
            node: PERMISSION.to_string(),
            description: "Start and stop the countdown".to_string(),
            default: PermissionDefault::Allow,
            children: Vec::new(),
        })?;

        let seconds = CommandNode::argument(
            countdown::SECONDS,
            &ArgumentType::Integer((Some(countdown::MIN_SECONDS), Some(countdown::MAX_SECONDS))),
        )
        .execute(countdown::Start);
        let command = Command::new(&["countdown".to_string()], "Count down in chat")
            .then(CommandNode::literal("start").then(seconds))
            .then(CommandNode::literal("stop").execute(countdown::Stop));
        context.register_command(command, PERMISSION.to_string()).await;

        context.register_event_handler::<PlayerJoinEvent, _>(tip::TipAfterJoin, EventPriority::Normal, false);

        tracing::info!("{} {} loaded", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        Ok(())
    }
}

register_plugin!(MyScheduler);
