---
name: pumpkin-plugin-messaging
description: "讓兩個 Pumpkin（Rust 寫的 Minecraft 伺服器）插件互相溝通：一個插件提供服務（例如金幣、權限、領地），另一個插件傳送請求並等待回覆，並處理載入順序、插件不存在、拒絕與當掉。Use when one Pumpkin plugin needs data or actions of another (a shop that uses an economy plugin, a shared library plugin), when designing the message format between plugins, declaring a plugin dependency, or when send_ipc_message returns Err, a message during on_load finds no plugin, or a plugin is skipped because a dependency is not active. Uses send_ipc_message, handle_ipc_message and PluginMetadata dependencies of pumpkin-plugin-api. Not for Paper/Spigot/Bukkit (ServicesManager, Vault, plugin messaging channels) and not for messages between servers or to client mods."
---

# Pumpkin Plugin Messaging

## Purpose

Let one plugin use another. On Pumpkin every plugin is a closed WebAssembly component: there are no
shared classes, no service registry and no Vault. The one way across is a message of bytes that
gets an answer. This skill covers the contract between the two plugins, who may ask for what, the
load order, and telling "no" apart from "broken". Two projects belong to it: `assets/template/` is
a bank that holds the coins of players, `assets/shop-template/` a shop that takes payment from it.
Both are compiled, loaded into the pinned server release together and played by a test client.

## Triggers

- 插件互通、呼叫另一個插件 / plugins that talk to each other, call another plugin
- 經濟插件、共用金幣、像 Vault 那樣 / economy plugin, shared coins, something like Vault
- 插件相依、載入順序 / plugin dependency, load order
- `send_ipc_message`, `handle_ipc_message`, `dependencies`, `dependency ... is not active`

## When not to use

- Both sides are yours and always installed together: one plugin with two modules is simpler.
- Sharing data by writing into the same file: a plugin has its own data folder only.
- Another server, a proxy or a client mod is on the other side.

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
| Contract | yes | What can be asked, the answers, and which plugins may change something |
| Required or optional | no | Whether the asking plugin can do without the other one |

## What comes back

`send_ipc_message(name, bytes).await` returns a `Result` inside a `Result`:

| Result | Meaning | Checked |
|---|---|---|
| `Ok(Ok(bytes))` | The answer | run (up to 5 MB sent) |
| `Ok(Err(text))` | The other plugin returned an error, **or it has crashed**: then the text is a WebAssembly backtrace | run (both) |
| `Err(())` | No plugin of that name, a different upper or lower case, or the plugin itself | run |

| Fact | Consequence | Checked |
|---|---|---|
| The name is the one in `PluginMetadata`, not the file name | | run |
| `sender` in `handle_ipc_message` is filled in by the server | It can be used to decide who may do what | run |
| `handle_ipc_message` gets no `Server` | Keep the one from `context.get_server()` | run |
| A plugin that does not write `handle_ipc_message` answers every message with an error | | source only |
| While it answers, a plugin can send a message back to the one that asked | No deadlock | run |
| A plugin that panicked stays in the list of `/plugins` and answers every later message with an error | Treat `Err` as "not available", log the text, and never show it to a player | run |
| Plugins load in no set order. In `on_load` the other plugin can still be missing | Declare the dependency, or ask later | run (the answer was `Err(())`) |

## The contract

Put it in one file of the plugin that answers, in words, with examples. Text is enough and can be
tried out by hand; both sides stay free to use other versions of any crate.

```rust
//! A request is UTF-8 text, `1 <word> [amount] <player>`. The 1 is the version. The name comes last
//! because names of Bedrock players can have spaces.
//!
//!   1 balance Pippin       ->  ok 90
//!   1 take 10 Pippin       ->  ok 80, or: no not enough coins
//!   1 give 10 Pippin       ->  ok 90
//!
//! `no <reason>` is an answer the asking plugin has to expect. An error means that the request
//! itself is wrong.
```

A refusal goes into the normal answer (`no ...`), because `Err` also stands for a crash.

## The answering side

```rust
    /// Runs for every message to this plugin. The asking plugin waits for the answer.
    async fn handle_ipc_message(&self, sender: PluginId, message: IpcMessage) -> Result<IpcMessage, String> {
        let server = SERVER.get().ok_or("not ready")?;
        requests::answer(server, &sender, &message).await.map(String::into_bytes)
    }
```

What arrives was written by somebody else: read it with care. `u32` keeps out `take -10`, which
would give 10:

```rust
    let (amount, name) = rest.split_once(' ')?;
    // `u32` leaves out negative amounts: taking -10 would give 10
    let amount = i64::from(amount.parse::<u32>().ok()?);
```

```rust
        Request::Change(..) if !TRUSTED.contains(&sender) => return Ok("no this plugin may not change balances".to_string()),
```

Offer "take 10", not "read the balance" and "set the balance": with two messages somebody else can
spend the same coins in between. Inside the plugin check and change in one step as well, with no
`.await` in between:

```rust
    let coins = {
        let mut all = accounts();
        let coins = all.as_mut()?.get_mut(&id)?;
        *coins = coins.checked_add(by).filter(|new| (0..=MOST).contains(new))?;
        *coins
    };
```

## The asking side

Everything about the other plugin is in one module. The rest of the code sees three outcomes:

```rust
    let bytes = match send_ipc_message(PLUGIN.to_string(), request.as_bytes().to_vec()).await {
        Ok(Ok(bytes)) => bytes,
        // From the plugin itself, or from the server when that plugin has crashed. Not for players.
        Ok(Err(error)) => {
            tracing::error!("{PLUGIN} did not accept {request:?}: {error}");
            return Answer::Broken;
        }
        Err(()) => {
            tracing::error!("{PLUGIN} is not loaded");
            return Answer::Broken;
        }
    };
```

Take the payment first and hand over the goods when the answer is there.

## Load order

```rust
            // The server loads the bank first, and this plugin not at all when the bank is missing.
            dependencies: vec![bank::PLUGIN.into()],
```

Without the bank the log says `Skipping plugin "my-shop": dependency my-bank is not active`. When
your plugin can do without the other one, leave `dependencies` empty, send nothing in `on_load`,
and treat `Err(())` as "that feature is off". There is no field for optional dependencies.

## Checklist

1. The contract is written down with a version, examples and every refusal.
2. The version is checked, and an unknown request is an error, not a guess.
3. `sender` is checked before anything is changed.
4. Amounts cannot be negative; changes are one request each.
5. Refusals are part of the answer; `Err` is logged and shown to players as "not available".
6. `dependencies` names the plugin exactly as its metadata does, or its absence is handled.
7. Nothing waits for another plugin in `on_load` unless it is a declared dependency.
8. Tested with the other plugin present, missing, and saying no.

## Verification status

| Behaviour | Status |
|---|---|
| Both templates compile and load together, the bank first | compiled and run on the server |
| The shop without the bank is not loaded | run on the server |
| Buying: refused without coins, paid with coins, refused again when they run out; the balance is there after a restart | played by the test client |
| The bank refuses a plugin it does not trust, a negative amount, another version and nonsense | played by the test client with separate test code |
| All results of `send_ipc_message`, a message back, 5 MB, 20 messages in one tick, a crashed plugin | played by the test client with separate test code |
| Players who are offline: the bank answers `no player is not online` | played by the test client |
| The shop when the bank crashes while it runs | not run; the result it would get was seen with test code |
| Bedrock: the shop and the bank answer | played by the Bedrock test client; the inventory was not read |
