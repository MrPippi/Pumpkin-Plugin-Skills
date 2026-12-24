//! Reference solution of the upgrade task. Used only to check the graders; never shown to the agent.
use pumpkin_plugin_api::{
    Context, EventPriority, Plugin, PluginMetadata, Result, Server, TextComponent,
    command::{Command, CommandError, CommandSender, ConsumedArgs},
    commands::CommandHandler,
    events::{EventHandler, EventRef, PlayerJoinEvent},
    permission::{Permission, PermissionDefault},
    register_plugin,
};

const PERMISSION: &str = "eval-plugin:greet";

struct EvalPlugin;

struct Greet;

impl CommandHandler for Greet {
    async fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        tracing::info!("eval-plugin greeted {}", sender.get_name());
        sender.send_message(TextComponent::text("Hello from eval-plugin"));
        Ok(1)
    }
}

struct Joins;

impl EventHandler<PlayerJoinEvent> for Joins {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerJoinEvent>) {
        if let Ok(join) = event.get() {
            tracing::info!("eval-plugin saw {} join", join.player.get_name());
        }
    }
}

impl Plugin for EvalPlugin {
    fn new() -> Self {
        Self
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "eval-plugin".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            authors: Vec::new(),
            description: env!("CARGO_PKG_DESCRIPTION").into(),
            dependencies: Vec::new(),
            permissions: Vec::new(),
        }
    }

    async fn on_load(&self, context: Context) -> Result<()> {
        context.register_permission(&Permission {
            node: PERMISSION.to_string(),
            description: "Use /greet".to_string(),
            default: PermissionDefault::Allow,
            children: Vec::new(),
        })?;
        context.register_event_handler::<PlayerJoinEvent, _>(Joins, EventPriority::Normal, false);
        let command = Command::new(&["greet".to_string()], "Says hello").execute(Greet);
        context.register_command(command, PERMISSION.to_string()).await;
        tracing::info!("eval-plugin ready");
        Ok(())
    }
}

register_plugin!(EvalPlugin);
