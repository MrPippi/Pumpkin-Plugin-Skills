//! The shape of the command:
//!
//! ```text
//! /points (alias /pts)
//!   add <targets> <amount> [reason...]
//!   show [name]
//! ```

use pumpkin_plugin_api::command::{ArgumentType, Command, CommandNode, StringType};

use crate::points::{Add, NameSuggestions, Show};

pub const TARGETS: &str = "targets";
pub const AMOUNT: &str = "amount";
pub const REASON: &str = "reason";
pub const NAME: &str = "name";

pub const MIN_AMOUNT: i32 = 1;
pub const MAX_AMOUNT: i32 = 100;

pub fn build() -> Command {
    // `then` and `execute` consume the node and return it, so a branch is one expression.
    // An optional argument is a node that executes and also has a child that executes.
    let amount = CommandNode::argument(AMOUNT, &ArgumentType::Integer((Some(MIN_AMOUNT), Some(MAX_AMOUNT))))
        .execute(Add)
        .then(CommandNode::argument(REASON, &ArgumentType::String(StringType::Greedy)).execute(Add));
    let add = CommandNode::literal("add").then(CommandNode::argument(TARGETS, &ArgumentType::Players).then(amount));

    let name = CommandNode::argument(NAME, &ArgumentType::String(StringType::SingleWord))
        .suggest(NameSuggestions)
        .execute(Show);
    let show = CommandNode::literal("show").execute(Show).then(name);

    // The first name is the command, the others are aliases.
    Command::new(&["points".to_string(), "pts".to_string()], "Show and give points")
        .then(add)
        .then(show)
}
