mod accounts;
mod commands;
mod requests;

use std::sync::OnceLock;

use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, Result, Server,
    command::{ArgumentType, Command, CommandNode, StringType},
    host::ipc::{IpcMessage, PluginId},
    permission::{Permission, PermissionDefault, PermissionLevel},
    register_plugin,
};

// A permission node must start with the plugin name and a colon, or the plugin fails to load.
const USE: &str = concat!(env!("CARGO_PKG_NAME"), ":use");
const STAFF: &str = concat!(env!("CARGO_PKG_NAME"), ":staff");
const LARGEST_GIFT: i32 = 1_000_000;

/// A message comes without a `Server`, so the plugin keeps the one it gets when it loads.
static SERVER: OnceLock<Server> = OnceLock::new();

struct MyBank;

impl Plugin for MyBank {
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
        // First: messages can come as soon as this function has returned.
        let _ = SERVER.set(context.get_server());

        context.register_permission(&Permission {
            node: USE.to_string(),
            description: "See your coins".to_string(),
            default: PermissionDefault::Allow,
            children: Vec::new(),
        })?;
        context.register_permission(&Permission {
            node: STAFF.to_string(),
            description: "Give coins to players".to_string(),
            default: PermissionDefault::Op(PermissionLevel::Two),
            children: Vec::new(),
        })?;
        let coins = Command::new(&["coins".to_string()], "Your coins").execute(commands::Show);
        context.register_command(coins, USE.to_string()).await;

        let amount = CommandNode::argument(commands::AMOUNT, &ArgumentType::Integer((Some(1), Some(LARGEST_GIFT)))).execute(commands::Give);
        let player = CommandNode::argument(commands::PLAYER, &ArgumentType::String(StringType::SingleWord)).then(amount);
        let give = Command::new(&["coins-give".to_string()], "Give coins to a player").then(player);
        context.register_command(give, STAFF.to_string()).await;

        tracing::info!("{} {} loaded", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        Ok(())
    }

    /// Runs for every message to this plugin. The asking plugin waits for the answer.
    async fn handle_ipc_message(&self, sender: PluginId, message: IpcMessage) -> Result<IpcMessage, String> {
        let server = SERVER.get().ok_or("not ready")?;
        requests::answer(server, &sender, &message).await.map(String::into_bytes)
    }
}

register_plugin!(MyBank);
