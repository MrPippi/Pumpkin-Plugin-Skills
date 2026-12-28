---
name: pumpkin-player-state
description: "在 Pumpkin（Rust 寫的 Minecraft 伺服器）插件裡改變玩家的狀態：傳送（含跨世界）、生命值與飢餓值、遊戲模式、經驗等級、狀態效果，並把位置存起來之後傳送回去。Use when a Pumpkin plugin teleports players (home, spawn, warp, back), heals or damages them, changes game mode, experience or status effects, when a player ends up in the wrong world or dies after a teleport, or state read right after a teleport is stale. Uses the Player methods teleport, set_health, set_food_level, set_gamemode, add_effect of pumpkin-plugin-api. Not for Paper/Spigot/Bukkit (Player#teleport with Location, GameMode enum of Bukkit) and not for inventories."
---

# Pumpkin Player State

## Purpose

Move players and change how they are doing. The calls are simple; what goes wrong is around them:
a saved position without its world, a destination nobody checked (the test player of this skill
was dropped into lava), and reading a player's world right after sending them to another one.
The project in `assets/template/` saves a home on the player and teleports back to it, heals, and
switches the game mode. It is compiled, loaded into the pinned server release, and played by a
test client that reports its own position, health, hunger, level and game mode. What the template
has no command for (effects, flight, the nether) was checked the same way with separate test code.

## Triggers

- 傳送玩家、回家、回重生點、傳送點 / teleport a player, home, spawn, warp
- 跨世界傳送 / teleport to another world or dimension
- 治療、扣血、生命值、飢餓值 / heal, damage, health, hunger
- 遊戲模式、經驗等級、狀態效果 / game mode, experience level, status effect
- `teleport`, `set_health`, `set_food_level`, `set_gamemode`, `add_effect`, `get_position`

## When not to use

- Items a player holds: that is the inventory.
- Reacting to damage, death or movement: those are event handlers.
- Paper, Spigot or Bukkit: `Location`, `Player#teleport(Location)` and Bukkit's `GameMode` do not
  exist here.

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
| Change | yes | What changes for which player: place, health, hunger, mode, level, effect |
| Destination | for teleports | Position and world, and who guarantees that it is safe to stand there |

## What the server does

| Fact | Consequence | Checked |
|---|---|---|
| `player.teleport(position, yaw, pitch, world)` takes the world by value and a position tuple `(x, y, z)`; `None` for yaw and pitch keeps the view | Get the world handle for each call (`player.get_world()` or a lookup) | run (client position) |
| A teleport inside the same world is done when the call returns | `get_position()` right after it gives the new place | run |
| A teleport into another world runs on its own, next to your handler: right after the call `get_world()` and `get_position()` usually still give the old world and place, but can also give the new world with the old position | Report the destination you asked for; do not read it back in the same handler | run (client world and position; both outcomes were seen) |
| The server does not check the destination | A position inside stone is accepted and the player takes damage there; a fixed position in the nether put the test player into lava. Teleport to places a player stood on, or check the blocks first | run (client position and health) |
| A position is `(f64, f64, f64)` without a world | Save the dimension name with it and look the world up again when it is used | run (overworld and nether, also after a restart) |
| `set_health` reaches the client without `send_health()`; a value above the maximum is cut down to it | No extra call; no need to clamp | run (client health) |
| A player with enough food regenerates health by itself | A test that lowers health and looks later sees more; lower the food first or look at once | run |
| `heal(amount)` adds, `damage(amount, type)` subtracts and can kill | Use `set_health` for "exactly this much" | run |
| `set_food_level`, `set_experience_level` reach the client | Saturation is separate (`set_saturation`) and is 0 after hunger was used up | run (client food and level) |
| `set_gamemode` returns `false` when the player already has that mode, and sends nothing then | Tell the difference to the user; do not treat `false` as an error of the server | run (client game mode) |
| Poison takes health over time; instant damage and instant health of amplifier 0 changed health by 6 and 4 | An effect can do what `damage` and `heal` do, without a call to them | run (client health) |
| A teleport to the middle of the End spawns the ender dragon; it threw the test player off a platform at x 8, z 8, with health lost | Choose End destinations away from the centre, or expect the fight | seen once by hand |
| `add_effect` takes a `StatusEffectInstance`; `duration` is in ticks, `amplifier` 0 is level I | `has_effect` is true right after it and the client is sent the effect; `remove_effect` removes it there too | run (client, Speed) |
| An effect stays on a player who leaves: it is sent again, with the time left, on rejoin and after a restart | Do not add it again on every join; remove what was only meant for this visit | run (client, Speed) |
| `set_flying(true)` tells the client to fly, even when the player is not allowed to | Call `set_allow_flight(true)` first; to take flight away call `set_flying(false)` and `set_allow_flight(false)` | run (client flags) |
| Flying and the permission to fly are kept over a rejoin and a restart | Flight given for a limited time has to be taken back by the plugin, also for a player who left meanwhile | run (client flags); taking it back on join is not run |
| Values saved on the player with `PersistentDataHolder` are there after a restart | A home needs no file as long as only its owner uses it | run |

