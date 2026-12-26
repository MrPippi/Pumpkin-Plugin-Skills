mod exchange;
mod stacks;
mod ticket;

use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, Result,
    command::Command,
    permission::{Permission, PermissionDefault},
    register_plugin,
};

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
            authors: Vec::new(),
            description: env!("CARGO_PKG_DESCRIPTION").into(),
            dependencies: Vec::new(),
            permissions: Vec::new(),
        }
    }

    async fn on_load(&self, context: Context) -> Result<()> {
        context.register_permission(&Permission {
            node: USE.to_string(),
            description: "Use /exchange, /ticket and /claim".to_string(),
            default: PermissionDefault::Allow,
            children: Vec::new(),
        })?;

        let exchange = Command::new(&["exchange".to_string()], "Trade all iron ingots for arrows").execute(exchange::Exchange);
        context.register_command(exchange, USE.to_string()).await;
        let ticket = Command::new(&["ticket".to_string()], "Get a prize ticket").execute(ticket::Ticket);
        context.register_command(ticket, USE.to_string()).await;
        let claim = Command::new(&["claim".to_string()], "Trade the held ticket for a diamond").execute(ticket::Claim);
        context.register_command(claim, USE.to_string()).await;

        tracing::info!("{} {} loaded", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        Ok(())
    }
}

register_plugin!(EvalPlugin);
