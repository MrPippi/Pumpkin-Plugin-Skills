//! A boss bar that stays until it is stopped.

use std::sync::{Arc, Mutex, PoisonError};

use pumpkin_plugin_api::{
    Server, TextComponent,
    command::{Arg, CommandError, CommandSender, ConsumedArgs},
    commands::CommandHandler,
    host::boss_bar::{BossBar, BossBarColor, BossBarDivision},
};

pub const TITLE: &str = "title";

const FULL: f32 = 1.0;

/// The bar disappears from every screen as soon as its handle is dropped, so the handle is kept
/// here for as long as the event runs. It must be a `static`: a `thread_local!` is empty again
/// in the next handler call. `Arc` lets a handler take a copy and release the lock before it awaits.
static RUNNING: Mutex<Option<Arc<BossBar>>> = Mutex::new(None);

fn running() -> Option<Arc<BossBar>> {
    RUNNING.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

/// Stores or takes the handle. Never held across an `.await`.
fn swap(bar: Option<Arc<BossBar>>) -> Option<Arc<BossBar>> {
    std::mem::replace(&mut *RUNNING.lock().unwrap_or_else(PoisonError::into_inner), bar)
}

fn failed(message: &str) -> CommandError {
    CommandError::CommandFailed(TextComponent::text(message))
}

/// Shows the running bar, if there is one, to a player who just joined.
///
/// A player who left is still on the bar's list, and adding someone who is on the list sends
/// nothing: take the player off first. Each call consumes a player handle, hence the lookup.
pub async fn show_to(server: &Server, name: &str) {
    let Some(bar) = running() else { return };
    if let Some(player) = server.get_player_by_name(name) {
        bar.remove_player(player).await;
    }
    if let Some(player) = server.get_player_by_name(name) {
        bar.add_player(player).await;
    }
}

pub struct Start;

impl CommandHandler for Start {
    async fn handle(&self, sender: CommandSender, server: Server, args: ConsumedArgs) -> Result<i32, CommandError> {
        let Arg::Simple(title) = args.get_value(TITLE) else {
            return Err(failed("Say what the event is called."));
        };
        if title.trim().is_empty() {
            return Err(failed("Say what the event is called."));
        }
        if running().is_some() {
            return Err(failed("An event is already running."));
        }
        let bar = Arc::new(BossBar::new(TextComponent::text(title.trim()), BossBarColor::Yellow, BossBarDivision::NoDivision));
        // Store the handle before the first await: a second start then finds it.
        swap(Some(Arc::clone(&bar)));
        bar.set_health(FULL).await;
        for player in server.get_all_players() {
            bar.add_player(player).await;
        }
        sender.send_message(TextComponent::text("Event started."));
        Ok(1)
    }
}

pub struct Stop;

impl CommandHandler for Stop {
    async fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        // Take the handle out first: a player who joins now is no longer added.
        let Some(bar) = swap(None) else {
            return Err(failed("No event is running."));
        };
        bar.remove_all().await;
        sender.send_message(TextComponent::text("Event stopped."));
        Ok(1)
    }
}
