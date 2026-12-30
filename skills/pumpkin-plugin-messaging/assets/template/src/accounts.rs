//! The coins of the players who are online, saved on the player.

use std::{
    collections::HashMap,
    sync::{Mutex, MutexGuard, PoisonError},
};

use pumpkin_plugin_api::{Player, persistent_data::PersistentDataHolder};

const NAMESPACE: &str = env!("CARGO_PKG_NAME");
const COINS: &str = "coins";
const MOST: i64 = 1_000_000_000;

/// What the plugin goes by, by UUID. The copy on the player is only written.
static ACCOUNTS: Mutex<Option<HashMap<String, i64>>> = Mutex::new(None);

// Never held across an `.await`.
fn accounts() -> MutexGuard<'static, Option<HashMap<String, i64>>> {
    ACCOUNTS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Adds `by`, which can be negative, and returns the new balance. `None` when that is not possible.
pub async fn change(player: &Player, by: i64) -> Option<i64> {
    let id = player.get_id().to_string();
    let known = accounts().as_ref().is_some_and(|all| all.contains_key(&id));
    if !known {
        let saved = player.get_long(NAMESPACE, COINS).await.unwrap_or(0);
        accounts().get_or_insert_with(HashMap::new).entry(id.clone()).or_insert(saved);
    }
    // Checked and changed in one go. With an `.await` in between, two requests could both see the
    // same coins and spend them twice.
    let coins = {
        let mut all = accounts();
        let coins = all.as_mut()?.get_mut(&id)?;
        *coins = coins.checked_add(by).filter(|new| (0..=MOST).contains(new))?;
        *coins
    };
    player.set_long(NAMESPACE, COINS, coins).await;
    Some(coins)
}
