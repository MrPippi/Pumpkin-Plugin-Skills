//! What a player sees on joining: the restored score, a title, and the running event.

use pumpkin_plugin_api::{
    Server, TextComponent,
    events::{EventHandler, EventRef, PlayerJoinEvent},
};

use crate::{coins, event};

const FADE_IN_TICKS: i32 = 10;
const STAY_TICKS: i32 = 60;
const FADE_OUT_TICKS: i32 = 10;

pub struct Welcome;

impl EventHandler<PlayerJoinEvent> for Welcome {
    async fn handle(&self, server: Server, event: EventRef<'_, PlayerJoinEvent>) {
        let Ok(join) = event.get() else { return };
        let player = &join.player;
        let name = player.get_name();

        match coins::restore(&server, player).await {
            Ok(coins) => tracing::info!("{name} joined with {coins} coin(s)"),
            Err(error) => tracing::error!("the coins of {name} were not restored: {error}"),
        }

        // Times first: they apply to the title that follows.
        player.send_title_animation(FADE_IN_TICKS, STAY_TICKS, FADE_OUT_TICKS);
        player.show_title(TextComponent::text(&format!("Welcome {name}")));
        player.show_subtitle(TextComponent::text("Earn coins with /coins add"));

        // A bar only reaches the players it was given: someone who joins later is not one of them.
        event::show_to(&server, &name).await;
    }
}
