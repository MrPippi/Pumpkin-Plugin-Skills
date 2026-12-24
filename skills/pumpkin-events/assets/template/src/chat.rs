use pumpkin_plugin_api::{
    Server, TextComponent,
    events::{EventHandler, EventRef, PlayerChatEvent},
};

const BANNED: &[&str] = &["spam"];
const SHOUT_PREFIX: char = '!';

/// Stops messages that contain a banned word and tells the sender why.
pub struct Filter;

impl EventHandler<PlayerChatEvent> for Filter {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerChatEvent>) {
        // `get` hands out a copy of the event; changing the copy changes nothing.
        let Ok(chat) = event.get() else { return };
        let lowered = chat.message.to_lowercase();
        if !BANNED.iter().any(|word| lowered.contains(word)) {
            return;
        }
        // `update` reads the event, applies the change and writes it back.
        if event.update(|chat| chat.cancelled = true).is_err() {
            tracing::error!("the chat filter is not registered as blocking and cannot cancel");
            return;
        }
        chat.player.send_system_message(TextComponent::text("That message was not sent."), false);
    }
}

/// Turns `!text` into `TEXT`.
pub struct Shout;

impl EventHandler<PlayerChatEvent> for Shout {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerChatEvent>) {
        let Ok(chat) = event.get() else { return };
        // An earlier handler may have cancelled the event: it still reaches every later handler.
        if chat.cancelled {
            return;
        }
        let Some(text) = chat.message.strip_prefix(SHOUT_PREFIX) else { return };
        let loud = text.to_uppercase();
        if event.update(|chat| chat.message = loud).is_err() {
            tracing::error!("the shout handler is not registered as blocking and cannot edit");
        }
    }
}

/// Logs what became of each message. Registered as non-blocking: it cannot change anything.
pub struct Audit;

impl EventHandler<PlayerChatEvent> for Audit {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerChatEvent>) {
        let Ok(chat) = event.get() else { return };
        let name = chat.player.get_name();
        if chat.cancelled {
            tracing::info!("chat of {name} was stopped: {}", chat.message);
        } else {
            tracing::info!("chat of {name} went out as: {}", chat.message);
        }
    }
}
