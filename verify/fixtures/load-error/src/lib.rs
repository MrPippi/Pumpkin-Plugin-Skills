//! Test fixture: `on_load` fails, so the server must report the plugin as not initialized.
use pumpkin_plugin_api::{Context, Plugin, PluginMetadata, Result, register_plugin};

struct LoadError;

impl Plugin for LoadError {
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

    async fn on_load(&self, _context: Context) -> Result<()> {
        Err("fixture refuses to load".to_string())
    }

    async fn on_unload(&self, _context: Context) -> Result<()> {
        tracing::info!("load-error on_unload called");
        Ok(())
    }
}

register_plugin!(LoadError);
