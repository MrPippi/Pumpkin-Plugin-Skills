//! Test fixture: `/ghost` places a gold block two east of the player with empty update flags.
//! The server then has the block (logged) while the client still sees air.
use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, Result, Server,
    command::{Command, CommandError, CommandSender, ConsumedArgs},
    commands::CommandHandler,
    host::{common::BlockPos, world::BlockFlags},
    permission::{Permission, PermissionDefault},
    register_plugin,
};

const USE: &str = concat!(env!("CARGO_PKG_NAME"), ":use");

struct Ghost;

impl CommandHandler for Ghost {
    async fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> std::result::Result<i32, CommandError> {
        let Some(player) = sender.as_player() else { return Ok(0) };
        let entity = player.as_entity();
        let (x, y, z) = entity.get_position();
        let pos = BlockPos { x: x.floor() as i32 + 2, y: y.floor() as i32, z: z.floor() as i32 };
        let world = entity.get_world();
        let known = world.set_block_by_name(pos, "gold_block".to_string(), BlockFlags::empty()).await;
        tracing::info!("ghost: set answered {known}, the server now has {}", world.get_block(pos).name);
        Ok(1)
    }
}

struct GhostBlock;

impl Plugin for GhostBlock {
    fn new() -> Self {
        Self
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: env!("CARGO_PKG_NAME").into(),
            version: env!("CARGO_PKG_VERSION").into(),
            authors: Vec::new(),
            description: env!("CARGO_PKG_DESCRIPTION").into(),
            dependencies: Vec::new(),
            permissions: Vec::new(),
        }
    }

    async fn on_load(&self, context: Context) -> Result<()> {
        context.register_permission(&Permission {
            node: USE.to_string(),
            description: "Use /ghost".to_string(),
            default: PermissionDefault::Allow,
            children: Vec::new(),
        })?;
        context.register_command(Command::new(&["ghost".to_string()], "Place a block no client sees").execute(Ghost), USE.to_string()).await;
        Ok(())
    }
}

register_plugin!(GhostBlock);
