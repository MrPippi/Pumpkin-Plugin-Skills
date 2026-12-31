---
name: pumpkin-events
description: "在 Pumpkin（Rust 寫的 Minecraft 伺服器）插件裡註冊事件處理器：修改或取消事件（聊天、玩家加入、破壞方塊）、只觀察結果、blocking 參數的意義，以及處理器實際的執行順序。Use when a Pumpkin plugin must react to, change or cancel an event (chat filter, join message, block protection), when cancelling or editing an event has no effect, when handlers run in an unexpected order, or when EventPriority seems to be ignored. Uses register_event_handler, EventHandler and EventRef of pumpkin-plugin-api. Not for Paper/Spigot/Bukkit listeners."
---

# Pumpkin Events

## Purpose

Write event handlers that really change what happens. The traps are not in the signatures: an edit
made on the value `get` returns is thrown away, a handler registered with the wrong flag cannot
cancel, a cancelled event still reaches every later handler, and the priority argument does not
order anything. The project in `assets/template/` filters and rewrites chat, replaces the join
message and protects a block type. It is compiled, loaded into the pinned server release, and played
by a test client that chats and mines.

## Triggers

- 事件處理器、監聽事件、事件監聽器 / event handler, event listener, listen for an event
- 取消事件、修改事件、取消沒有作用 / cancel an event, edit an event, cancelling has no effect
- 聊天過濾、加入訊息、方塊保護 / chat filter, join message, block protection
- 事件優先順序、處理器執行順序 / event priority, handler order
- `register_event_handler`, `EventHandler`, `EventRef`, `EventPriority`, `PlayerChatEvent`, `BlockBreakEvent`

## When not to use

- Chest menus: clicks in a menu need their own bookkeeping (which menu, which button) on top of this.
- Commands: a command is registered, not listened for.
- Paper, Spigot or Bukkit: `@EventHandler`, `ignoreCancelled` and listener priorities do not exist here.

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
| Events | yes | Which events, and for each: edit, cancel or only observe |
| Bypass permission | no | Who is exempt from a restriction |

## What the server does

| Fact | Consequence | Checked |
|---|---|---|
| The third argument of `register_event_handler` (`blocking`) decides whether the handler may change the event | `true`: `set` and `update` work. `false`: they return an error and the event is unchanged | run |
| `event.get()` returns a copy | Changing the copy does nothing. Write it back with `set`, or use `update` | run |
| Handlers registered with `true` run one at a time, in the order they were registered | The order of the lines in `on_load` is the order of execution | run |
| **Between plugins the handlers of the plugin that was loaded first run first.** Plugins load in the order in which the system lists the folder: by file name on Windows, in no fixed order on Linux. The same two plugins changed places between two Linux machines | Do not count on seeing an event before or after another plugin. To see what all of them left, register with `false` | run |
| `EventPriority` does not reorder handlers | Four handlers registered as `Lowest`, `Highest`, `Normal`, `High` ran in exactly that order. Do not rely on priority | run |
| Handlers registered with `false` run after all the others | They see the final event, including `cancelled` | run |
| A cancelled event still reaches every later handler | There is no "ignore cancelled" option. Check `cancelled` yourself | run |
| The server can start another dispatch while a handler is suspended at an `.await` | Handlers take `&self`. Never hold a lock guard across `.await` | crate documentation |
| `BlockBreakEvent.block` is namespaced (`minecraft:gold_block`) | Item registry keys from `get_registry_key` are bare (`gold_block`). Normalise before comparing | run |
| `BlockBreakEvent.player` is an `Option` | Handle `None`: a decision that needs a permission has no one to ask | source only |
| Spawn protection is applied before `BlockBreakEvent` | Near spawn (default radius 16) a non-operator's break is refused and the event never fires. Opening a chest there is refused the same way. Test elsewhere or set `spawn_protection = 0` | run |
| Editing `join_message` of `PlayerJoinEvent` replaces the message | The server log shows the new text instead of `<name> joined the game` | run |
| The crate declares 285 event records | Declared does not mean fired. Only `PlayerChatEvent`, `PlayerJoinEvent`, `BlockBreakEvent` and, for the order between plugins, `EntityDamageEvent` were run for this skill; test any other event before building on it | run (those four) |

## Registration

```rust
        // The last argument decides what a handler may do: `true` can change and cancel the event,
        // `false` only sees the result.
        //
        // Handlers that change an event run one after another in the order of these lines; the
        // priority argument does not reorder them. Register the filter before the handler that
        // rewrites what the filter let through.
        context.register_event_handler::<PlayerChatEvent, _>(chat::Filter, EventPriority::Normal, true);
        context.register_event_handler::<PlayerChatEvent, _>(chat::Shout, EventPriority::Normal, true);
        // Runs after every handler registered with `true`, whatever the order of registration.
        context.register_event_handler::<PlayerChatEvent, _>(chat::Audit, EventPriority::Normal, false);

        context.register_event_handler::<PlayerJoinEvent, _>(welcome::Welcome, EventPriority::Normal, true);
        context.register_event_handler::<BlockBreakEvent, _>(protect::Protect, EventPriority::Normal, true);
```

