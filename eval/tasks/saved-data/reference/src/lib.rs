mod motd;
mod store;
mod visits;
mod worldnote;

use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, Result,
    command::{ArgumentType, Command, CommandNode, StringType},
    events::{EventPriority, PlayerJoinEvent},
    permission::{Permission, PermissionDefault, PermissionLevel},
    permissions, register_plugin,
};

// A permission node must start with the plugin name and a colon, or the plugin fails to load.
const USE: &str = concat!(env!("CARGO_PKG_NAME"), ":motd");
const WORLD_NOTE: &str = concat!(env!("CARGO_PKG_NAME"), ":worldnote");
pub const EDIT: &str = concat!(env!("CARGO_PKG_NAME"), ":motd.set");

struct MyStorage;

impl Plugin for MyStorage {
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
            // Without this the data folder does not exist for the plugin: every file call
            // answers "No such file or directory". Writing includes reading.
            permissions: vec![permissions::FS_WRITE_DATA.into()],
        }
    }

    async fn on_load(&self, context: Context) -> Result<()> {
        // Fail the load instead of running without storage: an unreadable file must not be
        // mistaken for an empty one and overwritten later.
        motd::load()?;
        worldnote::load()?;

        context.register_permission(&Permission {
            node: USE.to_string(),
            description: "Read the message of the day".to_string(),
            default: PermissionDefault::Allow,
            children: Vec::new(),
        })?;
        context.register_permission(&Permission {
            node: EDIT.to_string(),
            description: "Change the message of the day".to_string(),
            default: PermissionDefault::Op(PermissionLevel::Two),
            children: Vec::new(),
        })?;

        let text = CommandNode::argument(motd::TEXT, &ArgumentType::String(StringType::Greedy)).execute(motd::Set);
        let command = Command::new(&["motd".to_string()], "Show or change the message of the day")
            .execute(motd::Show)
            .then(CommandNode::literal("set").then(text));
        context.register_command(command, USE.to_string()).await;

        context.register_permission(&Permission {
            node: WORLD_NOTE.to_string(),
            description: "Read and change the note of a world".to_string(),
            default: PermissionDefault::Allow,
            children: Vec::new(),
        })?;
        let note = CommandNode::argument(worldnote::TEXT, &ArgumentType::String(StringType::Greedy)).execute(worldnote::Set);
        let command = Command::new(&["worldnote".to_string()], "Show or change the note of this world")
            .execute(worldnote::Show)
            .then(CommandNode::literal("set").then(note));
        context.register_command(command, WORLD_NOTE.to_string()).await;

        context.register_event_handler::<PlayerJoinEvent, _>(visits::CountVisit, EventPriority::Normal, false);

        tracing::info!("{} {} loaded", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        Ok(())
    }
}

register_plugin!(MyStorage);
