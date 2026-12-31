# Pumpkin Display Entities: Examples

## Example 1: "After every restart there is one more hologram on top of the old ones"

Cause: the hologram is spawned in `on_load`. The server saved the old one with the world.

```rust,bad
async fn on_load(&self, context: Context) -> Result<()> {
    let entity = world.spawn_entity(EntityType::TextDisplay, position).await;
```

Fix: place it once, by command, with custom data of the plugin on it, and only change it later.
The template's `marks::near` finds it again.

To clean up what is already there, look for `EntityType::TextDisplay` around the place with
`get_entities_in_box` and call `remove()`. Old ones carry no mark, so check the text first: other
plugins may have texts there as well.

## Example 2: "My floating diamond is invisible since the restart"

Cause: the server saves an item display without its item. Position, scale and rotation are kept.

Fix: keep the item's id in custom data when the display is made, and set the item again when
`get_item()` is `None`. Do this in a repeating task or when a player comes near, not in `on_load`:
the chunk is not loaded then, so the entity cannot be found.

```rust
    if let Some(key) = marks::content(entity).await {
        display.set_item(Some(ItemStack::new(&key, 1))).await;
    }
```

## Example 3: "The block display shows birch wood instead of gold"

Cause: a block id where a block state id is expected. Both are plain numbers.

```rust,bad
let gold = get_block_by_name("gold_block")?;
display.set_block_state_id(gold.id);
```

Fix: ask for the default state of the block with `get_default_state_from_block_id(gold.id)`, which
is an `Option`, and pass the `id` of that state. For another state, such as a slab in the upper
half, take the id from the list of the block's states instead.

## Example 4: A shop stand

Request: "Right-clicking the floating item should open my shop."

- Keep `Click` as it is and put the call that opens the menu where the message is sent. Do not also
  open it from `PlayerInteractAtEntityEvent`, which comes for the same click.
- Tell stands apart by their content, or store a shop name next to it in the same namespace.
- The box is an entity: it takes clicks and hits meant for whatever is behind it. Keep it as small
  as the item.
