use std::{
    collections::BTreeMap,
    sync::{Mutex, MutexGuard, PoisonError},
};

use pumpkin_plugin_api::{
    Server, TextComponent,
    command::{
        Arg, CommandError, CommandSender, CommandSuggestion, CommandSuggestions, ConsumedArgs, SuggestionRequest,
    },
    command_wit::Number,
    commands::{CommandHandler, CommandSuggestionHandler},
};

use crate::{
    MANAGE,
    tree::{AMOUNT, NAME, REASON, TARGETS},
};

static POINTS: Mutex<BTreeMap<String, i64>> = Mutex::new(BTreeMap::new());

// Never held across an `.await`.
fn table() -> MutexGuard<'static, BTreeMap<String, i64>> {
    POINTS.lock().unwrap_or_else(PoisonError::into_inner)
}

// Sent as a plain message: a returned `Err` reaches the sender behind `Could not parse command: `.
fn refuse(sender: &CommandSender, message: &str) -> Result<i32, CommandError> {
    sender.send_message(TextComponent::text(message));
    Ok(0)
}

const NOT_ALLOWED: &str = "Only operators can give points.";
const NO_TARGET: &str = "No online player matches.";

pub struct Add;

impl CommandHandler for Add {
    async fn handle(&self, sender: CommandSender, _server: Server, args: ConsumedArgs) -> Result<i32, CommandError> {
        // The command's permission let the sender in; this subcommand needs a stronger one.
        if !sender.has_permission(MANAGE.to_string()).await {
            return refuse(&sender, NOT_ALLOWED);
        }
        // Match the variant: an argument that is not there reads as `Arg::Simple("")`.
        let Arg::Players(targets) = args.get_value(TARGETS) else {
            return refuse(&sender, NO_TARGET);
        };
        let Arg::Num(Ok(Number::Int32(amount))) = args.get_value(AMOUNT) else {
            return refuse(&sender, "The amount is not a whole number in range.");
        };
        let reason = match args.get_value(REASON) {
            Arg::Simple(text) if !text.is_empty() => text,
            _ => "no reason given".to_string(),
        };
        if targets.is_empty() {
            return refuse(&sender, NO_TARGET);
        }

        let names: Vec<String> = targets.iter().map(|player| player.get_name()).collect();
        {
            let mut table = table();
            for name in &names {
                *table.entry(name.clone()).or_insert(0) += i64::from(amount);
            }
        }
        for player in &targets {
            player.send_system_message(TextComponent::text(&format!("You received {amount} point(s): {reason}")), false);
        }
        sender.send_message(TextComponent::text(&format!("Gave {amount} point(s) to {}: {reason}", names.join(", "))));
        // The return value is the command's result, as `execute store` sees it.
        Ok(i32::try_from(names.len()).unwrap_or(i32::MAX))
    }
}

pub struct Show;

impl CommandHandler for Show {
    async fn handle(&self, sender: CommandSender, _server: Server, args: ConsumedArgs) -> Result<i32, CommandError> {
        let name = match args.get_value(NAME) {
            Arg::Simple(name) if !name.is_empty() => name,
            // No name: a player asks about themselves, the console has to say whom it means.
            _ => match sender.as_player() {
                Some(player) => player.get_name(),
                None => return refuse(&sender, "Say whose points: /points show <name>"),
            },
        };
        let points = table().get(&name).copied().unwrap_or(0);
        sender.send_message(TextComponent::text(&format!("{name} has {points} point(s)")));
        Ok(i32::try_from(points).unwrap_or(i32::MAX))
    }
}

pub struct NameSuggestions;

impl CommandSuggestionHandler for NameSuggestions {
    async fn suggest(&self, _sender: CommandSender, _server: Server, request: SuggestionRequest) -> CommandSuggestions {
        let typed = request.remaining.to_lowercase();
        let values = table()
            .keys()
            .filter(|name| name.to_lowercase().starts_with(&typed))
            .map(|name| CommandSuggestion { value: name.clone(), tooltip: None })
            .collect();
        // `start` and `length` say which part of the input the suggestions replace.
        CommandSuggestions { start: request.start, length: u32::try_from(request.remaining.len()).unwrap_or(0), values }
    }
}
