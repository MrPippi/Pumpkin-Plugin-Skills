//! Test fixture: `/world <word>` makes one call on the server's worlds and answers what the server
//! reports. It is no negative control: it must load.
mod acts;

use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, Result, Server, TextComponent,
    command::{Command, CommandError, CommandNode, CommandSender, ConsumedArgs},
    commands::CommandHandler,
    events::{EventHandler, EventPriority, EventRef, PlayerChangeWorldEvent, PlayerChangedWorldEvent, WorldInitEvent, WorldLoadEvent, WorldUnloadEvent},
    permission::{Permission, PermissionDefault},
    register_plugin,
};

const USE: &str = concat!(env!("CARGO_PKG_NAME"), ":use");

struct Act(&'static str);

impl CommandHandler for Act {
    async fn handle(&self, sender: CommandSender, server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        let text = acts::act(self.0, sender.as_player(), server).await.unwrap_or_else(|error| format!("error {error}"));
        sender.send_message(TextComponent::text(&format!("world {}: {text}", self.0)));
        tracing::info!("world {}: {text}", self.0);
        Ok(1)
    }
}

struct Watch;

impl EventHandler<PlayerChangeWorldEvent> for Watch {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerChangeWorldEvent>) {
        if let Ok(change) = event.get() {
            tracing::info!("event change world {} -> {}", change.previous_world.get_name(), change.new_world.get_name());
        }
    }
}

impl EventHandler<PlayerChangedWorldEvent> for Watch {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerChangedWorldEvent>) {
        if event.get().is_ok() {
            tracing::info!("event changed world");
        }
    }
}

impl EventHandler<WorldInitEvent> for Watch {
    async fn handle(&self, _server: Server, event: EventRef<'_, WorldInitEvent>) {
        if event.get().is_ok() {
            tracing::info!("event world init");
        }
    }
}

impl EventHandler<WorldLoadEvent> for Watch {
    async fn handle(&self, _server: Server, event: EventRef<'_, WorldLoadEvent>) {
        if event.get().is_ok() {
            tracing::info!("event world load");
        }
    }
}

impl EventHandler<WorldUnloadEvent> for Watch {
    async fn handle(&self, _server: Server, event: EventRef<'_, WorldUnloadEvent>) {
        if event.get().is_ok() {
            tracing::info!("event world unload");
        }
    }
}

struct WorldProbe;

impl Plugin for WorldProbe {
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
        context.register_event_handler::<PlayerChangeWorldEvent, _>(Watch, EventPriority::Normal, true);
        context.register_event_handler::<PlayerChangedWorldEvent, _>(Watch, EventPriority::Normal, true);
        context.register_event_handler::<WorldInitEvent, _>(Watch, EventPriority::Normal, true);
        context.register_event_handler::<WorldLoadEvent, _>(Watch, EventPriority::Normal, true);
        context.register_event_handler::<WorldUnloadEvent, _>(Watch, EventPriority::Normal, true);

        context.register_permission(&Permission {
            node: USE.to_string(),
            description: "Use /world".to_string(),
            default: PermissionDefault::Allow,
            children: Vec::new(),
        })?;
        let mut command = Command::new(&["world".to_string()], "One call on a world");
        for word in acts::WORDS {
            command = command.then(CommandNode::literal(word).execute(Act(word)));
        }
        context.register_command(command, USE.to_string()).await;
        tracing::info!("{} {} loaded", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        Ok(())
    }
}

register_plugin!(WorldProbe);
