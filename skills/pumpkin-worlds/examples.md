# Pumpkin Worlds: Examples

## Example 1: "My arena floor sometimes has holes, and only on some starts"

Cause: the blocks were placed where no player is. `load_chunk` loads the chunk, but nothing keeps
it loaded, and a block set in an unloaded chunk is lost. `set_block_by_name` reports nothing.

```rust,bad
world.load_chunk(0, 0, true).await;
// ... the server may unload the chunk here, while the other chunks are being generated ...
world.set_block_by_name(pos, "stone".to_string(), BlockFlags::NOTIFY_LISTENERS).await;
```

Fix: keep the chunk loaded first.

```rust
    for (x, z) in [(-1, -1), (-1, 0), (0, -1), (0, 0)] {
        world.set_chunk_force_loaded(x, z, true);
        world.load_chunk(x, z, true).await;
    }
```

The mark is saved with the world. For chunks that are needed only while building, take it away
again with `set_chunk_force_loaded(x, z, false)`.

## Example 2: "`unload_world` says that a player is still in the world, but I teleported everyone"

Cause: `teleport` into another world returns before the player has moved.

```rust,bad
player.teleport(position, None, None, main).await;
server.unload_world(name).await; // Err: 1 players are still in this world
```

Fix: `teleport_world`, which returns when the player is in the other world. Mind the order of its
arguments.

```rust
    // Unlike `teleport`, this returns when the player has changed worlds.
    player.teleport_world(world, position, None, None).await;
```

## Example 3: "Players can name their own private world"

Request: "`/island create <name>`."

- `create_world` cannot report a bad name. An empty one stops the plugin until the server restarts.
  Accept only names made of `a-z`, `0-9`, `_` and `-`, one to about 30 characters long.
- Put a prefix of the plugin in front, `format!("{}_{name}", env!("CARGO_PKG_NAME"))`: without it a
  player could ask for `data` or `players`, which are folders of the server.
- Look first whether it exists: `create_world` silently opens another player's world of that name.
  Keep the owner in a file, since a world that is not loaded cannot be asked.
- After a restart no island is loaded. Open an island when its owner asks for it.

## Example 4: A new map for every round

Request: "Each round should start on fresh terrain."

A world cannot be reset or deleted, and a new seed for an existing folder is ignored. Give each
round a name of its own (`my-game_round_17`) with its own seed, and unload it after the round. The
old folders stay on disk: tell the server's owner which prefix is safe to delete while the server
is stopped. Where the terrain does not matter, keep one world and rebuild the blocks instead.
