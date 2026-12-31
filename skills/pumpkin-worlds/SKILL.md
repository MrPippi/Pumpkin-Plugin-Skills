---
name: pumpkin-worlds
description: "在 Pumpkin（Rust 寫的 Minecraft 伺服器）插件裡建立、載入、卸載額外的世界（競技場、副本、資源世界），把玩家送進去再送回原處，並設定該世界的邊界、遊戲規則、時間與天氣。Use when a Pumpkin plugin needs a world of its own (arena, minigame, instance, resource world), sends players between worlds, sets a world border or game rules, when unload_world is refused, a floor built in an empty world has holes, or a player who left inside a plugin world comes back in the wrong place. Uses create_world_with_seed, unload_world, teleport_world, get_world_border, set_game_rule of pumpkin-plugin-api. Not for Paper/Spigot/Bukkit (WorldCreator, Multiverse) and not for writing a chunk generator."
---

# Pumpkin Worlds

## Purpose

Give a plugin a world of its own: make it, set it up, send players in, bring them back and unload
it. The calls look simple and most of them never report a problem: a floor built where nobody is
can vanish again, a wrong name ends the whole plugin, and a player who leaves the server inside the
world comes back somewhere else. The project in `assets/template/` is an arena with commands to
open, join, leave and close it. It is compiled, loaded into the pinned server release and played by
a test client that reports the world and position it is in.

## Triggers

- 建立世界、多世界、競技場、副本、資源世界 / create a world, multiworld, arena, instance, resource world
- 卸載世界、世界刪不掉 / unload a world, world cannot be unloaded
- 世界邊界、遊戲規則、固定時間 / world border, game rules, fixed time
- 離線後回到錯的世界 / player rejoins in the wrong world
- `create_world_with_seed`, `unload_world`, `teleport_world`, `get_world_border`, `set_game_rule`

## When not to use

- Moving players inside the server's own worlds, homes and warps: that is player state.
- Generating terrain of your own (`ChunkGenerator`): not covered.
- Paper, Spigot or Bukkit: `WorldCreator` and Multiverse do not exist here.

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
| World | yes | Fixed name, dimension, seed; when it is opened and closed |
| Return place | no | Where players go when they leave; the template uses where they came from |
| Rules | no | Border, game rules, time |

## Making and finding a world

| Fact | Consequence | Checked |
|---|---|---|
| `create_world_with_seed(name, dimension, seed)` makes the folder `world/<name>`, or loads it when it exists, or returns the world when it is loaded already | One call for "open" | run |
| **An empty name ends the plugin**: the call returns a `World` and no error, so the server stops the plugin's code. Its commands do nothing from then on | Use a constant name. Never pass on what a player typed without checking it | run (the server logs `Wasm plugin store driver stopped`) |
| The folder lies inside the server's own `world` folder, next to `data`, `players` and `dimensions` | Put the plugin name in the world name | run (folder), clash not run |
| Parent folders (two dots) in a name are dropped | The world cannot leave the folder | run |
| The seed counts only when the folder is new. Another seed later is ignored, with a warning in the log | A new map needs a new name | run |
| After a restart the world is **not** loaded. `get_world_by_name` gives `None` until it is created again | Open it in `on_load` or on demand; what was built is still there | run |
| `get_dimension()` of an overworld-type arena is `minecraft:overworld`, like the main world | Do not tell worlds apart by dimension. `Uuid` has no `==`: compare `get_uuid().to_string()` | run |
| `get_name()` is `world` for the overworld, the nether and the end alike | Save the dimension for the server's own worlds and the name for yours, see `key` below | run |
| Names are case-sensitive | | run |
| Nothing in the API deletes a world | Only the server's owner can, by removing the folder | source only |

## What is kept

| Kept over unloading and a restart | Lost: set it again each time the world is opened |
|---|---|
| Blocks, game rules, the spawn location, the seed, which chunks are force-loaded | **The border** (back to 59999968 blocks), **the time of day** (back to 0) |

All of it was read back after a restart. Game rules, time, border and rain belong to one world:
the main world keeps its own.

## Opening

```rust
/// What is saved with the world and what is not differs: everything is set each time it is opened.
async fn prepare(world: &World) {
    world.set_game_rule_bool(GameRule::SpawnMobs, false);
    world.set_game_rule_bool(GameRule::KeepInventory, true);
    world.set_game_rule_bool(GameRule::AdvanceTime, false);
    // Not saved: a loaded world starts at time 0 and without a border.
    world.set_time_of_day(NOON);
    let border = world.get_world_border();
    border.set_center(0.0, 0.0);
    border.set_diameter(f64::from(RADIUS * 2), None);

    // A block set in a chunk that is not loaded is lost without an error. Loading is not enough:
    // where nobody is, the server unloads the chunk again, now and then before the floor is done.
    for (x, z) in [(-1, -1), (-1, 0), (0, -1), (0, 0)] {
        world.set_chunk_force_loaded(x, z, true);
        world.load_chunk(x, z, true).await;
    }
```

