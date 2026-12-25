# Pumpkin Data Storage: Examples

## Example 1: "My data is gone after every restart, and there is no error"

Cause: the plugin does not declare a file permission. Its data folder is then not there, every
read fails with `NotFound`, and the code takes that for a first start:

```rust,bad
let saved = std::fs::read_to_string("data/balances.txt").unwrap_or_default(); // always empty
let _ = std::fs::write("data/balances.txt", text); // always fails, error dropped
```

Fix: declare the permission.

```rust
            permissions: vec![permissions::FS_WRITE_DATA.into()],
```

Check the folder when the plugin loads, so that the next missing permission is an error in the log
and not an empty table:

```rust
    store::check_folder().map_err(|error| error.to_string())?;
```

And stop dropping write errors: return them to whoever caused the change.

Then tell the server owner to approve the permission (Example 2), or the plugin will not load.

## Example 2: "After I added the permission the plugin is no longer listed"

The log has two `WARN` lines and no error:

```text
No interactive console to confirm permissions for plugin "my-storage"; pre-approve them with `allowed_permissions` in `[plugins.overrides."my-storage"]`
Permission denied for plugin "my-storage", skipping loading.
```

The server could not ask anyone. Add to `pumpkin.toml` in the server folder and restart:

```toml
[plugins.overrides.my-storage]
allowed_permissions = ["fs.write.data"]
```

After that the log shows `Plugin "my-storage" uses the following permissions: ["fs.write.data"]`.
The name in the table header is the plugin name from `metadata()`, not the file name.

## Example 3: A balance per player and a `/baltop` ranking

Request: "Players have coins. `/balance` shows your own, `/baltop` the ten richest."

The ranking must include players who are offline, and data on a player can only be read while
that player is online. So the balances go into one file of the plugin, not onto the players:

- Keep a `BTreeMap<String, i64>` in a `static Mutex`, keyed by the player's UUID as text (names
  change), and load it in `on_load` the way the template loads its text.
- Use one line per player, `uuid<TAB>coins`, and skip nothing silently: a line that does not parse
  fails the load with its line number.
- Build the text while holding the lock, release the lock, then save the whole table after each
  change with the template's `write`:

```rust
pub fn write(file: &str, text: &str) -> io::Result<()> {
    let target = path_of(file);
    let temp = path_of(&format!("{file}{TEMP_SUFFIX}"));
    fs::write(&temp, text)?;
    fs::rename(&temp, &target)
}
```

Data on the player is the better place only for values nobody else has to see while the player is
away, like the visit count of the template.

## Example 4: A settings file the owner can edit

Request: "Read the welcome text and the cooldown from a config file."

- On load, read `data/config.txt`. When it is missing (`Ok(None)`), write the defaults with `write`
  so that the owner finds a file to edit at `plugins/data/<plugin name>/config.txt`.
- Parse strictly and fail the load on a bad value, naming the key and the line.
- The file is read once. A change needs a restart, or a reload subcommand that runs the same
  loading function and keeps the old settings when the new file is rejected.

A format crate such as `serde` with `toml` compiles for this target like any other pure Rust
crate (not run here); plain `key=value` lines need no dependency.
