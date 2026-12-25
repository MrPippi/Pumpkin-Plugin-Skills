//! Positions, and block changes that are checked.

use pumpkin_plugin_api::{
    Player, World,
    host::{
        common::BlockPos,
        world::{Block, BlockFlags},
    },
};

/// The block a player's feet are in. `floor`, not `as i32`: a cast rounds towards zero and
/// names the wrong block at negative coordinates.
pub fn feet_of(player: &Player) -> BlockPos {
    let (x, y, z) = player.as_entity().get_position();
    BlockPos { x: x.floor() as i32, y: y.floor() as i32, z: z.floor() as i32 }
}

pub fn offset(pos: BlockPos, dx: i32, dy: i32, dz: i32) -> BlockPos {
    BlockPos { x: pos.x + dx, y: pos.y + dy, z: pos.z + dz }
}

/// Without `NOTIFY_LISTENERS` the server has the new block and no client is told: players
/// see the old one. `NOTIFY_NEIGHBORS` lets the blocks around it react.
fn update_flags() -> BlockFlags {
    BlockFlags::NOTIFY_NEIGHBORS | BlockFlags::NOTIFY_LISTENERS
}

/// The name of a block as the server reports it (`gold_block`), `None` for an unknown name.
pub fn known_block(name: &str) -> Option<String> {
    Block::from_name(name).map(|block| block.name)
}

/// Places a block and reads it back. `set_block_by_name` answers `true` for every known name,
/// also where nothing can be placed: outside the build height or in a chunk that is not loaded.
pub async fn place(world: &World, pos: BlockPos, block: &str) -> bool {
    if !world.set_block_by_name(pos, block.to_string(), update_flags()).await {
        return false;
    }
    world.get_block(pos).name == block
}

/// Removes a block without dropping it. `false` when there was nothing to remove.
pub async fn remove(world: &World, pos: BlockPos) -> bool {
    world.break_block(pos, false, update_flags()).await
}
