//! Everything this plugin knows about the other one.

use pumpkin_plugin_api::{Player, host::ipc::send_ipc_message};

/// The `name` in the metadata of the other plugin, upper and lower case as there.
pub const PLUGIN: &str = "my-bank";

pub enum Answer {
    Balance(i64),
    /// Expected, and worded for players.
    Refused(String),
    /// Something is wrong with one of the plugins; the reason is in the server log.
    Broken,
}

/// Takes coins from a player.
pub async fn take(player: &Player, amount: u32) -> Answer {
    ask(&format!("1 take {amount} {}", player.get_name())).await
}

async fn ask(request: &str) -> Answer {
    let bytes = match send_ipc_message(PLUGIN.to_string(), request.as_bytes().to_vec()).await {
        Ok(Ok(bytes)) => bytes,
        // From the plugin itself, or from the server when that plugin has crashed. Not for players.
        Ok(Err(error)) => {
            tracing::error!("{PLUGIN} did not accept {request:?}: {error}");
            return Answer::Broken;
        }
        Err(()) => {
            tracing::error!("{PLUGIN} is not loaded");
            return Answer::Broken;
        }
    };
    let text = String::from_utf8_lossy(&bytes);
    match text.split_once(' ') {
        Some(("ok", coins)) if coins.parse::<i64>().is_ok() => Answer::Balance(coins.parse().unwrap_or(0)),
        Some(("no", reason)) => Answer::Refused(reason.to_string()),
        _ => {
            tracing::error!("{PLUGIN} answered {text:?} to {request:?}");
            Answer::Broken
        }
    }
}
