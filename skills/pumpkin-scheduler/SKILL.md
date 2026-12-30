---
name: pumpkin-scheduler
description: "在 Pumpkin（Rust 寫的 Minecraft 伺服器）插件裡排程任務：延遲執行一次、定期重複執行、取消任務、任務自行結束，避免重複啟動與殘留的任務。Use when a Pumpkin plugin must do something later or repeatedly (countdown, periodic announcement, delayed message after join, cooldown expiry), when a repeating task never stops, runs twice as fast after a restart, or acts on a player who already left. Uses schedule_delayed_task, schedule_repeating_task and cancel_task of pumpkin-plugin-api. Not for Paper/Spigot/Bukkit schedulers and not for threads or sleeping."
---

# Pumpkin Scheduler

## Purpose

Run code later or on a period without the three usual leaks: a repeating task that is never
cancelled, a second task started next to the first, and a task that still holds a player who left.
The project in `assets/template/` is a chat countdown that can be started, stopped and ends by
itself, plus a tip sent two seconds after a player joined. It is compiled, loaded into the pinned
server release, and played by a test client that starts, stops and restarts the countdown.

## Triggers

- 排程任務、延遲執行、稍後執行 / schedule a task, run later, delayed task
- 重複任務、定時公告、每隔幾秒 / repeating task, periodic announcement, every few seconds
- 倒數計時、冷卻時間到期 / countdown, cooldown expiry
- 任務停不下來、倒數變兩倍快 / task never stops, countdown runs twice as fast
- `schedule_delayed_task`, `schedule_repeating_task`, `cancel_task`, ticks

## When not to use

- Reacting to something that happens (a click, a chat line, a block break): that is an event
  handler; no timer is needed.
- Waiting inside a handler: there is no sleep. Schedule the rest of the work as a delayed task.
- Paper, Spigot or Bukkit: `BukkitRunnable` and `runTaskTimer` do not exist here.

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
| Tasks | yes | What runs, after how many ticks, how often, and what ends it |

## What the server does

| Fact | Consequence | Checked |
|---|---|---|
| Time is counted in server ticks, 20 a second | A period of 20 gave one run a second on an idle server. A lagging server stretches it; do not use ticks as a clock | run (idle server) |
| `schedule_repeating_task(delay, period, f)` runs until `cancel_task` is called | Nothing ends it for you, not even from inside: the task must cancel itself with its own id | run |
| A finished countdown that was not cancelled keeps firing | Its runs find nothing to do, so nothing shows, until the next start: then two tasks drive one countdown and it runs twice as fast | run (mutation test) |
| Scheduling returns the task id synchronously | Store it in the same step as scheduling, with no `.await` in between, so that the first run finds it | run |
| `cancel_task` stops future runs only | A run that already started still finishes. Remove the shared record first so that such a run finds nothing to do | crate documentation |
| Runs of a repeating task can overlap | When a run is suspended at an `.await` for longer than the period, the next run starts. Read and change shared state in one step under a lock | crate documentation |
| A delay of 0 runs on the next tick | Not inside the call that scheduled it | run |
| The closure of a delayed task is consumed, that of a repeating task is called again and again | A delayed task may move captured values out; a repeating task must clone or use a `static` | compiled |
| The task receives a fresh `Server`, nothing else | Capture names or ids, not players: look the player up when the task runs and handle "gone" | run (player present), not run (player gone) |
| `server.get_all_players()` and `server.get_player_by_name(&str)` are synchronous | No `.await`; `get_player_by_name` takes `&str` | compiled and run |
| Tasks of a plugin are dropped when the plugin is unloaded | Source only; a plugin that registered commands is not fully unloaded before restart anyway | source only |

## A repeating task that ends by itself

One record says whether the task runs, and holds its id:

```rust
struct Countdown {
    task: u32,
    left: u32,
}

/// The one countdown that may run. Never held across an `.await`.
static RUNNING: Mutex<Option<Countdown>> = Mutex::new(None);
```

Starting refuses a second task, then schedules and stores the id in one step:

```rust
            let mut running = running();
            if running.is_some() {
                return Err(failed("A countdown is already running."));
            }
            // Scheduling and storing the id are one step without an `.await` in between, so the
            // first run cannot happen before the id is stored.
            let task = scheduler::schedule_repeating_task(0, TICKS_PER_SECOND, |server| async move { run(server).await });
            *running = Some(Countdown { task, left });
```

Each run first decides what to do while holding the lock, then acts:

```rust
fn next_step() -> Step {
    let mut running = running();
    match running.as_mut() {
        // Cancelled after this run was already started.
        None => Step::Stopped,
        Some(countdown) if countdown.left == 0 => {
            let task = countdown.task;
            *running = None;
            Step::Finished(task)
        }
        Some(countdown) => {
            let left = countdown.left;
            countdown.left -= 1;
            Step::Number(left)
        }
    }
}
```

```rust
async fn run(server: Server) {
    // Shared state is read and changed in one step, under the lock, before anything else: two
    // runs of a repeating task can overlap when one of them is suspended at an `.await`.
    match next_step() {
        Step::Number(left) => announce(&server, &left.to_string()),
        Step::Finished(task) => {
            // A repeating task runs until it is cancelled, also from inside itself.
            scheduler::cancel_task(task);
            announce(&server, "Go!");
        }
        Step::Stopped => {}
    }
}
```

Leaving out `cancel_task` in `Finished` is the bug that shows up only on the second start.

## Stopping from outside

```rust
impl CommandHandler for Stop {
    async fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        // Take the record first: a run that is already on its way then finds nothing to do.
        let Some(countdown) = running().take() else {
            return Err(failed("No countdown is running."));
        };
        scheduler::cancel_task(countdown.task);
        sender.send_message(TextComponent::text("Countdown stopped."));
        Ok(1)
    }
}
```

## A delayed task

```rust
impl EventHandler<PlayerJoinEvent> for TipAfterJoin {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerJoinEvent>) {
        let Ok(join) = event.get() else { return };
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
    }
}
```

## Checklist

1. Every `schedule_repeating_task` has a `cancel_task` on every path that ends it: finished,
   stopped by a command, no longer needed.
2. The task id is stored in the same lock scope that scheduled it.
3. "Is it already running?" is checked before scheduling.
4. Stopping removes the record before or together with cancelling.
5. A run reads and updates shared state once, under the lock, before any `.await`.
6. Tasks capture names or ids and look players up again.
7. Durations shown to players are computed from the number of runs, and described as approximate
   if the server may lag.
8. Start it, let it finish, start it again and compare the speed.

## Verification status

| Behaviour | Status |
|---|---|
| Template compiles and loads | compiled and run on the server |
| A countdown prints one number a second and ends with `Go!` | played by the test client (idle server) |
| A second start while one runs is refused | played by the test client |
| Stop ends it at once, nothing is printed afterwards, a new countdown can start | played by the test client |
| A countdown started after another one finished runs at normal speed | played by the test client; fails when the self-cancel is removed |
| The tip arrives about two seconds after joining | played by the test client, read from the server log |
| The player left before the delayed task ran | not run |
| Overlapping runs of a slow task | not run |
| Tasks after the plugin is unloaded or reloaded | not run |
| Timing on a lagging server | not run |
| Bedrock: a countdown prints its numbers and `Go!`; stopping when none runs is refused | played by a headless Bedrock client (join, chat, commands, received screen packets); menu clicks, blocks, movement not run |
