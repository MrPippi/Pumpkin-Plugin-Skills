//! A pillar next to the player, and its removal.

use std::{
    collections::BTreeMap,
    sync::{Mutex, MutexGuard, PoisonError},
};

use pumpkin_plugin_api::{
    Server, TextComponent,
    command::{Arg, CommandError, CommandSender, ConsumedArgs},
    command_wit::Number,
    commands::CommandHandler,
    host::common::BlockPos,
};

use crate::place::{feet_of, known_block, offset, place, remove};

pub const BLOCK: &str = "block";
pub const HEIGHT: &str = "height";
pub const MIN_HEIGHT: i32 = 1;
pub const MAX_HEIGHT: i32 = 6;

/// The pillar stands this far east of the player, so that nobody is walled in.
const EAST: i32 = 2;

/// What each player built last, by player name. Positions, not world handles.
static BUILT: Mutex<BTreeMap<String, Vec<BlockPos>>> = Mutex::new(BTreeMap::new());

// Never held across an `.await`.
fn built() -> MutexGuard<'static, BTreeMap<String, Vec<BlockPos>>> {
    BUILT.lock().unwrap_or_else(PoisonError::into_inner)
}

fn failed(message: &str) -> CommandError {
    CommandError::CommandFailed(TextComponent::text(message))
}

pub struct Build;

impl CommandHandler for Build {
    async fn handle(&self, sender: CommandSender, _server: Server, args: ConsumedArgs) -> Result<i32, CommandError> {
        let Some(player) = sender.as_player() else {
            return Err(failed("Only a player can build a pillar."));
        };
        let Arg::Simple(wanted) = args.get_value(BLOCK) else {
            return Err(failed("Say which block."));
        };
        let Arg::Num(Ok(Number::Int32(height))) = args.get_value(HEIGHT) else {
            return Err(failed("The height is not a whole number in range."));
        };
        // Refuse an unknown name before the first block, not halfway up.
        let Some(block) = known_block(&wanted) else {
            return Err(failed(&format!("No such block: {wanted}")));
        };

        let world = player.as_entity().get_world();
        let base = offset(feet_of(&player), EAST, 0, 0);
        let mut placed = Vec::new();
        for dy in 0..height {
            let pos = offset(base, 0, dy, 0);
            if !place(&world, pos, &block).await {
                break;
            }
            placed.push(pos);
        }
        let count = placed.len();
        built().entry(player.get_name()).or_default().extend(placed);
        if count < usize::try_from(height).unwrap_or(0) {
            return Err(failed(&format!("Only {count} block(s) could be placed here.")));
        }
        sender.send_message(TextComponent::text(&format!("Built {count} block(s) of {block}.")));
        Ok(i32::try_from(count).unwrap_or(i32::MAX))
    }
}

pub struct Clear;

impl CommandHandler for Clear {
    async fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        let Some(player) = sender.as_player() else {
            return Err(failed("Only a player has a pillar."));
        };
        // Take the record first, then work: the lock is not held across the awaits below.
        let positions = built().remove(&player.get_name()).unwrap_or_default();
        if positions.is_empty() {
            return Err(failed("You built nothing."));
        }
        let world = player.as_entity().get_world();
        let mut removed = 0;
        for pos in positions {
            if remove(&world, pos).await {
                removed += 1;
            }
        }
        sender.send_message(TextComponent::text(&format!("Removed {removed} block(s).")));
        Ok(removed)
    }
}

pub struct Look;

impl CommandHandler for Look {
    async fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        let Some(player) = sender.as_player() else {
            return Err(failed("Only a player stands somewhere."));
        };
        let world = player.as_entity().get_world();
        let feet = feet_of(&player);
        let below = world.get_block(offset(feet, 0, -1, 0));
        sender.send_message(TextComponent::text(&format!(
            "You are at {} {} {} in {} and stand on {}.",
            feet.x,
            feet.y,
            feet.z,
            world.get_dimension(),
            below.name
        )));
        Ok(1)
    }
}
