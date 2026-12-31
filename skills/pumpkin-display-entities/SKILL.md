---
name: pumpkin-display-entities
description: "在 Pumpkin（Rust 寫的 Minecraft 伺服器）插件裡做懸浮文字（全息文字）、會轉動的懸浮物品或方塊，以及可點擊的隱形方框，並在伺服器重啟後找回來、保持內容更新。Use when a Pumpkin plugin needs a hologram, floating text with a live value, a floating or spinning item, a clickable stand, or when holograms pile up after restarts, an item display is empty after a restart, a block display shows the wrong block, text is only readable from one side, or one click runs twice. Uses TextDisplay, ItemDisplay, BlockDisplay, Interaction, EntityDisplayExt and TransformationBuilder of pumpkin-plugin-api. Not for Paper/Spigot/Bukkit or DecentHolograms, and not for the sidebar, titles or boss bars."
---

# Pumpkin Display Entities

## Purpose

Show something in the world that is neither a block nor a mob: text in the air, an item that turns,
a place to click. On Pumpkin these entities are saved with the world, so the work is less in making
them than in finding them again, removing them and repairing what the server does not save. The
project in `assets/template/` places floating texts with a live value and item stands that can be
clicked. It is compiled, loaded into the pinned server release and played by a test client that
reports the text, item, size and rotation it received.

## Triggers

- 懸浮文字、全息文字、懸浮字 / hologram, floating text
- 懸浮物品、會轉的物品、展示台 / floating item, spinning item, item stand
- 點擊隱形方框、可點擊的展示台 / clickable hologram, invisible click box
- 重啟後懸浮字重複、物品消失 / holograms duplicate after a restart, the item is gone
- `TextDisplay`, `ItemDisplay`, `BlockDisplay`, `Interaction`, `TransformationBuilder`

## When not to use

- Sidebar, title, action bar, boss bar: text on the screen, not in the world.
- Something that walks or has health: a mob.
- Players on Bedrock Edition have to read it: see the last line of the table below.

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
| Content | yes | Text, item or block; which part of it changes, and how often |
| Click | no | What a click does |

## What the server does

| Fact | Consequence | Checked |
|---|---|---|
| Displays and interactions are saved with the world: position, text, block, scale, rotation, box size, custom data | **Do not place them in `on_load`**: every start would add another one. Place once, find again by custom data | run (restart) |
| **An `ItemDisplay` is saved without its item.** After a restart it is there and shows nothing | Store the item's id in custom data and set it again | run; the source writes every field but the item |
| `set_teleport_duration` is not kept over a restart | Set it again before moving | run |
| `spawn_entity` returns an `Entity`; `as_text_display()`, `as_item_display()`, `as_block_display()`, `as_interaction()` give the typed handle, `as_display()` what all displays share | Import `EntityDisplayExt`; for `set_plain_text` also `TextDisplayEntityExt` | run |
| `set_block_state_id` wants the id of a block **state**. The id of a block is accepted and shows another block: gold turned into birch wood | `get_default_state_from_block_id(block.id)?.id` | run |
| `\n` in the text starts a new line | | run (text received), the look not run |
| The default `BillboardMode::Fixed` has one front side | `BillboardMode::Center` turns the text to each viewer | run (value received), the look not run |
| No display can be clicked. Only an `Interaction` entity can, and it is invisible | Put one around the item or text | Interaction run; displays: how the vanilla client behaves, not run |
| One right click on an `Interaction` entity arrives as one `PlayerInteractEntityEvent`, a hit as one with the action `Attack`. For a Java player's right click `PlayerInteractAtEntityEvent` follows | Handle one of the two events, see below | run; that the vanilla client sends one packet was read from its code (26.4.1) |
| `get_entities_in_box` returns only what is in loaded chunks | "Not found" does not mean it is gone | run |
| Bedrock Edition has no display entities. The server sends them under their Java names | Give Bedrock players the same information in another way | the name was read by a Bedrock client; that nothing is drawn is not run |

## Finding them again

The world is the only list. Every entity gets a group, and all parts of one thing the same group:

```rust
/// Makes an entity of this plugin. `None` when another plugin cancelled the spawn.
pub async fn spawn(world: &World, kind: EntityType, position: Position, group: &str, content: &str) -> Option<Entity> {
    let entity = world.spawn_entity(kind, position).await;
    // The handle looks fine even then, so ask the world.
    world.get_entity_by_uuid(entity.get_uuid())?;
    entity.set_string(NAMESPACE, GROUP, group).await;
    set_content(&entity, content).await;
    Some(entity)
}
```

A list of positions or runtime ids in a file is a second truth. It goes wrong when an operator uses
`/kill`, and runtime ids change with every load.