## Saving a place

```rust
/// A position together with the world it is in: coordinates alone name a place in every world.
struct Place {
    position: (f64, f64, f64),
    world: String,
}
```

```rust
        // Where the player stands is a place they can stand: no search for safe ground is needed.
        let (x, y, z) = player.get_position();
        player.set_double(NAMESPACE, HOME_X, x).await;
        player.set_double(NAMESPACE, HOME_Y, y).await;
        player.set_double(NAMESPACE, HOME_Z, z).await;
        player.set_string(NAMESPACE, HOME_WORLD, &player.get_world().get_dimension()).await;
```

`set_double` and the other typed pairs come from `persistent_data::PersistentDataHolder`.
Reading gives `None` as soon as one part is missing:

```rust
async fn saved(player: &Player) -> Option<Place> {
    let x = player.get_double(NAMESPACE, HOME_X).await?;
    let y = player.get_double(NAMESPACE, HOME_Y).await?;
    let z = player.get_double(NAMESPACE, HOME_Z).await?;
    let world = player.get_string(NAMESPACE, HOME_WORLD).await?;
    Some(Place { position: (x, y, z), world })
}
```

## Teleporting

```rust
        // The world is looked up by name every time: it may not exist any more.
        let Some(world) = server.get_world_by_name(&home.world) else {
            return Err(failed("The world of your home is not there any more."));
        };
        // `None` keeps the direction the player looks in.
        player.teleport(home.position, None, None, world).await;
        // A teleport into another world may not be finished here: this handle can report the
        // old or the new world. Say where the player was sent, do not read it back.
        sender.send_message(TextComponent::text("Welcome home."));
```

For a destination that no player chose (a random teleport, a fixed warp in a config file), read
the blocks first: the two blocks at the position must not be solid or liquid, the block below must
be solid. Otherwise the player suffocates, falls or burns, and the server will not stop it.

## Health and hunger

```rust
        // The maximum is not always 20: read it. A value above it is cut down to it anyway.
        player.set_health(player.get_max_health());
        player.set_food_level(FULL_FOOD).await;
        player.set_saturation(FULL_SATURATION);
```

## Game mode

```rust
        // `false`: the player already was in that mode, nothing was sent.
        if !player.set_gamemode(mode).await {
            return Err(failed(&format!("You are already in {name}.")));
        }
```

`GameMode` is `host::common::GameMode` with `Survival`, `Creative`, `Adventure`, `Spectator`.

## Checklist

1. Every saved position has its world's name next to it.
2. The world is looked up when the position is used, and "gone" is handled.
3. A destination no player stood on is checked for air above and solid ground below.
4. Nothing is read back from the player right after a teleport into another world.
5. "Set to exactly" uses `set_health`; `heal` and `damage` are relative.
6. The result of `set_gamemode` is used.
7. Commands that act on the sender answer the console with an error.
8. Durations of effects are in ticks, levels start at amplifier 0.
9. What was only temporary (flight, an effect) is taken back: it is kept when the player leaves.
10. Test from a client: what the server stores and what the player sees can differ.

## Verification status

| Behaviour | Status |
|---|---|
| Template compiles and loads; the console is refused | compiled and run on the server |
| After `/home set`, moving away and `/home`, the client is back at the saved position | played by the test client, which reports its own position |
| The same after a server restart | played by the test client |
| `/home` without a saved home is refused | played by the test client |
| After being damaged, `/heal` brings the client's health to 20 | played by the test client |
| `/gm creative` changes the client's game mode; a second call and an unknown mode are refused | played by the test client |
| Teleport into the nether and back: old or new world right after the call, arrival later, still there after a rejoin and a restart | played by the test client, which is told its world and position |
| A teleport into stone is carried out and the player takes damage | played by the test client |
| `damage`, `heal`, food, experience level, health above the maximum | played by the test client |
| A status effect (Speed) added and removed; sent again on rejoin and after a restart | played by the test client, which prints what it was sent |
| Flying and permission to fly, with and without each other, on rejoin and after a restart | played by the test client, which prints what it was sent |
| A home set in the nether: `/home` from the overworld brings the player back there, also after a restart | played by the test client |
| Teleport into the End (1608 101 8, far from the centre) and back: still there after a rejoin and a restart; a home set there is returned to, also after a restart | played by the test client |
| Night vision (amplifier 0) and strength (amplifier 2): sent to the client, sent again on rejoin and after a restart, removed | played by the test client, which prints what it was sent |
| Poison (amplifier 1) lowers health; instant damage and instant health change it once | played by the test client |
| Death in lava at an unchecked position in the nether | seen once by hand, not part of the repeated checks |
| How effects and flight look and feel on a real client, the effects not named here, the End portal and credits | not run |
| Bedrock: `/gm creative`, a refused second call and `/heal` answer (mode and health on the client were not read) | played by a headless Bedrock client (join, chat, commands, received screen packets); menu clicks, blocks, movement not run |
| Kicking, respawn location, attributes such as maximum health | not run |
