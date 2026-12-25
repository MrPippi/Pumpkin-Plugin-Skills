//! Test fixture: reads its data folder without declaring a file permission. The folder is then
//! not there for the plugin, which the fixture reports by failing to load.
use pumpkin_plugin_api::{Context, Plugin, PluginMetadata, Result, register_plugin};

struct NoFsPermission;

impl Plugin for NoFsPermission {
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
        let write = std::fs::write("data/file.txt", "text").map_err(|error| format!("{:?}", error.kind()));
        let list = std::fs::read_dir("data").map(|_| ()).map_err(|error| format!("{:?}", error.kind()));
        match (write, list) {
            (Ok(()), Ok(())) => Ok(()),
            (write, list) => Err(format!("data folder is not available: write {write:?}, list {list:?}")),
        }
    }
}

register_plugin!(NoFsPermission);
