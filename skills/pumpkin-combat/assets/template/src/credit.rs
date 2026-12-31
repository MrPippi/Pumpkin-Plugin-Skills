//! Who hit whom last. The death event names the dead player only, and a player who is pushed over
//! an edge dies of the fall.

use std::{
    collections::HashMap,
    sync::{Mutex, MutexGuard, PoisonError},
    time::{Duration, Instant},
};

use pumpkin_plugin_api::{
    Player, Server, TextComponent,
    command::{CommandError, CommandSender, ConsumedArgs},
    commands::CommandHandler,
    events::{EventHandler, EventRef, PlayerDeathEvent},
    persistent_data::PersistentDataHolder,
};

use crate::{NAMESPACE, only_player};

const KILLS: &str = "kills";
/// A hit counts for this long.
const MEMORY: Duration = Duration::from_secs(10);

struct LastHit {
    by: String,
    at: Instant,
}

/// By the name of the player who was hit.
static LAST_HITS: Mutex<Option<HashMap<String, LastHit>>> = Mutex::new(None);

// Never held across an `.await`.
fn last_hits() -> MutexGuard<'static, Option<HashMap<String, LastHit>>> {
    LAST_HITS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Remembers a hit. Old ones are dropped here, so the map stays as small as the fights are.
pub fn note(attacker: &Player, victim: &Player) {
    let mut hits = last_hits();
    let hits = hits.get_or_insert_with(HashMap::new);
    hits.retain(|_, hit| hit.at.elapsed() < MEMORY);
    hits.insert(victim.get_name(), LastHit { by: attacker.get_name(), at: Instant::now() });
}

/// The name of the player who hit this one last, if that was a moment ago.
fn opponent(player: &Player) -> Option<String> {
    let hits = last_hits();
    let hit = hits.as_ref()?.get(&player.get_name())?;
    (hit.at.elapsed() < MEMORY).then(|| hit.by.clone())
}

pub fn in_fight(player: &Player) -> bool {
    opponent(player).is_some()
}

/// Counts the kill and says so in the death message.
pub struct Deaths;

impl EventHandler<PlayerDeathEvent> for Deaths {
    async fn handle(&self, server: Server, event: EventRef<'_, PlayerDeathEvent>) {
        let Ok(death) = event.get() else { return };
        let Some(killer) = opponent(&death.player) else { return };
        let name = death.player.get_name();
        if let Some(hits) = last_hits().as_mut() {
            hits.remove(&name);
        }
        // The killer may have left the server since.
        if let Some(killer) = server.get_player_by_name(&killer) {
            let kills = killer.get_int(NAMESPACE, KILLS).await.unwrap_or(0) + 1;
            killer.set_int(NAMESPACE, KILLS, kills).await;
        }
        // Only the message can be changed here. Cancelling saves nobody and loses the inventory.
        let message = TextComponent::text(&format!("{name} was beaten by {killer}"));
        if event.update(|death| death.death_message = message).is_err() {
            tracing::error!("the handler must be registered as blocking");
        }
    }
}

pub struct ShowKills;

impl CommandHandler for ShowKills {
    async fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        let player = only_player(&sender)?;
        let kills = player.get_int(NAMESPACE, KILLS).await.unwrap_or(0);
        sender.send_message(TextComponent::text(&format!("Your kills: {kills}")));
        Ok(1)
    }
}
