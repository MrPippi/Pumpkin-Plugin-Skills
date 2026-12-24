# Pumpkin Scheduler: Examples

## Example 1: An announcement every five minutes

Request: "Broadcast a reminder every five minutes while the server runs."

A task that is meant to run for the whole life of the plugin is the one case without a
`cancel_task`. Schedule it once in `on_load`, after the registrations, with the period in ticks
(5 minutes x 60 seconds x 20 ticks = 6000). Send the text the way the countdown does:

```rust
fn announce(server: &Server, message: &str) {
    tracing::info!("countdown: {message}");
    for player in server.get_all_players() {
        player.send_system_message(TextComponent::text(message), false);
    }
}
```

Do not schedule it from a command or an event handler: every call adds another task, and two tasks
announce twice.

## Example 2: "After I restart the countdown it runs twice as fast"

Cause: the first countdown reached its end without cancelling its repeating task. The task kept
firing with nothing to do. The second start scheduled another task, and now both of them take a
step every second.

```rust,bad
Step::Finished(_task) => {
    announce(&server, "Go!"); // the repeating task is still scheduled
}
```

Fix: cancel with the id that was stored when the task was scheduled.

```rust
        Step::Finished(task) => {
            // A repeating task runs until it is cancelled, also from inside itself.
            scheduler::cancel_task(task);
            announce(&server, "Go!");
        }
```

## Example 3: A cooldown that expires

Request: "After `/kit`, the player must wait 60 seconds."

Do not schedule a task per player to clear the cooldown. Store when the kit was taken and compare on
the next use; nothing has to run in between. A task is only needed when something must happen at the
end without the player doing anything, such as telling them the kit is ready. In that case use a
delayed task that captures the name:

```rust
        // Keep the name, not the player: by the time the task runs the player may be gone.
        let name = join.player.get_name();
        scheduler::schedule_delayed_task(TIP_DELAY_TICKS, move |server| async move {
            match server.get_player_by_name(&name) {
                Some(player) => {
                    player.send_system_message(TextComponent::text("Tip: /countdown start 10"), false);
                    tracing::info!("tip sent to {name}");
                }
                None => tracing::info!("{name} left before the tip"),
            }
        });
```

## Example 4: Stop a task when its owner leaves

Request: "Stop a player's personal timer when they disconnect."

Keep the task id in a map keyed by player, and cancel in a `PlayerLeaveEvent` handler with the same
two steps as the stop command: take the record, then cancel.

```rust
        // Take the record first: a run that is already on its way then finds nothing to do.
        let Some(countdown) = running().take() else {
            return Err(failed("No countdown is running."));
        };
        scheduler::cancel_task(countdown.task);
```

Without this the task keeps running for a player who is gone, and a player who rejoins gets a second
one.
