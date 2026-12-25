# Pumpkin World and Blocks: Examples

## Example 1: "The block is only there after I log in again"

Cause: the block was set without `NOTIFY_LISTENERS`. The server stores it; the clients that are
online are never told and keep showing the old block until they load the chunk again.

```rust,bad
world.set_block_by_name(pos, "gold_block".to_string(), BlockFlags::empty()).await;
```

Fix: one function for the flags, used by every change.

```rust
fn update_flags() -> BlockFlags {
    BlockFlags::NOTIFY_NEIGHBORS | BlockFlags::NOTIFY_LISTENERS
}
```

The same holds for `break_block` and `set_block_state`.

## Example 2: "The platform is one block off when I stand at negative coordinates"

Cause: a cast instead of `floor`.

```rust,bad
let x = position.0 as i32; // -10.5 becomes -10, the block is -11
```

```rust
pub fn feet_of(player: &Player) -> BlockPos {
    let (x, y, z) = player.as_entity().get_position();
    BlockPos { x: x.floor() as i32, y: y.floor() as i32, z: z.floor() as i32 }
}
```

It works at positive coordinates either way, which is why it survives testing at spawn.

## Example 3: A 5x5 platform under the player

Request: "`/platform` puts a glass floor under me."

- Start from the block below the feet: `offset(feet_of(&player), 0, -1, 0)`.
- Loop `dx` and `dz` from -2 to 2 and call the template's `place` for each position.
- Count what `place` confirmed and tell the player when it is fewer than 25, as the pillar does.
- Decide what happens to blocks that are already there: `place` replaces them. To keep them, read
  first and skip positions that are not air:

```rust
        let below = world.get_block(offset(feet, 0, -1, 0));
```

## Example 4: Stairs that face the player

Request: "Place oak stairs facing east."

`set_block_by_name` gives the default state, which faces north. Pick the state by its properties
and place it by id:

- `Block::from_name("oak_stairs")`, then `get_states()`.
- Find the state whose `get_properties()` contains `("facing", "east")` and the values you want
  for `half`, `shape` and `waterlogged`; there are 80 states for stairs.
- `world.set_block_state(pos, state.id, flags).await` with the flags of Example 1.

Run once by hand for one state; the template does not contain it.
