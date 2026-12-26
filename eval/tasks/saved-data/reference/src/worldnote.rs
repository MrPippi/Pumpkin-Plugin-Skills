//! One note per world (dimension), kept in a file: the server does not read back custom data
//! stored on a world.

use std::{
    collections::BTreeMap,
    sync::{Mutex, MutexGuard, PoisonError},
};

use pumpkin_plugin_api::{
    Server, TextComponent,
    command::{Arg, CommandError, CommandSender, ConsumedArgs},
    commands::CommandHandler,
};

use crate::store;

pub const TEXT: &str = "note";

const FILE: &str = "worldnotes.txt";
const MAX_LENGTH: usize = 200;

type Notes = BTreeMap<String, String>;

static NOTES: Mutex<Notes> = Mutex::new(BTreeMap::new());

// Never held across an `.await`.
fn notes() -> MutexGuard<'static, Notes> {
    NOTES.lock().unwrap_or_else(PoisonError::into_inner)
}

fn failed(message: &str) -> CommandError {
    CommandError::CommandFailed(TextComponent::text(message))
}

fn world_of(sender: &CommandSender) -> Result<String, CommandError> {
    match sender.as_player() {
        Some(player) => Ok(player.get_world().get_dimension()),
        None => Err(failed("Only a player is in a world.")),
    }
}

fn parse(text: &str) -> Result<Notes, String> {
    text.lines()
        .map(|line| {
            line.split_once('\t')
                .map(|(world, note)| (world.to_string(), note.to_string()))
                .ok_or_else(|| format!("{FILE}: bad line {line:?}"))
        })
        .collect()
}

fn format(all: &Notes) -> String {
    all.iter().map(|(world, note)| format!("{world}\t{note}\n")).collect()
}

/// Reads the file once, when the plugin loads.
pub fn load() -> Result<(), String> {
    let saved = store::read(FILE).map_err(|error| format!("cannot read {FILE}: {error}"))?;
    *notes() = parse(&saved.unwrap_or_default())?;
    Ok(())
}

pub struct Show;

impl CommandHandler for Show {
    async fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        let world = world_of(&sender)?;
        let note = notes().get(&world).cloned();
        match note {
            Some(note) => sender.send_message(TextComponent::text(&format!("World note: {note}"))),
            None => sender.send_message(TextComponent::text("This world has no note.")),
        }
        Ok(1)
    }
}

pub struct Set;

impl CommandHandler for Set {
    async fn handle(&self, sender: CommandSender, _server: Server, args: ConsumedArgs) -> Result<i32, CommandError> {
        let world = world_of(&sender)?;
        let Arg::Simple(text) = args.get_value(TEXT) else {
            return Err(failed("Say the note: /worldnote set <text>"));
        };
        let text = text.trim().to_string();
        if text.is_empty() || text.chars().count() > MAX_LENGTH {
            return Err(failed("The note must have 1 to 200 characters."));
        }

        let mut next = notes().clone();
        next.insert(world, text);
        // File first: memory must never be ahead of what a restart would bring back.
        if let Err(error) = store::write(FILE, &format(&next)) {
            tracing::error!("cannot write {FILE}: {error}");
            return Err(failed("The note could not be saved; see the server log."));
        }
        *notes() = next;
        sender.send_message(TextComponent::text("World note saved."));
        Ok(1)
    }
}
