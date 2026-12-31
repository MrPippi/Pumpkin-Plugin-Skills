---
name: pumpkin-project-setup
description: "建立能編譯、能被 Pumpkin（Rust 寫的 Minecraft 伺服器）載入的最小 Rust 插件專案：鎖定 pumpkin-plugin-api、編譯成 WebAssembly 元件、放進 plugins/，並排查載入失敗與從 0.2.x 升級。Use when creating a new Pumpkin server plugin in Rust, fixing a Pumpkin plugin that fails to load (\"Failed to load plugin\", \"unsupported version of the API\"), or upgrading a plugin from pumpkin-plugin-api 0.2.x. Not for Paper/Spigot/Bukkit Java plugins."
---

# Pumpkin Project Setup

## Purpose

Create the smallest Rust plugin that compiles and that a Pumpkin server actually loads, and find out
why a plugin does not load. The project in `assets/template/` is a real Cargo project: it is compiled
and loaded into the pinned server release by this skill's maintainers' checks, so copy it instead of
writing the files from memory. The plugin API changes between releases, and code written for the
previous release does not compile.

## Triggers

- 建立 Pumpkin 插件、Pumpkin 插件專案、Pumpkin 插件範本 / create a Pumpkin plugin, new Pumpkin plugin project, plugin template
- 插件載入失敗、伺服器沒有載入我的插件 / plugin fails to load, `Failed to load plugin`, `unsupported version of the API`
- 升級 Pumpkin 插件 API / upgrade from `pumpkin-plugin-api` 0.2.x
- `pumpkin-plugin-api`, `register_plugin!`, `PluginMetadata`

## When not to use

- Paper, Spigot, Bukkit, Folia, Velocity or any other Java plugin: Pumpkin does not load them and shares no API with them.
- Changing the Pumpkin server itself (its source is GPL-3.0; a plugin depends only on the API crate).
- The plugin already loads and the question is about commands, events, menus or storage: this skill only covers the project and the load.

## Versions

| Item | Value |
|---|---|
| Server | Pumpkin 0.3.1 (release `0.3.1+26.4.1-26.70`) |
| API crate | `pumpkin-plugin-api = "=0.3.0"` (MIT OR Apache-2.0) |
| Compilation target | `wasm32-wasip3` |
| Toolchain | Rust 1.97 or newer, stable channel |

A plugin and a server must agree on the API version: the server refuses a plugin built with another
one. Keep the exact `=` requirement and change it only together with the server.

## Inputs

| Input | Goes to | Rules |
|---|---|---|
| Plugin name | `name` in `Cargo.toml` | Must not contain `:` and must not be `minecraft` or `pumpkin`. The server uses it in `plugins`, in `[plugins.overrides.<name>]` and for the data folder `plugins/data/<name>`. |
| Authors | `authors` in `Cargo.toml` | Optional list. |
| Description | `description` in `Cargo.toml` | Optional, one sentence. |

The template reads all of them from `Cargo.toml` at compile time, so `src/lib.rs` needs no edit for a
rename. Renaming the `MyPlugin` type is optional.

## Project files

