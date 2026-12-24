use pumpkin_plugin_api::{
    Server, TextComponent,
    events::{EventHandler, EventRef, PlayerJoinEvent},
};

/// Replaces the join message everyone sees.
pub struct Welcome;

impl EventHandler<PlayerJoinEvent> for Welcome {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerJoinEvent>) {
        let Ok(join) = event.get() else { return };
        let name = join.player.get_name();
        // A resource such as a text component is moved into the event, so build it inside the closure.
        if event.update(|join| join.join_message = TextComponent::text(&format!("{name} is here"))).is_err() {
            tracing::error!("the join handler is not registered as blocking and cannot edit");
        }
        tracing::info!("welcomed {name}");
    }
}
