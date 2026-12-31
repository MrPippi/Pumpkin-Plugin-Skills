---
name: pumpkin-world-blocks
description: "在 Pumpkin（Rust 寫的 Minecraft 伺服器）插件裡讀取、放置與移除世界中的方塊：由玩家位置算出方塊座標、選對更新旗標讓玩家看得到、確認方塊真的放上去、設定有屬性的方塊狀態。Use when a Pumpkin plugin reads, places or removes blocks (build a structure, clear an area, check what a player stands on), when a placed block is invisible to players or only appears after relogging, when set_block reports success but nothing is there, or blocks land one off at negative coordinates. Uses World, BlockPos, BlockFlags, Block and BlockState of pumpkin-plugin-api. Not for Paper/Spigot/Bukkit (Block#setType, Location) and not for world generation."
---

# Pumpkin World and Blocks

## Purpose

Change blocks so that the server and every client agree. Three things go wrong silently here: a
block placed with the wrong update flags exists on the server while players still see the old
one, a `true` from the placing call that only means "that block name exists", and a position
computed with a cast that is one off on the negative side. The project in `assets/template/`
builds a pillar next to the player, removes it again and tells what the player stands on. It is
compiled, loaded into the pinned server release, and played by a test client that reports the
blocks it sees.

## Triggers

- 放置方塊、移除方塊、讀取方塊 / place a block, remove a block, read a block
- 蓋建築、清空區域、玩家腳下的方塊 / build a structure, clear an area, block under the player
- 方塊看不到、幽靈方塊、重新登入才出現 / invisible block, ghost block, appears after relog
- 方塊座標、負座標差一格 / block position, off by one at negative coordinates
- `set_block_by_name`, `get_block`, `break_block`, `BlockFlags`, `BlockPos`, `BlockState`

## When not to use

- Reacting to a player breaking or placing a block: that is an event handler.
- Generating terrain for new chunks: that is a chunk generator.
- Paper, Spigot or Bukkit: `Block#setType`, `Location` and `Material` do not exist here.

## Versions

| Item | Value |
|---|---|
| Server | Pumpkin 0.3.1 (release `0.3.1+26.4.1-26.70`) |
| API crate | `pumpkin-plugin-api = "=0.3.0"` (MIT OR Apache-2.0) |
| Compilation target | `wasm32-wasip3` |
| Toolchain | Rust 1.97 or newer, stable channel |

## Inputs

| Input | Required | Notes |
|---|---|---|
| Blocks | yes | Which blocks, where (relative to a player or absolute), in which world |
| Undo | no | Whether the plugin must be able to remove what it placed |

## What the server does

| Fact | Consequence | Checked |
|---|---|---|
| A block set without `BlockFlags::NOTIFY_LISTENERS` is on the server but no client is told | Players see the old block and walk into something invisible. Empty flags and `NOTIFY_NEIGHBORS` alone both do this | run (client view) |
| `set_block_by_name` returns `false` only for an unknown name | It also returns `true` above or below the build height and in a chunk that is not loaded, where nothing is placed. Read the block back | run |
| `get_block` in a chunk that is not loaded answers `air` | "Air" far from any player says nothing about what is there | run |
| Block names carry no namespace in `get_block(..).name`, `get_block_state(..).block_name` and `Block::from_name(..)` results; `set_block_by_name` and `Block::from_name` accept both forms | Compare with bare names. A block-break event reports its block with namespace: strip it before comparing | run |
| `entity.get_position()` is a tuple `(x, y, z)` of `f64`; the feet of a player standing on a block are at its top face | The block the feet are in is `floor` of each coordinate; the block stood on is one below | run |
| `as i32` rounds towards zero | At x = -10.5 a cast gives -10, the block is -11. Use `floor()` first | run (negative coordinates) |
| `break_block(pos, false, flags)` removes without drops and returns `false` for air | Its flags need `NOTIFY_LISTENERS` like placing | run |
| A block with properties is a block state: `Block::get_states()` lists them, `BlockState::get_properties()` gives name-value pairs, `set_block_state(pos, state.id, flags)` places one | `set_block_by_name` places the default state (stairs face north) | run (one stairs state) |
| A single-word string argument of a command cannot contain a colon | `/blocks pillar minecraft:gold_block 3` is a parse error before the handler runs. Ask for bare names, or use a greedy string | run |
| A player's world is `player.as_entity().get_world()`; `get_dimension()` names it (`minecraft:overworld`) | Do not take the first world of the server for a player's world | run |
| Changing a block is `async` | Hold no lock across it; keep positions, not handles, in statics | compiled |

