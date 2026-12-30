# Pumpkin Plugin Messaging: Examples

## Example 1: "Is there something like Vault, so that all my plugins share one balance?"

No, but one plugin can hold the balance and answer the others. Start from both templates:

- `assets/template/` becomes your economy plugin. Add the names of your plugins to `TRUSTED`.
- In every other plugin copy `bank.rs`, set `PLUGIN` to the name of the economy plugin and declare
  it in `dependencies`.
- The template knows players who are online. For payments to offline players keep the balances in a
  file by UUID, and ask by UUID in the contract.

## Example 2: "My plugin says the bank is missing, but it is installed"

```rust,bad
async fn on_load(&self, _context: Context) -> Result<()> {
    let answer = send_ipc_message("my-bank".to_string(), b"1 balance Pippin".to_vec()).await;
```

Cause: plugins load in no set order. On some starts this plugin is first and the answer is
`Err(())`.

Fix: name the other plugin in `dependencies`. The server then loads it first.

If it still says so, compare the name letter by letter with the `name` in the other plugin's
metadata: `My-Bank` is not `my-bank`, and the file name does not count.

## Example 3: "Players see a wall of text with wasm in it"

Cause: the text of `Ok(Err(text))` is shown to the player. When the other plugin has crashed, it is
the backtrace.

```rust,bad
Ok(Err(reason)) => sender.send_message(TextComponent::text(&reason)),
```

Fix: write it to the log and tell the player that the feature is not available, as `ask` in the
shop template does. The crashed plugin does not recover by itself: look for the first `panicked at`
in the log.

## Example 4: Telling other plugins that something happened

Request: "When a player buys something, my statistics plugin should know."

There is no broadcast and no custom event. The plugin where it happens sends one message to each
plugin it knows:

- Keep the list of receivers in one place, and ignore `Err(())` for those that are not installed.
- Send from a task with `scheduler::schedule_delayed_task(1, ...)` when the player should not wait
  for the answer.
- Better for many receivers: let them register with a message of their own (`1 subscribe`), and
  keep the `sender` of that message. The list is empty again after a restart, so they have to
  subscribe in every `on_load`.
