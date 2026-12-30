//! Test fixture: the plugin that `ipc-probe` talks to. The text of a message says how it answers.
//! It is no negative control: it must load.
use std::sync::atomic::{AtomicU32, Ordering};

use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, Result,
    host::ipc::{IpcMessage, PluginId, send_ipc_message},
    register_plugin,
};

/// For `count`: read, wait, write. Messages that overlap lose counts.
static COUNT: AtomicU32 = AtomicU32::new(0);

struct IpcPeer;

impl Plugin for IpcPeer {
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
        tracing::info!("{} {} loaded", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        Ok(())
    }

    async fn handle_ipc_message(&self, sender: PluginId, message: IpcMessage) -> Result<IpcMessage, String> {
        let text = String::from_utf8_lossy(&message);
        match text.as_ref() {
            "who" => Ok(sender.into_bytes()),
            "no" => Err("the peer says no".to_string()),
            // Asks the sender something before it answers
            "back" => {
                let answer = send_ipc_message(sender, b"hello again".to_vec()).await;
                Ok(format!("back said {answer:?}").into_bytes())
            }
            "count" => {
                let before = COUNT.load(Ordering::Relaxed);
                // Any host call that waits will do
                let _ = send_ipc_message(sender, b"tick".to_vec()).await;
                COUNT.store(before + 1, Ordering::Relaxed);
                Ok(before.to_string().into_bytes())
            }
            "total" => Ok(COUNT.load(Ordering::Relaxed).to_string().into_bytes()),
            "panic" => panic!("the peer breaks"),
            _ => Ok(message.len().to_string().into_bytes()),
        }
    }
}

register_plugin!(IpcPeer);
