//! Floating text. `|` starts a new line, `{online}` is the number of players and stays up to date.

use pumpkin_plugin_api::{
    BillboardMode, EntityDisplayExt, Player, Server, TextDisplayEntityExt,
    command::{Arg, CommandError, CommandSender, ConsumedArgs},
    commands::CommandHandler,
    host::{entity_types::EntityType, world::Entity},
};

use crate::{REACH, answer, failed, marks, only_player};

pub const TEXT: &str = "text";

/// The text floats this far above the feet of the player who places it.
const HEIGHT: f64 = 2.2;
/// Width in pixels at which a line is wrapped.
const LINE_WIDTH: i32 = 300;

fn shown(server: &Server, written: &str) -> String {
    written.replace('|', "\n").replace("{online}", &server.get_player_count().to_string())
}

/// Shows the text of this entity again if it differs, and does nothing for other entities.
pub async fn refresh(server: &Server, entity: &Entity) {
    let Some(display) = entity.as_text_display() else { return };
    let Some(written) = marks::content(entity).await else { return };
    let text = shown(server, &written);
    // Every change is sent to every player who sees it.
    if display.get_text().get_text() != text {
        display.set_plain_text(&text);
    }
}

async fn place(server: &Server, player: &Player, written: &str) -> Option<()> {
    let (x, y, z) = player.get_position();
    let id = format!("text {x} {y} {z}");
    let entity = marks::spawn(&player.get_world(), EntityType::TextDisplay, (x, y + HEIGHT, z), &id, written).await?;
    let text = entity.as_text_display()?;
    text.set_line_width(LINE_WIDTH);
    text.set_shadow(true);
    // Without this the text has one fixed side and is seen edge-on from elsewhere.
    text.get_display().set_billboard(BillboardMode::Center);
    refresh(server, &entity).await;
    Some(())
}

pub struct Place;

impl CommandHandler for Place {
    async fn handle(&self, sender: CommandSender, server: Server, args: ConsumedArgs) -> Result<i32, CommandError> {
        let player = only_player(&sender)?;
        let Arg::Simple(written) = args.get_value(TEXT) else {
            return Err(CommandError::InvalidConsumption(Some(TEXT.into())));
        };
        place(&server, &player, &written).await.ok_or_else(|| failed("A text cannot appear here."))?;
        answer(&sender, "The text floats above you.");
        Ok(1)
    }
}

pub struct Edit;

impl CommandHandler for Edit {
    async fn handle(&self, sender: CommandSender, server: Server, args: ConsumedArgs) -> Result<i32, CommandError> {
        let player = only_player(&sender)?;
        let Arg::Simple(written) = args.get_value(TEXT) else {
            return Err(CommandError::InvalidConsumption(Some(TEXT.into())));
        };
        let found = marks::near(&player.get_world(), player.get_position(), REACH).await;
        let Some(entity) = found.iter().find(|entity| entity.as_text_display().is_some()) else {
            return Err(failed("No text of this plugin is near."));
        };
        marks::set_content(entity, &written).await;
        refresh(&server, entity).await;
        answer(&sender, "The text is changed.");
        Ok(1)
    }
}
