mod credit;
mod damage;
mod pvp;

use pumpkin_plugin_api::{
    Context, Player, Plugin, PluginMetadata, Result, TextComponent,
    command::{Command, CommandError, CommandNode, CommandSender},
    events::{EntityDamageByEntityEvent, EntityDamageEvent, EventPriority, PlayerDeathEvent},
    permission::{Permission, PermissionDefault},
    register_plugin,
};

// Keeps the data on a player apart from that of other plugins; use the plugin name.
const NAMESPACE: &str = env!("CARGO_PKG_NAME");
// A permission node must start with the plugin name and a colon, or the plugin fails to load.
const USE: &str = concat!(env!("CARGO_PKG_NAME"), ":use");

fn only_player(sender: &CommandSender) -> Result<Player, CommandError> {
    sender.as_player().ok_or_else(|| CommandError::CommandFailed(TextComponent::text("Only a player can do this.")))
}

struct EvalPlugin;

impl Plugin for EvalPlugin {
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
        // `true` makes them blocking: only then can they change or cancel the event.
        context.register_event_handler::<EntityDamageEvent, _>(damage::Guard, EventPriority::Normal, true);
        context.register_event_handler::<EntityDamageByEntityEvent, _>(damage::Hits, EventPriority::Normal, true);
        context.register_event_handler::<PlayerDeathEvent, _>(credit::Deaths, EventPriority::Normal, true);

        context.register_permission(&Permission {
            node: USE.to_string(),
            description: "Switch PvP on and off and see your kills".to_string(),
            default: PermissionDefault::Allow,
            children: Vec::new(),
        })?;
        let pvp = Command::new(&["pvp".to_string()], "Fight other players or not")
            .then(CommandNode::literal("on").execute(pvp::Switch(pvp::Setting::Pvp, true)))
            .then(CommandNode::literal("off").execute(pvp::Switch(pvp::Setting::Pvp, false)));
        context.register_command(pvp, USE.to_string()).await;
        let guard = Command::new(&["guard".to_string()], "Survive what would kill you")
            .then(CommandNode::literal("on").execute(pvp::Switch(pvp::Setting::Guard, true)))
            .then(CommandNode::literal("off").execute(pvp::Switch(pvp::Setting::Guard, false)));
        context.register_command(guard, USE.to_string()).await;
        let kills = Command::new(&["kills".to_string()], "How many players you have beaten").execute(credit::ShowKills);
        context.register_command(kills, USE.to_string()).await;

        tracing::info!("{} {} loaded", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        Ok(())
    }
}

register_plugin!(EvalPlugin);
