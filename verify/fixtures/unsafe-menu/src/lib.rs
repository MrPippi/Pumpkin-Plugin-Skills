//! Test fixture: `/unsafe` opens a menu that keeps the defaults and has no event handlers.
//! Negative control for the menu scenarios: the test client must be able to take its item.
use pumpkin_plugin_api::{
    Context, ItemStack, Plugin, PluginMetadata, Result, Screen, Server, TextComponent,
    command::{Command, CommandError, CommandSender, ConsumedArgs},
    commands::CommandHandler,
    gui::Gui,
    permission::{Permission, PermissionDefault},
    register_plugin,
};

const PERMISSION: &str = "unsafe-menu:open";
const ITEM_SLOT: u32 = 4;

struct UnsafeMenu;

struct Open;

impl CommandHandler for Open {
    async fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        let Some(player) = sender.as_player() else {
            return Err(CommandError::CommandFailed(TextComponent::text("players only")));
        };
        let gui = Gui::new(Screen::Generic9x3, TextComponent::text("Unsafe"));
        gui.set_item(ITEM_SLOT, ItemStack::new("minecraft:diamond", 1)).await;
        player.open_gui(gui).await;
        Ok(1)
    }
}

impl Plugin for UnsafeMenu {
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
            node: PERMISSION.to_string(),
            description: "Open the unsafe test menu".to_string(),
            default: PermissionDefault::Allow,
            children: Vec::new(),
        })?;
        let command = Command::new(&["unsafe".to_string()], "Open the unsafe test menu").execute(Open);
        context.register_command(command, PERMISSION.to_string()).await;
        Ok(())
    }
}

register_plugin!(UnsafeMenu);
