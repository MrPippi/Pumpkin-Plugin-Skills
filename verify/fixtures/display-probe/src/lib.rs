//! Test fixture: `/show <word>` makes one call on a display entity and answers what the server
//! reports. It is no negative control: it must load.
mod acts;

use std::sync::atomic::{AtomicU32, Ordering};

use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, Result, Server, TextComponent,
    command::{Command, CommandError, CommandNode, CommandSender, ConsumedArgs},
    commands::CommandHandler,
    events::{EventHandler, EventPriority, EventRef, PlayerInteractAtEntityEvent, PlayerInteractEntityEvent},
    permission::{Permission, PermissionDefault},
    register_plugin,
};

const USE: &str = concat!(env!("CARGO_PKG_NAME"), ":use");

/// How many clicks and hits on an entity arrived: part of the answer of `/show clicked`.
pub static CLICKS: AtomicU32 = AtomicU32::new(0);

struct Act(&'static str);

impl CommandHandler for Act {
    async fn handle(&self, sender: CommandSender, server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        let text = acts::act(self.0, sender.as_player(), server).await.unwrap_or_else(|error| format!("error {error}"));
        sender.send_message(TextComponent::text(&format!("show {}: {text}", self.0)));
        tracing::info!("show {}: {text}", self.0);
        Ok(1)
    }
}

struct Watch;

impl EventHandler<PlayerInteractEntityEvent> for Watch {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerInteractEntityEvent>) {
        let Ok(click) = event.get() else { return };
        CLICKS.fetch_add(1, Ordering::Relaxed);
        let entity = click.player.get_world().get_entity_by_id(click.entity_id);
        tracing::info!("event click {:?} on {:?}", click.action, entity.map(|entity| entity.get_type()));
    }
}

impl EventHandler<PlayerInteractAtEntityEvent> for Watch {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerInteractAtEntityEvent>) {
        let Ok(click) = event.get() else { return };
        tracing::info!("event click at with hand {}", click.hand);
    }
}

struct DisplayProbe;

impl Plugin for DisplayProbe {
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
        context.register_event_handler::<PlayerInteractEntityEvent, _>(Watch, EventPriority::Normal, true);
        context.register_event_handler::<PlayerInteractAtEntityEvent, _>(Watch, EventPriority::Normal, true);

        context.register_permission(&Permission {
            node: USE.to_string(),
            description: "Use /show".to_string(),
            default: PermissionDefault::Allow,
            children: Vec::new(),
        })?;
        let mut command = Command::new(&["show".to_string()], "One call on a display");
        for word in acts::WORDS {
            command = command.then(CommandNode::literal(word).execute(Act(word)));
        }
        context.register_command(command, USE.to_string()).await;
        tracing::info!("{} {} loaded", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        Ok(())
    }
}

register_plugin!(DisplayProbe);
