//! Test fixture: requests a sandbox permission. Without a pre-approval in pumpkin.toml a server
//! that has no interactive console must skip it.
use pumpkin_plugin_api::{Context, Plugin, PluginMetadata, Result, permissions, register_plugin};

struct NeedsPermission;

impl Plugin for NeedsPermission {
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
            permissions: vec![permissions::FS_READ_DATA.into()],
        }
    }

    async fn on_load(&self, context: Context) -> Result<()> {
        tracing::info!("needs-permission loaded, data folder: {}", context.get_data_folder());
        Ok(())
    }
}

register_plugin!(NeedsPermission);
