//! Whether a player wants to fight others. Saved on the player, so it lasts over a restart.

use pumpkin_plugin_api::{
    Player, Server, TextComponent,
    command::{CommandError, CommandSender, ConsumedArgs},
    commands::CommandHandler,
    persistent_data::PersistentDataHolder,
};

use crate::{NAMESPACE, credit, failed, only_player};

const PVP: &str = "pvp";

/// Off until the player says otherwise.
pub async fn agreed(player: &Player) -> bool {
    player.get_bool(NAMESPACE, PVP).await.unwrap_or(false)
}

/// `/pvp on` and `/pvp off`.
pub struct Switch(pub bool);

impl CommandHandler for Switch {
    async fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        let player = only_player(&sender)?;
        // Otherwise the loser of a fight switches it off.
        if !self.0 && credit::in_fight(&player) {
            return Err(failed("You were hit a moment ago. Wait a little."));
        }
        player.set_bool(NAMESPACE, PVP, self.0).await;
        let answer = if self.0 { "You can fight players who want it too." } else { "Players cannot hurt you." };
        sender.send_message(TextComponent::text(answer));
        Ok(1)
    }
}