Without `set_chunk_force_loaded` the floor had holes, or was missing, in 4 of 12 runs, and players
fell through it. With it, in none of 18.

The border is only shown. The client stops a walking player at it, but the server neither holds
nor hurts one who is outside, not even after `set_damage_amount(1.0)` (run). To enforce it, check
positions in a repeating task.

## Sending players in and back

| Call | When it returns | Checked |
|---|---|---|
| `player.teleport(position, yaw, pitch, world)` into another world | Before the player has moved: `get_world()` is still the old one | run |
| `player.teleport_world(world, position, yaw, pitch)` | After the player has moved | run |

Use `teleport_world` whenever something depends on the player being gone. Its arguments are in
another order, and `None` for yaw and pitch takes the direction of the world's spawn location
(source only).

The way back has to be saved before the teleport, with a name that finds the world again:

```rust
/// The name that finds this world again. The server's own three worlds share one name and differ in
/// the dimension; a world made by a plugin has the dimension of one of them and differs in the name.
fn key(server: &Server, world: &World) -> String {
    let dimension = world.get_dimension();
    let own = server.get_world_by_name(&dimension).is_some_and(|found| same(&found, world));
    if own { dimension } else { world.get_name() }
}
```

The saved world can be gone. The spawn location of the main world is no safe place by itself: its
height was 200 where the ground was at 69, and the test player fell to death from there.

```rust
    let world = server.get_world_by_name(MAIN_WORLD)?;
    let spawn = world.get_spawn_location().pos;
    // The height of the spawn location is not the ground: it can be 200 blocks up. Look for the
    // top block, which is only known in a loaded chunk.
    world.load_chunk(spawn.x >> 4, spawn.z >> 4, true).await;
    let ground = world.get_top_block_y(spawn.x, spawn.z);
```

## A player who leaves the server inside

The server saves a player's dimension, not the world. Someone who disconnects in the arena comes
back **in the main world at the arena's coordinates**, even while the arena is still open: here,
130 blocks up in the air. The saved return place says that this happened:

```rust
impl EventHandler<PlayerJoinEvent> for BringBack {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerJoinEvent>) {
        let Ok(join) = event.get() else { return };
        let id = join.player.get_id();
        // The player is not in a world yet. A handle must not be kept either: look them up later.
        scheduler::schedule_delayed_task(JOIN_DELAY, move |server| async move {
            let Some(player) = server.get_player_by_uuid(id) else { return };
            if send_back(&server, &player).await {
                player.send_system_message(TextComponent::text("You were in the arena when you left."), false);
            }
        });
    }
}
```

## Closing

`unload_world` saves the world and answers with an error when a player is inside, for a name that
is not loaded, and for the server's main world. Send everyone out first:

```rust
        // A world with a player in it cannot be unloaded. `send_back` has moved the player when it returns.
        for player in server.get_players_in_world(world) {
            travel::send_back(&server, &player).await;
        }
        // Saves the world first. Somebody may have entered meanwhile: the error says so.
        if let Err(error) = server.unload_world(NAME.to_string()).await {
            tracing::warn!("the arena stays open: {error}");
            return Err(failed("The arena could not be closed. Try again."));
        }
```

`send_back` moves only players whose return place is saved. If players can get in another way (an
operator's teleport), send the rest to a fixed place too, or the world stays open.

## Checklist

1. The world name is a constant with the plugin name in it; it can never be empty.
2. Border and time are set every time the world is opened.
3. Chunks are force-loaded before blocks are placed where no player is.
4. Worlds are compared by UUID text, not by dimension.
5. The way back is saved before the teleport and removed after it.
6. A saved world that is gone leads to checked ground, not to the bare spawn location.
7. Players who left the server inside are put back when they join.
8. Closing uses `teleport_world`, and the result of `unload_world` is read.
9. Tested with a restart while the world was open.

## Verification status

| Behaviour | Status |
|---|---|
| Template compiles and loads; open, close, open again after a restart, the floor is complete | compiled and run on the server |
| Join, a second join refused, leave back to the exact place, the client is sent the arena's border | played by the test client |
| Closing with the player inside moves them out and unloads the world | played by the test client |
| Leaving the server inside: back at the old place on rejoin and after a restart | played by the test client |
| From the nether into the arena and back to the nether | played by the test client |
| The world to return to is gone: the player stands on the ground at the spawn point | played by the test client |
| What is kept and lost over unloading and a restart, refused unloads, the ignored seed, the empty name | run on the server with separate test code |
| Rain in one world is shown to the player in it; the main world stays dry | played by the test client |
| Several players at once; a world of the nether or end type; dying in the arena | not run |
| How the border looks on a real client; a border that moves over time | not run |
| Bedrock: open, join, leave and close; the server reports the player in the arena and back | played by the Bedrock test client; the border and what the world looks like are not run |
