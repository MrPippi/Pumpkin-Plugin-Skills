//! Which player has which of this plugin's menus open.
//!
//! A click event carries the window type but no title and no menu id, so this table is the only
//! way to tell this plugin's menu from a chest or another plugin's menu of the same size.

use std::{
    collections::BTreeMap,
    sync::{Mutex, MutexGuard, PoisonError},
};

use pumpkin_plugin_api::Player;

pub type PlayerKey = (u64, u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Menu {
    Shop { page: usize },
    Confirm { offer: usize },
    /// A purchase is running; clicks are cancelled and nothing else happens.
    Busy,
}

struct OpenMenu {
    menu: Menu,
    /// The close event of the screen this menu replaced has not arrived yet.
    replacing: bool,
}

static OPEN: Mutex<BTreeMap<PlayerKey, OpenMenu>> = Mutex::new(BTreeMap::new());

// Never held across an `.await`.
fn table() -> MutexGuard<'static, BTreeMap<PlayerKey, OpenMenu>> {
    OPEN.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn key(player: &Player) -> PlayerKey {
    let id = player.get_id();
    (id.high, id.low)
}

pub fn current(key: PlayerKey) -> Option<Menu> {
    table().get(&key).map(|open| open.menu)
}

/// Call right before `open_gui`. `replacing` is whether the player has a screen open now:
/// opening over it fires that screen's close event before the new menu takes effect.
pub fn opening(key: PlayerKey, menu: Menu, replacing: bool) {
    table().insert(key, OpenMenu { menu, replacing });
}

/// Call from the close event.
pub fn closed(key: PlayerKey) {
    let mut table = table();
    match table.get_mut(&key) {
        // The close belongs to the screen that was replaced; the record is of the new menu.
        Some(open) if open.replacing => open.replacing = false,
        _ => {
            table.remove(&key);
        }
    }
}

/// Moves the player from `expected` to `Busy`. False when the menu is not `expected` any more,
/// so a second click on the same button cannot start the same action twice.
pub fn claim(key: PlayerKey, expected: Menu) -> bool {
    match table().get_mut(&key) {
        Some(open) if open.menu == expected => {
            open.menu = Menu::Busy;
            true
        }
        _ => false,
    }
}

pub fn forget(key: PlayerKey) {
    table().remove(&key);
}

pub fn clear() {
    table().clear();
}
