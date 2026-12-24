mod chat;
mod protect;
mod welcome;

use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, Result,
    events::{BlockBreakEvent, EventPriority, PlayerChatEvent, PlayerJoinEvent},
    permission::{Permission, PermissionDefault, PermissionLevel},
    register_plugin,
};

struct MyEvents;

impl Plugin for MyEvents {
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
            node: protect::BYPASS.to_string(),
            description: "Break protected blocks".to_string(),
            default: PermissionDefault::Op(PermissionLevel::Two),
            children: Vec::new(),
        })?;

        // The last argument decides what a handler may do: `true` can change and cancel the event,
        // `false` only sees the result.
        //
        // Handlers that change an event run one after another in the order of these lines; the
        // priority argument does not reorder them. Register the filter before the handler that
        // rewrites what the filter let through.
        context.register_event_handler::<PlayerChatEvent, _>(chat::Filter, EventPriority::Normal, true);
        context.register_event_handler::<PlayerChatEvent, _>(chat::Shout, EventPriority::Normal, true);
        // Runs after every handler registered with `true`, whatever the order of registration.
        context.register_event_handler::<PlayerChatEvent, _>(chat::Audit, EventPriority::Normal, false);

        context.register_event_handler::<PlayerJoinEvent, _>(welcome::Welcome, EventPriority::Normal, true);
        context.register_event_handler::<BlockBreakEvent, _>(protect::Protect, EventPriority::Normal, true);

        tracing::info!("{} {} loaded", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        Ok(())
    }
}

register_plugin!(MyEvents);
