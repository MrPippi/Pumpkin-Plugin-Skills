---
name: pumpkin-data-storage
description: "在 Pumpkin（Rust 寫的 Minecraft 伺服器）插件裡保存資料，讓它在伺服器重啟後還在：讀寫插件資料夾的檔案、宣告檔案權限、把每位玩家的資料存在玩家身上。Use when a Pumpkin plugin must keep data across restarts (settings, balances, homes, statistics, a config file), when saved data is gone after a restart, when every file call fails with \"No such file or directory\", or when the plugin stops loading after it asked for a file permission. Covers the data folder, the fs.write.data permission and its approval, safe file replacement, and persistent data on players with PersistentDataHolder of pumpkin-plugin-api. Not for Paper/Spigot/Bukkit (getDataFolder, YamlConfiguration, PersistentDataContainer) and not for databases."
---

# Pumpkin Data Storage

## Purpose

Keep data across a server restart. A plugin runs in a sandbox: it has no file system until it
declares a permission, the server owner has to approve that permission, and one of the built-in
places to put data loses it on restart. The project in `assets/template/` keeps a message of the
day in a file and a visit count on each player. It is compiled, loaded into the pinned server
release, and checked by writing, restarting the server and reading again.

## Triggers

- 保存資料、存檔、重啟後資料還在 / save data, persist, keep data across restarts
- 設定檔、讀寫檔案、資料夾 / config file, read and write files, data folder
- 玩家資料、每位玩家的數值 / player data, per-player values
- 重啟後資料不見、找不到檔案 / data gone after restart, `No such file or directory`
- `fs.write.data`, `get_data_folder`, `PersistentDataHolder`, `set_int`, `allowed_permissions`

## When not to use

- Data that may be lost on restart (a cooldown, a running game): keep it in a `static`.
- Scores that vanilla commands should see: that is the scoreboard.
- Paper, Spigot or Bukkit: `getDataFolder()`, `YamlConfiguration` and `PersistentDataContainer`
  do not exist here.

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
| Data | yes | What is stored, and whether it belongs to the plugin as a whole or to one player |
| Server setup | no | Whether the server has an interactive console (decides how the permission is approved) |

## Where to put what

| Data | Put it | Survives a restart |
|---|---|---|
| Of the whole plugin: settings, tables, anything about offline players | A file in the data folder | yes (run) |
| Of one online player: counters, flags, small values | On the player, with `PersistentDataHolder` | yes (run) |
| Of a world | A file in the data folder. Not `World` custom data | `World` custom data: **no** (run) |
| Of an item, a block entity, a chunk, another entity | `PersistentDataHolder` is implemented for them | not run |

## What the server does

| Fact | Consequence | Checked |
|---|---|---|
| A plugin has no files until `metadata().permissions` lists `fs.read.data` or `fs.write.data` | Without it every file call fails with `NotFound` ("No such file or directory"), reads and writes alike. A plugin that treats `NotFound` as "first start" then starts empty every time and never says why | run |
| `fs.write.data` includes reading; `fs.read.data` alone makes writes fail with `PermissionDenied` | Declare `fs.write.data` once, not both | run |
| A plugin with permissions needs the server owner's approval | On a server without an interactive console the plugin is not loaded at all: `Permission denied for plugin "<name>", skipping loading.` (a `WARN`). Tell the owner what to put in `pumpkin.toml`, below | run |
| The plugin sees its folder as `data`; on the host it is `plugins/data/<plugin name>/` | Use relative paths under `data/`. `context.get_data_folder()` returns `data` | run |
| The host creates the folder before `on_load` | No `create_dir_all` for the folder itself; subfolders need it | run |
| Nothing outside the folder can be reached | A path that climbs out of `data` with `..` fails with `PermissionDenied`, a path that does not start in `data` with `NotFound` | run |
| `std::fs` works: read, write, rename, create and list folders, remove | No async file API is needed. Calls block the server while they run: keep files small, read once at load | run |
| `fs::rename` replaces an existing file | Write a temporary file, then rename it over the real one | run |
| Values set on a `Player` are stored with the player's own data | They are there when the player joins again, also after a restart | run |
| A typed getter returns `None` for a missing value and for a value of another type | `get_int` on a value written with `set_long` is `None`, not an error | crate source |
| `World` custom data is written on save but not read back by this release | It is `None` again after every restart. Do not use it | run |
| A player's data can only be reached while the player is online | Anything shown about offline players (a ranking, a balance lookup) belongs in a file | API shape |

## Declaring and approving the permission

```rust
            // Without this the data folder does not exist for the plugin: every file call
            // answers "No such file or directory". Writing includes reading.
            permissions: vec![permissions::FS_WRITE_DATA.into()],
```

The server owner approves it in one of three ways:

1. Answering `y` at the prompt on the console, when the server runs in a terminal. The answer is
   remembered for that exact plugin file; a new build asks again (source only).
