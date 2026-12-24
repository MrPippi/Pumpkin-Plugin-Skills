use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, Result, Server,
    command::{CommandError, CommandSender, ConsumedArgs},
    commands::{Command, CommandHandler},
    events::{EventData, EventHandler, EventPriority, PlayerJoinEvent},
    permission::{Permission, PermissionDefault},
    register_plugin,
    text::TextComponent,
};

const PERMISSION: &str = "eval-plugin:greet";

struct EvalPlugin;

struct Greet;

impl CommandHandler for Greet {
    fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        tracing::info!("eval-plugin greeted {}", sender.get_name());
        sender.send_message(TextComponent::text("Hello from eval-plugin"));
        Ok(1)
    }
}

struct Joins;

impl EventHandler<PlayerJoinEvent> for Joins {
    fn handle(&self, _server: Server, event: EventData<PlayerJoinEvent>) -> EventData<PlayerJoinEvent> {
        tracing::info!("eval-plugin saw {} join", event.player.get_name());
        event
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

    fn on_load(&self, context: Context) -> Result<()> {
        context.register_permission(&Permission {
            node: PERMISSION.to_string(),
            description: "Use /greet".to_string(),
            default: PermissionDefault::Allow,
            children: Vec::new(),
        })?;
        context.register_event_handler::<PlayerJoinEvent, _>(Joins, EventPriority::Normal, false)?;
        let command = Command::new(&["greet".to_string()], "Says hello").execute(Greet);
        context.register_command(command, PERMISSION);
        tracing::info!("eval-plugin ready");
        Ok(())
    }
}

register_plugin!(EvalPlugin);
