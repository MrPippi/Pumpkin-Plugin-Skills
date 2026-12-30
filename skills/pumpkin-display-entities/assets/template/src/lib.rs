mod hologram;
mod marks;
mod stand;

use std::collections::HashSet;

use pumpkin_plugin_api::{
    Context, Player, Plugin, PluginMetadata, Result, Server, TextComponent,
    command::{ArgumentType, Command, CommandError, CommandNode, CommandSender, ConsumedArgs, StringType},
    commands::CommandHandler,
    events::{EventPriority, PlayerInteractEntityEvent},
    permission::{Permission, PermissionDefault, PermissionLevel},
    register_plugin, scheduler,
};

// A permission node must start with the plugin name and a colon, or the plugin fails to load.
const STAFF: &str = concat!(env!("CARGO_PKG_NAME"), ":staff");
/// How often texts are brought up to date and stands turn on, in ticks.
const PERIOD_TICKS: u64 = 20;
/// Only what is this close to a player is kept up to date, in blocks.
const RANGE: f64 = 48.0;
/// `edit` and `remove` take what is this close, in blocks.
const REACH: f64 = 6.0;

fn failed(message: &str) -> CommandError {
    CommandError::CommandFailed(TextComponent::text(message))
}

fn answer(sender: &CommandSender, message: &str) {
    sender.send_message(TextComponent::text(message));
}

fn only_player(sender: &CommandSender) -> Result<Player, CommandError> {
    sender.as_player().ok_or_else(|| failed("Only a player can do this."))
}

struct Remove;

impl CommandHandler for Remove {
    async fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        let player = only_player(&sender)?;
        if !marks::remove_nearest(&player.get_world(), player.get_position(), REACH).await {
            return Err(failed("Nothing of this plugin is near."));
        }
        answer(&sender, "Removed.");
        Ok(1)
    }
}

/// Brings everything near a player up to date, each entity once.
async fn tick(server: Server) {
    stand::next_step();
    let mut done = HashSet::new();
    for player in server.get_all_players() {
        for entity in marks::near(&player.get_world(), player.get_position(), RANGE).await {
            if done.insert(entity.get_uuid().to_string()) {
                hologram::refresh(&server, &entity).await;
                stand::refresh(&entity).await;
                stand::turn(&entity);
            }
        }
    }
}

struct MyHolograms;

impl Plugin for MyHolograms {
    fn new() -> Self {
        Self
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: env!("CARGO_PKG_NAME").into(),
            version: env!("CARGO_PKG_VERSION").into(),
            authors: env!("CARGO_PKG_AUTHORS")
                .split(':')
                .filter(|author| !author.is_empty())
                .map(Into::into)
                .collect(),
            description: env!("CARGO_PKG_DESCRIPTION").into(),
            dependencies: Vec::new(),
            permissions: Vec::new(),
        }
    }

    async fn on_load(&self, context: Context) -> Result<()> {
        context.register_permission(&Permission {
            node: STAFF.to_string(),
            description: "Place, change and remove texts and stands".to_string(),
            default: PermissionDefault::Op(PermissionLevel::Two),
            children: Vec::new(),
        })?;

        let words = || ArgumentType::String(StringType::Greedy);
        let command = Command::new(&["holo".to_string()], "Floating texts and item stands")
            .then(CommandNode::literal("text").then(CommandNode::argument(hologram::TEXT, &words()).execute(hologram::Place)))
            .then(CommandNode::literal("edit").then(CommandNode::argument(hologram::TEXT, &words()).execute(hologram::Edit)))
            .then(CommandNode::literal("stand").execute(stand::Place))
            .then(CommandNode::literal("remove").execute(Remove));
        context.register_command(command, STAFF.to_string()).await;

        context.register_event_handler::<PlayerInteractEntityEvent, _>(stand::Click, EventPriority::Normal, false);
        scheduler::schedule_repeating_task(PERIOD_TICKS, PERIOD_TICKS, tick);

        tracing::info!("{} {} loaded", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        Ok(())
    }
}

register_plugin!(MyHolograms);