2. Pre-approving it in `pumpkin.toml`. Names use dots and are compared literally:

   ```toml
   [plugins.overrides.my-storage]
   allowed_permissions = ["fs.write.data"]
   ```

3. Approving everything for every plugin, which gives up the protection:

   ```toml
   [plugins]
   ask_permission_confirmation = false
   ```

A server started by a service, a container or a script has no console to ask on, so only 2 and 3
work there. Put the `pumpkin.toml` lines into the plugin's installation notes.

## Files

```rust
const DATA_DIR: &str = "data";
const TEMP_SUFFIX: &str = ".tmp";

fn path_of(file: &str) -> PathBuf {
    [DATA_DIR, file].iter().collect()
}
```

"The folder is not there" and "the file was never written" are the same error. Check the folder
once, when the plugin loads, so that a missing permission is reported instead of hidden:

```rust
pub fn check_folder() -> io::Result<()> {
    fs::read_dir(DATA_DIR).map(|_| ()).map_err(|error| {
        io::Error::new(error.kind(), format!("the data folder is not available ({error}); the plugin has to declare fs.write.data"))
    })
}
```

Only a missing file means "nothing stored yet"; any other error is passed on:

```rust
pub fn read(file: &str) -> io::Result<Option<String>> {
    match fs::read_to_string(path_of(file)) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}
```

```rust
/// Replaces a file in one step: a crash while writing leaves the old content, not half a file.
pub fn write(file: &str, text: &str) -> io::Result<()> {
    let target = path_of(file);
    let temp = path_of(&format!("{file}{TEMP_SUFFIX}"));
    fs::write(&temp, text)?;
    fs::rename(&temp, &target)
}
```

## Load once, save on change

Read the file in `on_load` and fail the load when that goes wrong. A plugin that keeps running
with empty data overwrites the real file at the next change.

```rust
        // Fail the load instead of running without storage: an unreadable file must not be
        // mistaken for an empty one and overwritten later.
        motd::load()?;
```

```rust
pub fn load() -> Result<(), String> {
    store::check_folder().map_err(|error| error.to_string())?;
    let saved = store::read(FILE).map_err(|error| format!("cannot read {FILE}: {error}"))?;
    *current() = saved.map(|text| text.trim().to_string()).filter(|text| !text.is_empty());
    Ok(())
}
```

Handlers read the copy in memory. A change is written before memory is updated, and a failed write
is told to the sender and logged:

```rust
        // File first: memory must never be ahead of what a restart would bring back.
        if let Err(error) = store::write(FILE, &text) {
            tracing::error!("cannot write {FILE}: {error}");
            return Err(failed("The message could not be saved; see the server log."));
        }
        *current() = Some(text);
```

Do not wait for `on_unload` to save: a crash or a killed process never reaches it.

## Data on a player

```rust
// Namespace and key of the value. The namespace keeps plugins apart; use the plugin name.
const NAMESPACE: &str = env!("CARGO_PKG_NAME");
const VISITS: &str = "visits";
```

```rust
        // `None`: never set, or set with another type.
        let visits = player.get_int(NAMESPACE, VISITS).await.unwrap_or(0).saturating_add(1);
        player.set_int(NAMESPACE, VISITS, visits).await;
```

The trait `persistent_data::PersistentDataHolder` has to be in scope. It has typed pairs for
`string`, `int`, `long`, `short`, `byte`, `bool`, `float`, `double` and the three array types,
plus `has_custom_data` and `remove_custom_data`. No permission is needed for it. The server saves
the value with the player; there is nothing to flush.

## Checklist

1. `permissions` lists `fs.write.data` if the plugin touches a file.
2. The installation notes say what to add to `pumpkin.toml`.
3. `on_load` checks the folder and returns an error when stored data cannot be read.
4. Only `NotFound` on a file, after the folder check, means "nothing stored yet".
5. Every write goes to a temporary file that is renamed over the real one.
6. A change is saved when it happens, and the caller is told when saving failed.
7. No lock is held across an `.await`.
8. Nothing is stored in `World` custom data.
9. Write, restart the server, read: that is the test.

## Verification status

| Behaviour | Status |
|---|---|
| Template compiles and loads with the permission pre-approved | compiled and run on the server |
| A text set from the console is shown after a server restart | run on the server (restart in the same folder) |
| A visit count on a player grows on rejoin and after a server restart | played by the test client, read from the server log |
| Without a declared permission the data folder is not there | run (a test plugin that fails to load with the error kinds) |
| Read-only permission, paths outside the folder, rename over an existing file | run once by hand, not part of the repeated checks |
| `World` custom data is gone after a restart | run once by hand with `save_all`; the file is written and not read back |
| The interactive console prompt and its remembered answer | not run (the test server has no console); source only |
| Custom data on items, block entities, chunks and other entities | not run |
| A crash in the middle of a write | not run |
| Large files, many writes a second | not run |
| Bedrock: the message of the day is set, and read again after a server restart; the visit count grows (server log) | played by a headless Bedrock client (join, chat, commands, received screen packets); menu clicks, blocks, movement not run |
