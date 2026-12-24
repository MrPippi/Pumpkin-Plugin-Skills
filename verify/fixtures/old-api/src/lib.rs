//! Test fixture, deliberately written for the previous plugin API (synchronous callbacks).
//! The current server must refuse to load it.
use pumpkin_plugin_api::{Context, Plugin, PluginMetadata, Result, register_plugin};

struct OldApi;

impl Plugin for OldApi {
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

    fn on_load(&self, _context: Context) -> Result<()> {
        tracing::info!("old-api loaded");
        Ok(())
    }
}

register_plugin!(OldApi);
