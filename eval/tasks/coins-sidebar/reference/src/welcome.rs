//! What a player sees on joining: the restored score and the running event.

use pumpkin_plugin_api::{
    Server,
    events::{EventHandler, EventRef, PlayerJoinEvent},
};

use crate::{coins, event};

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

        // A bar only reaches the players it was given: someone who joins later is not one of them.
        event::show_to(&server, &name).await;
    }
}
