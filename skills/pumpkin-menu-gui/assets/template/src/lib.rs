mod handlers;
mod menus;
mod shop;
mod state;

use pumpkin_plugin_api::{
    Context, EventPriority, Plugin, PluginMetadata, Result,
    command::Command,
    events::{InventoryClickEvent, InventoryCloseEvent, InventoryDragEvent, PlayerLeaveEvent},
    permission::{Permission, PermissionDefault},
    register_plugin,
};

struct MyMenu;

impl Plugin for MyMenu {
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
            node: shop::PERMISSION.to_string(),
            description: "Buy from the shop menu".to_string(),
            default: PermissionDefault::Allow,
            children: Vec::new(),
        })?;

        // One handler per event for every menu of this plugin. Clicks and drags are registered
        // as blocking: only a blocking handler can cancel.
        context.register_event_handler::<InventoryClickEvent, _>(handlers::Clicks, EventPriority::Highest, true);
        context.register_event_handler::<InventoryDragEvent, _>(handlers::Drags, EventPriority::Highest, true);
        context.register_event_handler::<InventoryCloseEvent, _>(handlers::Closes, EventPriority::Normal, false);
        context.register_event_handler::<PlayerLeaveEvent, _>(handlers::Leaves, EventPriority::Normal, false);

        let command = Command::new(&["shop".to_string()], "Open the shop menu").execute(handlers::OpenShop);
        context.register_command(command, shop::PERMISSION.to_string()).await;

        tracing::info!("{} {} loaded", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        Ok(())
    }

    async fn on_unload(&self, _context: Context) -> Result<()> {
        // Menus that are still open stay safe without the handlers: taking and putting items
        // is switched off on the menu itself.
        state::clear();
        Ok(())
    }
}

register_plugin!(MyMenu);
