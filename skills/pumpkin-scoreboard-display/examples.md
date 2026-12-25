# Pumpkin Scoreboard and Display: Examples

## Example 1: "The boss bar flashes and is gone"

Cause: the handle is a local variable. When the handler returns it is dropped, and dropping it
removes the bar from every player.

```rust,bad
let bar = BossBar::new(TextComponent::text("Event"), BossBarColor::Red, BossBarDivision::NoDivision);
bar.add_player(player).await;
Ok(1) // `bar` is dropped here
```

Fix: keep it for as long as it should be visible.

```rust
static RUNNING: Mutex<Option<Arc<BossBar>>> = Mutex::new(None);
```

```rust
        // Store the handle before the first await: a second start then finds it.
        swap(Some(Arc::clone(&bar)));
```

A `thread_local!` does not do: its content is gone in the next handler call.

## Example 2: "After a restart the sidebar is empty"

Cause: the server does not keep the scoreboard across a restart, and the plugin created the
objective from a command or kept the scores only on the scoreboard.

Fix: create the objective in `on_load`, and treat the scoreboard as a display.

```rust
        // The scoreboard is empty after every server start: build it again here.
        coins::prepare(&context.get_server())?;
```

Write each player's value back when they join:

```rust
        match coins::restore(&server, player).await {
            Ok(coins) => tracing::info!("{name} joined with {coins} coin(s)"),
            Err(error) => tracing::error!("the coins of {name} were not restored: {error}"),
        }
```

## Example 3: A countdown on the boss bar

Request: "Show the time left of a 60 second round as a shrinking bar."

- Start the bar as the template does and keep the `Arc<BossBar>` in the `static`.
- A repeating task once a second takes a copy of the handle (`running()`), computes
  `left as f32 / total as f32` and calls `set_health` with it; `set_title` can carry the seconds.
- When the time is up the task ends the bar the way `Stop` does and cancels itself.
- Nothing else has to be sent: clients that have the bar get the changes.

`set_health` after `add_player` reaches the client (run: 0.5, then 0.25). The repeating task
itself is not part of this template.

## Example 4: Lines of text on the sidebar

Request: "Show the server name, the player count and the next event on the sidebar."

A sidebar shows one objective; each score holder is a line, sorted by score, highest first.

- Create one objective for the panel and use the line texts as holders with descending scores
  (`update_score("Players: 12", "panel", 2, None)`).
- To change a line, `remove_score` the old text and add the new one with the same score.
- The number on the right can be hidden with the number format `Some(NumberFormat::Blank)` in
  `add_objective` (not run).

The same panel for everyone needs nothing per player. A different text per player needs
per-player scoreboards, which are not covered here (not run).
