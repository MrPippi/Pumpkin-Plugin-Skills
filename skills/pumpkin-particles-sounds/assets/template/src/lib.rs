mod particles;
mod sound;

use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, Result, Server, TextComponent,
    command::{Command, CommandError, CommandNode, CommandSender, ConsumedArgs},
    commands::CommandHandler,
    permission::{Permission, PermissionDefault},
    register_plugin,
};

// A permission node must start with the plugin name and a colon, or the plugin fails to load.
const USE: &str = concat!(env!("CARGO_PKG_NAME"), ":fx");

/// The words after `/fx`.
#[derive(Clone, Copy)]
enum Effect {
    Ding,
    Bell,
    Quiet,
    Sparkle,
    Ring,
}

const EFFECTS: &[(&str, Effect)] =
    &[("ding", Effect::Ding), ("bell", Effect::Bell), ("quiet", Effect::Quiet), ("sparkle", Effect::Sparkle), ("ring", Effect::Ring)];

impl CommandHandler for Effect {
    async fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> core::result::Result<i32, CommandError> {
        // A sound or a particle needs a place; the console has none.
        let Some(player) = sender.as_player() else {
            return Err(CommandError::CommandFailed(TextComponent::text("Only a player can use /fx.")));
        };
        let answer = match self {
            Effect::Ding => {
                sound::ding(&player);
                "Only you heard that."
            }
            Effect::Bell => {
                sound::bell(&player.get_world(), player.get_position());
                "Everyone nearby heard that."
            }
            Effect::Quiet => {
                sound::quiet(&player);
                "Stopped your sounds."
            }
            Effect::Sparkle => {
                particles::sparkle(&player);
                "Only you see the sparks."
            }
            Effect::Ring => {
                particles::ring(&player.get_world(), &player);
                "A ring for everyone."
            }
        };
        sender.send_message(TextComponent::text(answer));
        Ok(1)
    }
}

struct MyEffects;

impl Plugin for MyEffects {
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
            description: "Use /fx".to_string(),
            default: PermissionDefault::Allow,
            children: Vec::new(),
        })?;

        let mut command = Command::new(&["fx".to_string()], "Play a sound or show particles");
        for (word, effect) in EFFECTS {
            command = command.then(CommandNode::literal(word).execute(*effect));
        }
        context.register_command(command, USE.to_string()).await;

        tracing::info!("{} {} loaded", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        Ok(())
    }
}

register_plugin!(MyEffects);
