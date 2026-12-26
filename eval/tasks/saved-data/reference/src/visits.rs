//! Data of one player: kept on the player, saved by the server with the player's own data.

use pumpkin_plugin_api::{
    Server, TextComponent,
    events::{EventHandler, EventRef, PlayerJoinEvent},
    persistent_data::PersistentDataHolder,
};

use crate::motd;

// Namespace and key of the value. The namespace keeps plugins apart; use the plugin name.
const NAMESPACE: &str = env!("CARGO_PKG_NAME");
const VISITS: &str = "visits";

/// Counts how often a player joined and greets them with the count.
pub struct CountVisit;

impl EventHandler<PlayerJoinEvent> for CountVisit {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerJoinEvent>) {
        let Ok(join) = event.get() else { return };
        let player = &join.player;

        // `None`: never set, or set with another type.
        let visits = player.get_int(NAMESPACE, VISITS).await.unwrap_or(0).saturating_add(1);
        player.set_int(NAMESPACE, VISITS, visits).await;

        let name = player.get_name();
        player.send_system_message(TextComponent::text(&format!("Welcome {name}, this is visit {visits}.")), false);
        if let Some(text) = motd::get() {
            player.send_system_message(TextComponent::text(&format!("Message of the day: {text}")), false);
        }
        tracing::info!("{name} joined, visit {visits}");
    }
}
