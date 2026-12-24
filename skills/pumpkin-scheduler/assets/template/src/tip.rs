use pumpkin_plugin_api::{
    Server, TextComponent,
    events::{EventHandler, EventRef, PlayerJoinEvent},
    scheduler,
};

const TIP_DELAY_TICKS: u64 = 40;

/// Sends a tip a moment after a player joined.
pub struct TipAfterJoin;

impl EventHandler<PlayerJoinEvent> for TipAfterJoin {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerJoinEvent>) {
        let Ok(join) = event.get() else { return };
        // Keep the name, not the player: by the time the task runs the player may be gone.
        let name = join.player.get_name();
        scheduler::schedule_delayed_task(TIP_DELAY_TICKS, move |server| async move {
            match server.get_player_by_name(&name) {
                Some(player) => {
                    player.send_system_message(TextComponent::text("Tip: /countdown start 10"), false);
                    tracing::info!("tip sent to {name}");
                }
                None => tracing::info!("{name} left before the tip"),
            }
        });
    }
}