Copy `assets/template/` (including the hidden `.cargo/` folder and `Cargo.lock`), then edit `Cargo.toml`.
`Cargo.lock` holds the dependency versions the template was verified with. After renaming the package,
build once without `--locked` (Cargo rewrites the package's own entry), then use `--locked` in CI.

`Cargo.toml`:

```toml
[package]
name = "my-plugin"
version = "0.1.0"
edition = "2024"
rust-version = "1.97"
authors = ["Your Name"]
description = "A minimal Pumpkin plugin."
publish = false

[lib]
crate-type = ["cdylib"]

[dependencies]
pumpkin-plugin-api = "=0.3.0"
tracing = { version = "0.1.44", default-features = false, features = ["std"] }
```

- `crate-type = ["cdylib"]` is required; without it no `.wasm` is produced.
- `tracing` is the logging API. The API crate installs the subscriber that forwards `tracing::info!` and the other macros to the server log, but does not re-export the macros.
- No `[workspace]`. If the plugin lives inside a workspace, move `.cargo/config.toml` to the workspace root.

`.cargo/config.toml` makes the WebAssembly target the default, so a plain `cargo build` is correct:

```toml
[build]
target = "wasm32-wasip3"
```

`src/lib.rs`, the plugin type and its metadata:

```rust
use pumpkin_plugin_api::{Context, Plugin, PluginMetadata, Result, register_plugin};

struct MyPlugin;

impl Plugin for MyPlugin {
    fn new() -> Self {
        Self
    }

    // Synchronous and pure: the server reads it before `on_load`.
    // No server API calls and no I/O in here.
    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: env!("CARGO_PKG_NAME").into(),
            version: env!("CARGO_PKG_VERSION").into(),
            authors: env!("CARGO_PKG_AUTHORS")
                .split(':')
                .filter(|author| !author.is_empty())
                .map(Into::into)
                .collect(),
            description: env!("CARGO_PKG_DESCRIPTION").into(),
            dependencies: Vec::new(),
            permissions: Vec::new(),
        }
    }
```

The lifecycle callbacks and the registration:

```rust
    async fn on_load(&self, _context: Context) -> Result<()> {
        tracing::info!("{} {} loaded", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        Ok(())
    }

    async fn on_unload(&self, _context: Context) -> Result<()> {
        tracing::info!("{} unloaded", env!("CARGO_PKG_NAME"));
        Ok(())
    }
}

register_plugin!(MyPlugin);
```

Rules that the compiler does not enforce:

- `register_plugin!(Type)` exactly once, at the top level of the crate. Without it the file is not a plugin.
- All six `PluginMetadata` fields are required; use `Vec::new()` for empty lists.
- `metadata()` and `new()` are synchronous and run before the plugin is loaded. Calling the server from them is an error. Register commands, events and tasks in `on_load`.
- `on_load` and `on_unload` are `async fn`. Returning `Err` from `on_load` fails the load; the server then calls `on_unload`, so `on_unload` must cope with a half-finished `on_load`.
- The plugin type must be `Send + Sync + 'static`. Keep state behind interior mutability and do not hold a lock or a mutable borrow across an `.await`: another callback of the same plugin may run in between.
- `permissions` lists sandbox permissions (files, network). Leave it empty unless the plugin needs one; see the load failure table for what a non-empty list requires.

## Build and install

```sh
rustup target add wasm32-wasip3     # once per machine
cargo build --release
```

The plugin is `target/wasm32-wasip3/release/<name>.wasm`, with `-` in the package name replaced by `_`
(`my-plugin` → `my_plugin.wasm`). Copy that one file to the `plugins/` folder next to where the server
is started (the server resolves `plugins/` from its working directory and does not look into
subfolders), then start the server. `plugins/` is created on the first start if it is missing.

## Confirm the load

Do not rely on the server starting or on its exit code: **a server whose plugin failed to load starts
normally and exits with code 0.** Check both:

1. The log contains `Loaded my-plugin (0.1.0)` and the plugin's own `on_load` message, and no line with `Failed to load plugin` or `Failed to initialize plugin`.
2. The console command `plugins` lists the plugin: `Plugins (1):  my-plugin`.

The warning `Plugin './plugins/my_plugin.wasm' is unsigned` is normal for a plugin you built yourself and
does not stop the load. The log can contain ANSI colour codes; strip them before matching text in a script.

## Load failures

Every message was seen on the pinned server release.

| Log line or symptom | Cause | Fix |
|---|---|---|
| `Failed to load plugin from "./plugins/x.wasm": ...` and the plugin is missing from `plugins` | The file is not a loadable plugin; the text after the colon says why (next rows). | See the matching row. |
| `... Failed to load plugin as component: magic header not detected ...` | The file is not WebAssembly at all: truncated or corrupted copy, or another file renamed to `.wasm`. | Rebuild with the target above and copy the file from `target/wasm32-wasip3/release/`. |
| `... Plugin is built against an unsupported version of the API: 0.1.0` (or another number) | Built with a `pumpkin-plugin-api` release this server does not accept. A 0.2.x build reports `0.1.0`: the number is the interface version, not the crate version. | Set the dependency to the version in the table above, fix the code (next section), rebuild. |
| `... Could not identify the plugin API version (does not export pumpkin:plugin/metadata?)` | `register_plugin!` is missing, or the crate is not a `cdylib`. | Add the macro call and `crate-type = ["cdylib"]`. |
| `... Plugin was built against a different iteration of the API: component imports instance ..., but a matching implementation was not found in the linker` | The plugin imports something this server does not have, for example a canary server with a release API crate. | Use the server release that matches the API crate. |
| `Failed to initialize plugin <name>: Initialization failed: <text>` | `on_load` returned `Err(<text>)`. `on_unload` has already run when this line appears. | Fix the cause; the text is the plugin's own error. |
| `No interactive console to confirm permissions for plugin "<name>"; pre-approve them ...` followed by `Permission denied for plugin "<name>", skipping loading.` (both are `WARN`, not `ERROR`) | `permissions` is not empty and the server has no terminal to ask on (service, container, CI), or the pre-approval does not name the permission exactly. | Pre-approve in `pumpkin.toml`, see below. |
| `Loader error: Runtime error: Plugin "<name>": name <name> is reserved by the server`, or `... Invalid plugin name "<name>": only ASCII letters, digits, '_' and '-' are allowed (max 64)` | The name is `pumpkin` or `minecraft`, or has a character such as `:` in it. | Rename the package. |
| `Skipping plugin "...": another file declares the name "<name>"` (`WARN`) | Two files in `plugins/` declare the same name, usually an old build under another file name. | Delete the old file. |
| The server itself ends at once on Linux: ``version `GLIBC_2.43' not found`` | The release binary needs glibc 2.43 or newer, as in Ubuntu 26.04. Ubuntu 24.04 has 2.39. It has nothing to do with the plugin. | Run the server on a newer distribution or in a container with one. |
| No log line about the plugin at all | The file is not directly in `plugins/` of the server's working directory, does not end in `.wasm`, or `[plugins] enabled = false`. | Move the file; check `pumpkin.toml`. |
| No `.wasm` in `target/` | Missing `cdylib`, or the build did not use the WebAssembly target (look for the file under `target/release/` instead). | Restore both template settings. |
| `error[E0463]: can't find crate for std` | The target is not installed for the active toolchain. | `rustup target add wasm32-wasip3` |

Pre-approving permissions for a server without an interactive console, in `pumpkin.toml` (the file only
needs the keys that differ from the defaults). Permission names use dots and are compared literally;
`fs:read:data` is not a permission: with it the plugin is still denied.

```toml
[plugins.overrides.my-plugin]
allowed_permissions = ["fs.read.data", "fs.write.data"]
```

An approved plugin logs `Plugin "<name>" uses the following permissions: [...]` after `Loaded ...`.
`context.get_data_folder()` then returns the path as the plugin sees it (`data`); on disk it is
`plugins/data/<name>/` under the server's working directory.

## Upgrading from 0.2.x

A plugin built with 0.2.x is refused by this server (`unsupported version of the API`), so upgrading
means rebuilding. Compared from the published sources of `pumpkin-plugin-api` 0.2.1 and 0.3.0. <!-- not-current -->
The refusal of a 0.2.x build and the lifecycle part are compiled and run by this skill's checks; the
other rows are read from the crate source and marked "source only".

1. `Cargo.toml`: set `pumpkin-plugin-api = "=0.3.0"` and keep `tracing` as a direct dependency.
2. Build for `wasm32-wasip3` (`.cargo/config.toml` above).
3. Make the lifecycle callbacks `async`. Before:

```rust,bad
impl Plugin for MyPlugin {
    fn on_load(&self, context: Context) -> Result<()> {
        Ok(())
    }

    fn on_unload(&self, context: Context) -> Result<()> {
        Ok(())
    }
}
```

After: the `on_load` and `on_unload` shown under "Project files". `new()`, `metadata()`, the six
`PluginMetadata` fields and `register_plugin!(Type)` are written the same way.

4. Fix the rest by following the compiler; the common breaks are:

| Area | 0.2.x | Now (source only) |
|---|---|---|
| Event handler | `fn handle(&self, server: Server, event: E::Data) -> E::Data` | `async fn handle(&self, server: Server, event: EventRef<'_, E>)`; read with `event.get()`, change with `event.update(...)` or `event.set(...)`; nothing is returned |
| Event registration | `context.register_event_handler::<E, _>(h, priority, blocking)?` | Same call, but it returns the handler id directly: remove the `?` |
| Event paths | `events::player::...`, `EventData<E>`, `FromIntoEvent` | All events directly in `events`; `EventData` and `FromIntoEvent` are gone |
| Command handler | `fn handle(...)`, `fn suggest(...)` | `async fn` with the same parameters |
| Command registration | `context.register_command(cmd, permission)` | `context.register_command(cmd, permission).await` |
| Scheduler | `context.schedule_delayed_task(ticks, \|server\| { ... })` through `SchedulerExt` | Free functions `scheduler::schedule_delayed_task(ticks, \|server\| async move { ... })`; `SchedulerExt` is gone |
| Host calls | Mostly synchronous | Many `Player`, `World`, `Server`, `ItemStack` and `Inventory` methods are `async`: add `.await` |
| IPC types | `wit::PluginId`, `wit::IpcMessage` | `PluginId`, `IpcMessage` at the crate root; `handle_ipc_message` is `async` |

## Checklist

1. `.cargo/config.toml` and `Cargo.lock` were copied along with the template.
2. The package name is not `minecraft` or `pumpkin` and has no `:` in it.
3. `crate-type = ["cdylib"]` and `register_plugin!` are still there.
4. The `.wasm` comes from `target/wasm32-wasip3/release/` and lies directly in `plugins/`, once.
5. The log has `Loaded <name>` and `plugins` lists the plugin. The exit code was not used as proof.
6. Permissions the plugin asks for are in `allowed_permissions` when the server has no console.

## Verification status

| Behaviour | Status |
|---|---|
| Template compiles, loads, logs its line and is listed by `plugins` | compiled and run on the server |
| Refused: a file that is not WebAssembly, a build for the old API, an `on_load` that returns an error, a permission that is not approved or is written with colons | run on the server |
| A pre-approved permission lets the plugin load | run on the server |
| The other messages under "Load failures" | seen on the server while writing the table, not repeated by a check |
| The table of changes since 0.2.x, apart from the lifecycle | source only |
| Bedrock: a player joins and chats on a server with the plugin | played by a headless Bedrock client |

## Not covered

- Plugin tests inside the server: the GameTest registration and simulated players of the API return `not implemented` in this release. Verify a plugin by loading it and reading the log.
- The helper crate `pumpkin-plugin-utils` (licensing and update checks for marketplace plugins) is not needed for a plugin and is not verified here.

See `examples.md` for a worked new project and a worked load failure.