## Positions

```rust
/// The block a player's feet are in. `floor`, not `as i32`: a cast rounds towards zero and
/// names the wrong block at negative coordinates.
pub fn feet_of(player: &Player) -> BlockPos {
    let (x, y, z) = player.as_entity().get_position();
    BlockPos { x: x.floor() as i32, y: y.floor() as i32, z: z.floor() as i32 }
}

pub fn offset(pos: BlockPos, dx: i32, dy: i32, dz: i32) -> BlockPos {
    BlockPos { x: pos.x + dx, y: pos.y + dy, z: pos.z + dz }
}
```

`BlockPos` is `host::common::BlockPos`; `Block` and `BlockFlags` are in `host::world`.

## Placing and removing

```rust
/// Without `NOTIFY_LISTENERS` the server has the new block and no client is told: players
/// see the old one. `NOTIFY_NEIGHBORS` lets the blocks around it react.
fn update_flags() -> BlockFlags {
    BlockFlags::NOTIFY_NEIGHBORS | BlockFlags::NOTIFY_LISTENERS
}
```

```rust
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
```

The read-back compares with the name as the server writes it, so turn user input into that form
first, and refuse an unknown name before the first block is placed:

```rust
pub fn known_block(name: &str) -> Option<String> {
    Block::from_name(name).map(|block| block.name)
}
```

```rust
        // Refuse an unknown name before the first block, not halfway up.
        let Some(block) = known_block(&wanted) else {
            return Err(failed(&format!("No such block: {wanted}")));
        };
```

## Several blocks, and undoing them

Stop at the first block that could not be placed, remember what was placed, and report the
difference:

```rust
        let world = player.as_entity().get_world();
        let base = offset(feet_of(&player), EAST, 0, 0);
        let mut placed = Vec::new();
        for dy in 0..height {
            let pos = offset(base, 0, dy, 0);
            if !place(&world, pos, &block).await {
                break;
            }
            placed.push(pos);
        }
        let count = placed.len();
        built().entry(player.get_name()).or_default().extend(placed);
        if count < usize::try_from(height).unwrap_or(0) {
            return Err(failed(&format!("Only {count} block(s) could be placed here.")));
        }
```

Removing takes the record out of the shared map before the first `.await`:

```rust
        // Take the record first, then work: the lock is not held across the awaits below.
        let positions = built().remove(&player.get_name()).unwrap_or_default();
```

The record lives in memory. If placed blocks must be removable after a restart, the positions
(with the world's name) belong in a file.

## Reading

```rust
        let world = player.as_entity().get_world();
        let feet = feet_of(&player);
        let below = world.get_block(offset(feet, 0, -1, 0));
```

## Checklist

1. Every position that comes from an entity goes through `floor()`.
2. Every `set_*` and `break_block` call passes `NOTIFY_LISTENERS`.
3. A placed block is read back; `true` from `set_block_by_name` is not trusted.
4. Block names from users are resolved with `Block::from_name` first, and compared bare.
5. The world comes from the player or is looked up by name, never "the first world".
6. Statics hold positions and names, not `World` or `Player` handles.
7. Large areas are done in pieces over several ticks (not run here; each change is a host call).
8. Test at negative coordinates, and look at the result as a second player would: from a client.

## Verification status

| Behaviour | Status |
|---|---|
| Template compiles and loads; the console is refused | compiled and run on the server |
| A pillar of 3 appears in the client's world at the expected positions, nothing above it | played by the test client |
| The same at negative x and z | played by the test client after a teleport |
| Clearing removes the pillar from the client's world | played by the test client |
| An unknown block name is refused and nothing is placed | played by the test client |
| The block under the player and the dimension are reported | played by the test client |
| A block placed with empty flags is on the server and not in the client's world | played by the test client with a test plugin (negative control) |
| `true` for a far chunk and outside the build height with nothing placed; one stairs state | run once by hand, not part of the repeated checks |
| Whether a block set in an unloaded chunk appears when the chunk loads later | not run |
| Other worlds than the overworld, custom worlds | not run with this template |
| Block entities (chests, signs), biomes, light | not run |
| Large areas, performance | not run |
| Bedrock: `/blocks pillar` and `/blocks clear` answer (the blocks on the client were not read) | played by a headless Bedrock client (join, chat, commands, received screen packets); menu clicks, blocks, movement not run |
