use pumpkin_plugin_api::{
    Server, TextComponent,
    events::{BlockBreakEvent, EventHandler, EventRef},
};

// A permission node must start with the plugin name and a colon, or the plugin fails to load.
pub const BYPASS: &str = concat!(env!("CARGO_PKG_NAME"), ":bypass");
/// Block ids as the server reports them.
const PROTECTED: &[&str] = &["gold_block"];

/// Keeps protected blocks in place unless the player may bypass the protection.
pub struct Protect;

impl EventHandler<BlockBreakEvent> for Protect {
    async fn handle(&self, _server: Server, event: EventRef<'_, BlockBreakEvent>) {
        let Ok(breaking) = event.get() else { return };
        let block = breaking.block.strip_prefix("minecraft:").unwrap_or(&breaking.block);
        if !PROTECTED.contains(&block) {
            return;
        }
        // Not every break has a player: explosions and other causes arrive with `None`.
        let allowed = match &breaking.player {
            Some(player) => player.has_permission(BYPASS.to_string()).await,
            None => false,
        };
        if allowed {
            return;
        }
        if event.update(|breaking| breaking.cancelled = true).is_err() {
            tracing::error!("the protection handler is not registered as blocking and cannot cancel");
            return;
        }
        tracing::info!("kept {} at {} {} {}", breaking.block, breaking.block_pos.x, breaking.block_pos.y, breaking.block_pos.z);
        if let Some(player) = &breaking.player {
            player.send_system_message(TextComponent::text("That block is protected."), false);
        }
    }
}
