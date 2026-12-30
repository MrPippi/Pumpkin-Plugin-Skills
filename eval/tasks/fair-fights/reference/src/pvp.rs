//! Whether a player wants to fight others, and whether they are guarded. Saved on the player, so it lasts over a restart.

use pumpkin_plugin_api::{
    Player, Server, TextComponent,
    command::{CommandError, CommandSender, ConsumedArgs},
    commands::CommandHandler,
    persistent_data::PersistentDataHolder,
};

use crate::{NAMESPACE, only_player};

const PVP: &str = "pvp";
const GUARD: &str = "guard";

/// Off until the player says otherwise.
pub async fn agreed(player: &Player) -> bool {
    player.get_bool(NAMESPACE, PVP).await.unwrap_or(false)
}

pub async fn guarded(player: &Player) -> bool {
    player.get_bool(NAMESPACE, GUARD).await.unwrap_or(false)
}

#[derive(Clone, Copy)]
pub enum Setting {
    Pvp,
    Guard,
}

/// `/pvp on|off` and `/guard on|off`.
pub struct Switch(pub Setting, pub bool);

impl CommandHandler for Switch {
    async fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        let player = only_player(&sender)?;
        let (key, word) = match self.0 {
            Setting::Pvp => (PVP, "PvP"),
            Setting::Guard => (GUARD, "Guard"),
        };
        player.set_bool(NAMESPACE, key, self.1).await;
        let state = if self.1 { "on" } else { "off" };
        sender.send_message(TextComponent::text(&format!("{word} is {state}.")));
        Ok(1)
    }
}
