//! Data of the whole plugin: one text, kept in memory and in a file.

use std::sync::{Mutex, MutexGuard, PoisonError};

use pumpkin_plugin_api::{
    Server, TextComponent,
    command::{Arg, CommandError, CommandSender, ConsumedArgs},
    commands::CommandHandler,
};

use crate::{EDIT, store};

pub const TEXT: &str = "text";

const FILE: &str = "motd.txt";
const MAX_LENGTH: usize = 200;

static MOTD: Mutex<Option<String>> = Mutex::new(None);

// Never held across an `.await`.
fn current() -> MutexGuard<'static, Option<String>> {
    MOTD.lock().unwrap_or_else(PoisonError::into_inner)
}

fn failed(message: &str) -> CommandError {
    CommandError::CommandFailed(TextComponent::text(message))
}

/// Reads the file once, when the plugin loads. Handlers use the copy in memory.
pub fn load() -> Result<(), String> {
    store::check_folder().map_err(|error| error.to_string())?;
    let saved = store::read(FILE).map_err(|error| format!("cannot read {FILE}: {error}"))?;
    *current() = saved.map(|text| text.trim().to_string()).filter(|text| !text.is_empty());
    Ok(())
}

pub fn get() -> Option<String> {
    current().clone()
}

pub struct Show;

impl CommandHandler for Show {
    async fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        match get() {
            Some(text) => sender.send_message(TextComponent::text(&format!("Message of the day: {text}"))),
            None => sender.send_message(TextComponent::text("No message of the day is set.")),
        }
        Ok(1)
    }
}

pub struct Set;

impl CommandHandler for Set {
    async fn handle(&self, sender: CommandSender, _server: Server, args: ConsumedArgs) -> Result<i32, CommandError> {
        if !sender.has_permission(EDIT.to_string()).await {
            return Err(CommandError::PermissionDenied);
        }
        let Arg::Simple(text) = args.get_value(TEXT) else {
            return Err(failed("Say the text: /motd set <text>"));
        };
        let text = text.trim().to_string();
        if text.is_empty() || text.chars().count() > MAX_LENGTH {
            return Err(failed("The text must have 1 to 200 characters."));
        }

        // File first: memory must never be ahead of what a restart would bring back.
        if let Err(error) = store::write(FILE, &text) {
            tracing::error!("cannot write {FILE}: {error}");
            return Err(failed("The message could not be saved; see the server log."));
        }
        *current() = Some(text);
        sender.send_message(TextComponent::text("Message of the day saved."));
        Ok(1)
    }
}
