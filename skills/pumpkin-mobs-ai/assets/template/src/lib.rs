mod events;
mod follow;
mod pet;

use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, Result, Server, TextComponent,
    command::{Command, CommandError, CommandNode, CommandSender, ConsumedArgs},
    commands::CommandHandler,
    events::{EventPriority, PlayerInteractEntityEvent, PlayerLeaveEvent},
    permission::{Permission, PermissionDefault},
    register_plugin, scheduler,
};

// A permission node must start with the plugin name and a colon, or the plugin fails to load.
const USE: &str = concat!(env!("CARGO_PKG_NAME"), ":pet");

/// `/pet` and `/pet dismiss`
enum PetCommand {
    Summon,
    Dismiss,
}

impl CommandHandler for PetCommand {
    async fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        let Some(player) = sender.as_player() else {
            return Err(CommandError::CommandFailed(TextComponent::text("Only a player has a pet.")));
        };
        let done = match self {
            Self::Summon => pet::summon(&player).await,
            Self::Dismiss => pet::dismiss(&player).await,
        };
        let answer = done.map_err(|reason| CommandError::CommandFailed(TextComponent::text(reason)))?;
        sender.send_message(TextComponent::text(answer));
        Ok(1)
    }
}

struct MyMobs;

impl Plugin for MyMobs {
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
            node: USE.to_string(),
            description: "Have a pet".to_string(),
            default: PermissionDefault::Allow,
            children: Vec::new(),
        })?;
        let command = Command::new(&["pet".to_string()], "Call your pet")
            .execute(PetCommand::Summon)
            .then(CommandNode::literal("dismiss").execute(PetCommand::Dismiss));
        context.register_command(command, USE.to_string()).await;

        // `true`: blocking handlers. The first one cancels the click.
        context.register_event_handler::<PlayerInteractEntityEvent, _>(events::Wait, EventPriority::Normal, true);
        context.register_event_handler::<PlayerLeaveEvent, _>(events::OwnerLeft, EventPriority::Normal, true);

        scheduler::schedule_repeating_task(follow::PERIOD_TICKS, follow::PERIOD_TICKS, follow::tick);
        tracing::info!("{} {} loaded", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        Ok(())
    }
}

register_plugin!(MyMobs);
