use pumpkin_plugin_api::{
    Player, Server, TextComponent,
    command::{CommandError, CommandSender, ConsumedArgs},
    commands::CommandHandler,
    events::{
        EventHandler, EventRef, InventoryClickEvent, InventoryCloseEvent, InventoryDragEvent, PlayerLeaveEvent,
    },
    host::common::ClickType,
};

use crate::{
    menus::{self, Action},
    shop,
    state::{self, Menu},
};

fn tell(player: &Player, message: &str) {
    player.send_system_message(TextComponent::text(message), false);
}

pub struct OpenShop;

impl CommandHandler for OpenShop {
    async fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        let Some(player) = sender.as_player() else {
            return Err(CommandError::CommandFailed(TextComponent::text("Only players can open the shop.")));
        };
        menus::open(&player, Menu::Shop { page: 0 }).await;
        Ok(1)
    }
}

pub struct Clicks;

impl EventHandler<InventoryClickEvent> for Clicks {
    async fn handle(&self, _server: Server, event: EventRef<'_, InventoryClickEvent>) {
        let Ok(click) = event.get() else { return };
        let key = state::key(&click.player);
        // Not one of this plugin's menus: a chest, or another plugin's menu. Leave it alone.
        let Some(menu) = state::current(key) else { return };

        // Every click while the menu is open is cancelled, the player's own slots included.
        if event.update(|click| click.cancelled = true).is_err() {
            tracing::error!("the click handler is not registered as blocking and cannot cancel");
            return;
        }
        if click.window_type != Some(menus::SCREEN) {
            return;
        }
        let clicked_item = match &click.clicked_item {
            Some(item) => Some(item.get_registry_key().await),
            None => None,
        };
        match menus::action_at(menu, click.slot, clicked_item.as_deref()) {
            Action::Choose(offer) => menus::open(&click.player, Menu::Confirm { offer }).await,
            Action::Page(page) => menus::open(&click.player, Menu::Shop { page }).await,
            Action::Back(page) => menus::open(&click.player, Menu::Shop { page }).await,
            Action::Confirm(offer) => {
                // Only a plain mouse click spends. The drop key, a number key and a shift click
                // on the button arrive here too, and so does a drag that only crosses it, as a
                // right click with the dragged stack on the cursor. All of them stay cancelled.
                let holding = match &click.cursor {
                    Some(stack) => stack.get_count().await > 0,
                    None => false,
                };
                if holding || !matches!(click.click_type, ClickType::Left | ClickType::Right) {
                    return;
                }
                // Only the first click on the button gets past this line.
                if !state::claim(key, menu) {
                    return;
                }
                match shop::buy(&click.player, offer).await {
                    Ok(bought) => tell(
                        &click.player,
                        &format!("Bought {} x{} for {} {}.", bought.item, bought.count, bought.price, menus::currency_name()),
                    ),
                    Err(reason) => tell(&click.player, reason),
                }
                click.player.close_inventory().await;
            }
            Action::None => {}
        }
    }
}

pub struct Drags;

impl EventHandler<InventoryDragEvent> for Drags {
    async fn handle(&self, _server: Server, event: EventRef<'_, InventoryDragEvent>) {
        let Ok(drag) = event.get() else { return };
        if state::current(state::key(&drag.player)).is_some() {
            let _ = event.update(|drag| drag.cancelled = true);
        }
    }
}

pub struct Closes;

impl EventHandler<InventoryCloseEvent> for Closes {
    async fn handle(&self, _server: Server, event: EventRef<'_, InventoryCloseEvent>) {
        if let Ok(close) = event.get() {
            state::closed(state::key(&close.player));
        }
    }
}

pub struct Leaves;

impl EventHandler<PlayerLeaveEvent> for Leaves {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerLeaveEvent>) {
        if let Ok(leave) = event.get() {
            state::forget(state::key(&leave.player));
        }
    }
}
