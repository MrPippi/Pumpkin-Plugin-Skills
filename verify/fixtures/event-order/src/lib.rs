//! Test fixture: shows in which order the server runs event handlers.
//!
//! Four blocking chat handlers each append one letter to the message. They are registered in the
//! order A, B, C, D with priorities that would give another order if priorities were applied. A
//! non-blocking handler, registered before all of them, logs the message it sees.
use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, Result, Server,
    events::{EventHandler, EventPriority, EventRef, PlayerChatEvent},
    register_plugin,
};

struct Append(char);

impl EventHandler<PlayerChatEvent> for Append {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerChatEvent>) {
        let letter = self.0;
        if event.update(|chat| chat.message.push(letter)).is_err() {
            tracing::error!("event-order: handler {letter} could not edit");
        }
    }
}

struct Observe;

impl EventHandler<PlayerChatEvent> for Observe {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerChatEvent>) {
        let Ok(chat) = event.get() else { return };
        tracing::info!("event-order observed: {}", chat.message);
        // A non-blocking handler must not be able to edit
        let refused = event.update(|chat| chat.message.push('X')).is_err();
        tracing::info!("event-order edit by observer refused: {refused}");
    }
}

struct EventOrder;

impl Plugin for EventOrder {
    fn new() -> Self {
        Self
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: env!("CARGO_PKG_NAME").into(),
            version: env!("CARGO_PKG_VERSION").into(),
            authors: vec![env!("CARGO_PKG_AUTHORS").into()],
            description: env!("CARGO_PKG_DESCRIPTION").into(),
            dependencies: Vec::new(),
            permissions: Vec::new(),
        }
    }

    async fn on_load(&self, context: Context) -> Result<()> {
        context.register_event_handler::<PlayerChatEvent, _>(Observe, EventPriority::Highest, false);
        context.register_event_handler::<PlayerChatEvent, _>(Append('A'), EventPriority::Lowest, true);
        context.register_event_handler::<PlayerChatEvent, _>(Append('B'), EventPriority::Highest, true);
        context.register_event_handler::<PlayerChatEvent, _>(Append('C'), EventPriority::Normal, true);
        context.register_event_handler::<PlayerChatEvent, _>(Append('D'), EventPriority::High, true);
        tracing::info!("event-order loaded");
        Ok(())
    }
}

register_plugin!(EventOrder);
