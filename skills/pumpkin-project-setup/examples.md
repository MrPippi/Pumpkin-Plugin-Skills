# Pumpkin Project Setup: Examples

## Example 1: A new plugin named `welcome-sign`

Request: "Start a Pumpkin plugin called welcome-sign, author Alex, it will greet players later."

1. Copy `assets/template/` to `welcome-sign/`, hidden `.cargo/` folder and `Cargo.lock` included.
2. Edit only `Cargo.toml`:

```toml
[package]
name = "welcome-sign"
version = "0.1.0"
edition = "2024"
rust-version = "1.97"
authors = ["Alex"]
description = "Greets players when they join."
publish = false
```

   `[lib]` and `[dependencies]` stay as they are in the template. `Cargo.lock` still names the old
   package, so the first `cargo build` rewrites that one entry; build without `--locked` once.

3. `src/lib.rs` needs no change: the metadata comes from `Cargo.toml`.

```rust
            name: env!("CARGO_PKG_NAME").into(),
            version: env!("CARGO_PKG_VERSION").into(),
```

4. Build and install:

```sh
rustup target add wasm32-wasip3
cargo build --release
cp target/wasm32-wasip3/release/welcome_sign.wasm /path/to/server/plugins/
```

   The file is `welcome_sign.wasm` (underscore), the plugin is `welcome-sign` (hyphen).

5. Start the server and confirm, in the log and with the `plugins` console command:

```text
WARN Plugin './plugins/welcome_sign.wasm' is unsigned. Unsigned plugins may come from untrusted sources.
INFO welcome-sign 0.1.0 loaded plugin.target=welcome_sign ...
INFO Loaded welcome-sign (0.1.0)
INFO Server is now running. Connect using port: Java Edition: ...
Plugins (1):  welcome-sign
```

   The unsigned warning is expected for a self-built plugin.

## Example 2: "The server starts fine but my plugin does nothing"

Report: the server starts, exits with code 0 when stopped, and nothing the plugin registers works.

1. Do not trust the clean start. Search the log (colour codes removed) for `Failed to load plugin`:

```text
ERROR Failed to load plugin from "./plugins/old_plugin.wasm": Wasm plugin initialization error: Plugin is built against an unsupported version of the API: 0.1.0
```

2. `plugins` in the console confirms it: `No plugins are loaded on the server.`
3. The message names the cause: the file was built with an API release this server does not accept.
   `Cargo.toml` of that project has an open or old requirement:

```toml
[dependencies]
pumpkin-plugin-api = "0.2" # <!-- not-current -->
```

4. Fix: pin the supported version, switch the target, make the lifecycle callbacks `async`.

```toml
[dependencies]
pumpkin-plugin-api = "=0.3.0"
tracing = { version = "0.1.44", default-features = false, features = ["std"] }
```

   The old synchronous callback no longer matches the trait:

```rust,bad
    fn on_load(&self, context: Context) -> Result<()> {
        Ok(())
    }
```

   The current form:

```rust
    async fn on_load(&self, _context: Context) -> Result<()> {
        tracing::info!("{} {} loaded", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        Ok(())
    }
```

5. Rebuild, replace the file in `plugins/` (delete the old one if the file name changed, or the server
   skips one of two files that declare the same name), restart, and confirm as in Example 1.

## Example 3: A plugin that needs its data folder, on a server without a console

Request: "My plugin must write a file; the server runs as a service."

1. Declare the permission in the metadata instead of an empty list, for example
   `permissions: vec!["fs.write.data".into()]` (`fs.write.data` includes reading).
2. A server with a terminal asks the operator once. A service, container or CI job has no terminal:
   the server logs the two warnings below and skips the plugin, again with a normal start and exit
   code 0.

```text
WARN No interactive console to confirm permissions for plugin "my-plugin"; pre-approve them with `allowed_permissions` in `[plugins.overrides."my-plugin"]`
WARN Permission denied for plugin "my-plugin", skipping loading.
```

3. Pre-approve it in `pumpkin.toml`, under the plugin's name:

```toml
[plugins.overrides.my-plugin]
allowed_permissions = ["fs.write.data"]
```

4. Use dots. `fs:write:data` is not a permission name; the server compares names literally and
   ignores it.

Each step of this example is run on a real server by the checks of this skill: denied without the
entry, loaded with it, and still denied with the colon spelling.
