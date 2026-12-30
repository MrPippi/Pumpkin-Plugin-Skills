//! Floating text. `|` starts a new line.

use pumpkin_plugin_api::{
    BillboardMode, EntityDisplayExt, Player, Server, TextDisplayEntityExt,
    command::{Arg, CommandError, CommandSender, ConsumedArgs},
    commands::CommandHandler,
    host::{entity_types::EntityType, world::Entity},
};

use crate::{REACH, answer, failed, marks, only_player};

pub const TEXT: &str = "text";

/// The text floats this far above the feet of the player who places it.
const HEIGHT: f64 = 2.0;
/// Width in pixels at which a line is wrapped.
const LINE_WIDTH: i32 = 300;

fn shown(written: &str) -> String {
    written.replace('|', "\n")
}

/// Shows the text of this entity again if it differs, and does nothing for other entities.
pub async fn refresh(entity: &Entity) {
    let Some(display) = entity.as_text_display() else { return };
    let Some(written) = marks::content(entity).await else { return };
    let text = shown(&written);
    // Every change is sent to every player who sees it.
    if display.get_text().get_text() != text {
        display.set_plain_text(&text);
    }
}

async fn place(player: &Player, written: &str) -> Option<&'static str> {
    let near = marks::near(&player.get_world(), player.get_position(), REACH).await;
    if let Some(entity) = near.iter().find(|entity| entity.as_text_display().is_some()) {
        marks::set_content(entity, written).await;
        refresh(entity).await;
        return Some("Text changed.");
    }
    let (x, y, z) = player.get_position();
    let id = format!("text {x} {y} {z}");
    let entity = marks::spawn(&player.get_world(), EntityType::TextDisplay, (x, y + HEIGHT, z), &id, written).await?;
    let text = entity.as_text_display()?;
    text.set_line_width(LINE_WIDTH);
    // Without this the text has one fixed side and is seen edge-on from elsewhere.
    text.get_display().set_billboard(BillboardMode::Center);
    refresh(&entity).await;
    Some("Text placed.")
}

pub struct Place;

impl CommandHandler for Place {
    async fn handle(&self, sender: CommandSender, _server: Server, args: ConsumedArgs) -> Result<i32, CommandError> {
        let player = only_player(&sender)?;
        let Arg::Simple(written) = args.get_value(TEXT) else {
            return Err(CommandError::InvalidConsumption(Some(TEXT.into())));
        };
        let done = place(&player, &written).await.ok_or_else(|| failed("A text cannot appear here."))?;
        answer(&sender, done);
        Ok(1)
    }
}
