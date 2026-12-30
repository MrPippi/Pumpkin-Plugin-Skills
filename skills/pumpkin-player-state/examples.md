# Pumpkin Player State: Examples

## Example 1: "`/back` sends players to the right coordinates in the wrong world"

Cause: only the position was saved.

```rust,bad
let (x, y, z) = player.get_position(); // saved alone: these numbers exist in every world
```

Fix: save the dimension with it and look the world up when it is used.

```rust
        player.set_string(NAMESPACE, HOME_WORLD, &player.get_world().get_dimension()).await;
```

```rust
        // The world is looked up by name every time: it may not exist any more.
        let Some(world) = server.get_world_by_name(&home.world) else {
            return Err(failed("The world of your home is not there any more."));
        };
```

## Example 2: A random teleport

Request: "`/rtp` sends the player somewhere within 1000 blocks."

The server puts the player exactly where it is told, into stone, lava or the air above a ravine.
A fixed position in the nether killed the test player of this skill.

- Pick x and z, then find a y where the player can stand. The chunk there has to be loaded first:
  a block read in a chunk that is not loaded answers air for everything.
- Accept the place only when the block below is solid and not a liquid and the two blocks at the
  position are air. Try a few places and give up with a message.
- Teleport to the middle of the block (`x + 0.5`, `z + 0.5`) and to the top of the block below.

`world.load_chunk(x >> 4, z >> 4, true).await` loads the chunk, generating it if needed; blocks
written and read right after it were there (run in the overworld and the nether).

## Example 3: "After the teleport my code thinks the player is still in the old world"

```rust,bad
player.teleport((0.5, 100.0, 0.5), None, None, nether).await;
let now = player.get_world().get_dimension(); // the old dimension or the new one
```

A teleport into another world runs on its own: when the call returns it may not have started, be
half done, or be finished. Use what you asked for: you know the world and the position you passed.
If something must happen after the arrival, do it in a delayed task that looks the player up again
by name.

The message of the template is sent without reading anything back:

```rust
        player.teleport(home.position, None, None, world).await;
        // A teleport into another world may not be finished here: this handle can report the
        // old or the new world. Say where the player was sent, do not read it back.
        sender.send_message(TextComponent::text("Welcome home."));
```

## Example 4: Speed for 30 seconds

Request: "`/boost` gives Speed II for 30 seconds."

Build a `StatusEffectInstance` (in `host::status_effect`) with `effect_type: StatusEffectType::Speed`,
`duration: 600` (ticks), `amplifier: 1` (level II), `ambient: false`, `show_particles: true`,
`show_icon: true`, and pass it to `player.add_effect(..).await`. `has_effect` is true right after
the call, and a client is sent the effect with its level and duration (run with a test client).
It stays on a player who leaves and is sent again, with the time left, when they come back.