`register_event_handler` returns an id. `pumpkin_plugin_api::events::unregister_event_handler(id)`
removes the handler again (source only, not run).

## Cancel

```rust
impl EventHandler<PlayerChatEvent> for Filter {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerChatEvent>) {
        // `get` hands out a copy of the event; changing the copy changes nothing.
        let Ok(chat) = event.get() else { return };
        let lowered = chat.message.to_lowercase();
        if !BANNED.iter().any(|word| lowered.contains(word)) {
            return;
        }
        // `update` reads the event, applies the change and writes it back.
        if event.update(|chat| chat.cancelled = true).is_err() {
            tracing::error!("the chat filter is not registered as blocking and cannot cancel");
            return;
        }
        chat.player.send_system_message(TextComponent::text("That message was not sent."), false);
    }
}
```

`update` is synchronous: read, change, write. When the decision needs an `.await` (a permission
check, an inventory lookup), do the awaiting first and call `update` at the end, as below.

## Cancel depending on who did it

```rust
impl EventHandler<BlockBreakEvent> for Protect {
    async fn handle(&self, _server: Server, event: EventRef<'_, BlockBreakEvent>) {
        let Ok(breaking) = event.get() else { return };
        let block = breaking.block.strip_prefix("minecraft:").unwrap_or(&breaking.block);
        if !PROTECTED.contains(&block) {
            return;
        }
        // Not every break has a player: explosions and other causes arrive with `None`.
        let allowed = match &breaking.player {
            Some(player) => player.has_permission(BYPASS.to_string()).await,
            None => false,
        };
        if allowed {
            return;
        }
        if event.update(|breaking| breaking.cancelled = true).is_err() {
            tracing::error!("the protection handler is not registered as blocking and cannot cancel");
            return;
        }
        tracing::info!("kept {} at {} {} {}", breaking.block, breaking.block_pos.x, breaking.block_pos.y, breaking.block_pos.z);
        if let Some(player) = &breaking.player {
            player.send_system_message(TextComponent::text("That block is protected."), false);
        }
    }
}
```

## Edit

```rust
impl EventHandler<PlayerChatEvent> for Shout {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerChatEvent>) {
        let Ok(chat) = event.get() else { return };
        // An earlier handler may have cancelled the event: it still reaches every later handler.
        if chat.cancelled {
            return;
        }
        let Some(text) = chat.message.strip_prefix(SHOUT_PREFIX) else { return };
        let loud = text.to_uppercase();
        if event.update(|chat| chat.message = loud).is_err() {
            tracing::error!("the shout handler is not registered as blocking and cannot edit");
        }
    }
}
```

A field that holds a resource (a text component) is moved into the event, so it is built inside the
closure:

```rust
impl EventHandler<PlayerJoinEvent> for Welcome {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerJoinEvent>) {
        let Ok(join) = event.get() else { return };
        let name = join.player.get_name();
        // A resource such as a text component is moved into the event, so build it inside the closure.
        if event.update(|join| join.join_message = TextComponent::text(&format!("{name} is here"))).is_err() {
            tracing::error!("the join handler is not registered as blocking and cannot edit");
        }
        tracing::info!("welcomed {name}");
    }
}
```

## Observe

Register with `false` when the handler only logs, counts or reacts. It runs after the handlers that
can edit, so what it reads is what the server will act on.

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

## Checklist

1. Every handler that edits or cancels is registered with `true`; every other one with `false`.
2. The lines in `on_load` are in the order the handlers must run. Priority is not a substitute.
3. Every edit goes through `update` or `set`, and its error is logged, not ignored: it is the only
   sign that a handler was registered with the wrong flag.
4. Handlers that should skip cancelled events check `cancelled` first.
5. No lock guard is alive at an `.await`.
6. Ids are normalised before comparison (strip `minecraft:`).
7. `Option` fields such as `player` have a decision for `None`.
8. Each event the plugin relies on was seen firing on a real server, away from spawn protection.

## Verification status

| Behaviour | Status |
|---|---|
| Template compiles and loads | compiled and run on the server |
| Banned chat is stopped and the sender is told; other chat goes out | played by the test client, read from the server log |
| `!text` is rewritten to upper case; a banned shout stays stopped and is not rewritten | played by the test client |
| The observing handler logs the final message and `cancelled` | played by the test client |
| The join message is replaced | played by the test client, read from the server log |
| A protected block stays for a normal player, breaks for an operator, breaks without the plugin | played by the test client |
| Inside spawn protection the event does not fire | played by the test client |
| Handlers run in registration order whatever their priority; an observer cannot edit | played by the test client with a separate test plugin |
| Two plugins with a handler for the same event, loaded in either order | played by the test client with separate test code (`EntityDamageEvent`) |
| Whether other players receive the edited chat text | not run: the test client does not print player chat |
| `unregister_event_handler` | not run |
| Breaks without a player (`player` is `None`) | not run |
| Any other of the declared events | not run for this skill |
| Bedrock: banned chat is stopped and the sender is told, other chat goes out, `!text` is rewritten | played by a headless Bedrock client (join, chat, commands, received screen packets); menu clicks, blocks, movement not run |
