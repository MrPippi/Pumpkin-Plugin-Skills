# Pumpkin Events: Examples

## Example 1: "I set cancelled = true and nothing happens"

Two causes, both silent unless the error is logged.

```rust,bad
let Ok(mut chat) = event.get() else { return };
chat.cancelled = true; // changes a copy; nothing is written back
```

```rust,bad
// registered with `false`: the handler runs, but `update` returns an error
context.register_event_handler::<PlayerChatEvent, _>(chat::Filter, EventPriority::Highest, false);
```

The working pair: register with `true`, change through `update`, and log when it is refused.

```rust
        context.register_event_handler::<PlayerChatEvent, _>(chat::Filter, EventPriority::Normal, true);
```

```rust
        // `update` reads the event, applies the change and writes it back.
        if event.update(|chat| chat.cancelled = true).is_err() {
            tracing::error!("the chat filter is not registered as blocking and cannot cancel");
            return;
        }
```

## Example 2: Two handlers for one event, in a fixed order

Request: "Censor first, then format what is left."

The order is the order of registration. Setting `EventPriority::Highest` on one of them changes
nothing in this release.

```rust
        context.register_event_handler::<PlayerChatEvent, _>(chat::Filter, EventPriority::Normal, true);
        context.register_event_handler::<PlayerChatEvent, _>(chat::Shout, EventPriority::Normal, true);
```

The second handler still receives messages the first one cancelled, so it checks:

```rust
        // An earlier handler may have cancelled the event: it still reaches every later handler.
        if chat.cancelled {
            return;
        }
```

If the two handlers live in different plugins, the order is the order in which the plugins load,
which this skill has not tested. Put handlers that depend on each other in one plugin.

## Example 3: Protect another block type, with an exemption

Request: "Nobody but admins may break beacons."

1. Add the id to the list in `src/protect.rs`. The event reports `minecraft:beacon`; the handler
   strips the namespace, so list the bare id.

```rust
/// Block ids as the server reports them.
const PROTECTED: &[&str] = &["gold_block"];
```

2. The exemption is the permission registered in `on_load`. Its node starts with the plugin name.

```rust
// A permission node must start with the plugin name and a colon, or the plugin fails to load.
pub const BYPASS: &str = concat!(env!("CARGO_PKG_NAME"), ":bypass");
```

3. Test it away from spawn, or with `spawn_protection = 0` at the top of `pumpkin.toml`. Inside the
   protected radius a normal player sees `<name> is under spawn protection` and your handler is
   never called, which looks exactly like a working plugin.

## Example 4: Count something without touching it

Request: "Log every chat message with whether it was blocked."

Register with `false`. The handler runs after every handler that can edit, so it sees the outcome,
and it cannot break anything by mistake.

```rust
        // Runs after every handler registered with `true`, whatever the order of registration.
        context.register_event_handler::<PlayerChatEvent, _>(chat::Audit, EventPriority::Normal, false);
```

```rust
impl EventHandler<PlayerChatEvent> for Audit {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerChatEvent>) {
        let Ok(chat) = event.get() else { return };
        let name = chat.player.get_name();
        if chat.cancelled {
            tracing::info!("chat of {name} was stopped: {}", chat.message);
        } else {
            tracing::info!("chat of {name} went out as: {}", chat.message);
        }
    }
}
```
