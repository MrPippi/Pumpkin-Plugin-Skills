//! A recipe only some players may use.

use pumpkin_plugin_api::{
    Server, TextComponent,
    events::{CraftItemEvent, EventHandler, EventRef},
};

use crate::{BOTTLE_PERMISSION, recipes::BOTTLE};

pub struct Restrict;

impl EventHandler<CraftItemEvent> for Restrict {
    async fn handle(&self, _server: Server, event: EventRef<'_, CraftItemEvent>) {
        let Ok(craft) = event.get() else { return };
        // Despite its name `recipe_id` holds the item that is made, not the id of the recipe:
        // this covers every recipe that makes a bottle.
        if craft.recipe_id != BOTTLE || craft.player.has_permission(BOTTLE_PERMISSION.to_string()).await {
            return;
        }
        // Works only in a handler registered as blocking. The ingredients stay in the grid.
        if event.update(|craft| craft.cancelled = true).is_err() {
            tracing::error!("the crafting handler is not registered as blocking and cannot cancel");
            return;
        }
        craft.player.send_system_message(TextComponent::text("You may not craft that."), false);
    }
}
