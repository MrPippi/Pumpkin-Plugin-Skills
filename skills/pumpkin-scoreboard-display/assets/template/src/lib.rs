mod coins;
mod event;
mod welcome;

use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, Result,
    command::{ArgumentType, Command, CommandNode, StringType},
    events::{EventPriority, PlayerJoinEvent},
    permission::{Permission, PermissionDefault, PermissionLevel},
    register_plugin,
};

// A permission node must start with the plugin name and a colon, or the plugin fails to load.
const USE: &str = concat!(env!("CARGO_PKG_NAME"), ":coins");
const EVENT: &str = concat!(env!("CARGO_PKG_NAME"), ":event");

struct MyDisplay;

impl Plugin for MyDisplay {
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
        // The server keeps the scoreboard across restarts: this creates the objective on the first start.
        coins::prepare(&context.get_server())?;

        context.register_permission(&Permission {
            node: USE.to_string(),
            description: "Use /coins".to_string(),
            default: PermissionDefault::Allow,
            children: Vec::new(),
        })?;
        context.register_permission(&Permission {
            node: EVENT.to_string(),
            description: "Start and stop the event bar".to_string(),
            default: PermissionDefault::Op(PermissionLevel::Two),
            children: Vec::new(),
        })?;

        let amount = CommandNode::argument(coins::AMOUNT, &ArgumentType::Integer((Some(coins::MIN_AMOUNT), Some(coins::MAX_AMOUNT))))
            .execute(coins::Add);
        let coins = Command::new(&["coins".to_string()], "Earn coins").then(CommandNode::literal("add").then(amount));
        context.register_command(coins, USE.to_string()).await;

        let title = CommandNode::argument(event::TITLE, &ArgumentType::String(StringType::Greedy)).execute(event::Start);
        let event = Command::new(&["event".to_string()], "Show an event bar to everyone")
            .then(CommandNode::literal("start").then(title))
            .then(CommandNode::literal("stop").execute(event::Stop));
        context.register_command(event, EVENT.to_string()).await;

        context.register_event_handler::<PlayerJoinEvent, _>(welcome::Welcome, EventPriority::Normal, false);

        tracing::info!("{} {} loaded", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        Ok(())
    }
}

register_plugin!(MyDisplay);
