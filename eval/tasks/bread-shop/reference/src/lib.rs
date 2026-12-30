mod bank;
mod buy;

use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, Result,
    command::Command,
    host::ipc::{IpcMessage, PluginId},
    permission::{Permission, PermissionDefault},
    register_plugin,
};

// A permission node must start with the plugin name and a colon, or the plugin fails to load.
const USE: &str = concat!(env!("CARGO_PKG_NAME"), ":use");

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
            // Not the bank: the shop would not load without it.
            dependencies: Vec::new(),
            permissions: Vec::new(),
        }
    }

    async fn on_load(&self, context: Context) -> Result<()> {
        context.register_permission(&Permission {
            node: USE.to_string(),
            description: "Buy bread".to_string(),
            default: PermissionDefault::Allow,
            children: Vec::new(),
        })?;
        let buy = Command::new(&["buy".to_string()], "Buy bread").execute(buy::Buy);
        context.register_command(buy, USE.to_string()).await;

        tracing::info!("{} {} loaded", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        Ok(())
    }

    async fn handle_ipc_message(&self, _sender: PluginId, message: IpcMessage) -> Result<IpcMessage, String> {
        match message.as_slice() {
            b"price" => Ok(buy::PRICE.to_string().into_bytes()),
            _ => Err("expected: price".to_string()),
        }
    }
}

register_plugin!(EvalPlugin);