## Text with a live value

The text as it was written stays in custom data; what players see is made from it:

```rust
/// Shows the text of this entity again if it differs, and does nothing for other entities.
pub async fn refresh(server: &Server, entity: &Entity) {
    let Some(display) = entity.as_text_display() else { return };
    let Some(written) = marks::content(entity).await else { return };
    let text = shown(server, &written);
    // Every change is sent to every player who sees it.
    if display.get_text().get_text() != text {
        display.set_plain_text(&text);
    }
}
```

One task keeps everything near a player up to date. Entities far from everybody are not loaded and
need no work:

```rust
/// Brings everything near a player up to date, each entity once.
async fn tick(server: Server) {
    stand::next_step();
    let mut done = HashSet::new();
    for player in server.get_all_players() {
        for entity in marks::near(&player.get_world(), player.get_position(), RANGE).await {
            if done.insert(entity.get_uuid().to_string()) {
                hologram::refresh(&server, &entity).await;
                stand::refresh(&entity).await;
                stand::turn(&entity);
            }
        }
    }
}
```

## An item that comes back and turns

```rust
/// Puts the item back if it is missing, and does nothing for other entities. The server saves an
/// item display without its item: after a restart it shows nothing.
pub async fn refresh(entity: &Entity) {
    let Some(display) = entity.as_item_display() else { return };
    if display.get_item().is_some() {
        return;
    }
    if let Some(key) = marks::content(entity).await {
        display.set_item(Some(ItemStack::new(&key, 1))).await;
    }
}
```

Only the id of the item is stored, so a custom name or enchantments are not shown again.

Do not move it every tick. Send a target once a second and let the client draw the way there:

```rust
    display.set_interpolation_duration(i32::try_from(PERIOD_TICKS).unwrap_or(0));
    // Also when it is 0 already: receiving it is what starts the movement on the client.
    display.set_interpolation_start(0);
    display.set_transformation(TransformationBuilder::new().left_rotation(0.0, half_angle.sin(), 0.0, half_angle.cos()).build());
```

A rotation is a quaternion: `(axis * sin(angle / 2), cos(angle / 2))`. Send at most a quarter turn
at a time, since the client takes the shorter way round. To slide an entity to another place, use
`set_teleport_duration(ticks)` and then `entity.teleport(...)`.

## Clicks

```rust
pub struct Click;

impl EventHandler<PlayerInteractEntityEvent> for Click {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerInteractEntityEvent>) {
        let Ok(click) = event.get() else { return };
        if matches!(click.action, EntityInteractionAction::Attack) {
            return;
        }
        let Some(entity) = click.player.get_world().get_entity_by_id(click.entity_id) else { return };
        if entity.as_interaction().is_none() {
            return;
        }
        let Some(key) = marks::content(&entity).await else { return };
        // Your action goes here.
        click.player.send_system_message(TextComponent::text(&format!("This stand shows: {key}")), false);
    }
}
```

One right click on an `Interaction` entity is one event. Do not filter by time: that swallows the
second of two quick clicks. For the same click of a Java player `PlayerInteractAtEntityEvent` comes
as well, so act in one of the two only; this one also arrives for Bedrock players. On a mob it is
different: there one right click can be two events, one for each hand.

`get_last_interaction()` of the entity tells who clicked last, but not when: the event is the way to
react.

## Checklist

1. Nothing is spawned in `on_load` or on join.
2. Every entity carries the plugin's custom data, and there is a command that removes it.
3. Removing takes all parts: the item and its box.
4. The item's id is stored and the item is set again when it is missing.
5. Block displays get a state id, not a block id.
6. Text that must be readable from everywhere has `BillboardMode::Center`.
7. A change is sent only when the content differs; movement is interpolated by the client.
8. A click acts once: one of the two click events is handled, and hits are left out.
9. Tested with a restart, and by joining again afterwards.

## Verification status

| Behaviour | Status |
|---|---|
| Template compiles and loads | compiled and run on the server |
| Text placed, changed and removed; the client received the text and the billboard mode | played by the test client |
| A text that something else changed is put right by the task | played by the test client |
| Stand: the client received the item, the box and the rotations in turn; one click gives one answer; a hit gives none; removing takes both parts | played by the test client |
| After a restart: text, item and box are there once, the item is shown, the click works | played by the test client |
| No item in hand; a player without the permission | played by the test client |
| What the server keeps over a restart, block id and state id, `Interaction` clicks | played by the test client with separate test code |
| The number in `{online}` with more than one player | not run |
| How any of it looks: smoothness, line wrapping, shadow, brightness | not run |
| Bedrock: the commands work, the server holds the text | played by the Bedrock test client; what a player sees is not run |
