---
name: pumpkin-scoreboard-display
description: "在 Pumpkin（Rust 寫的 Minecraft 伺服器）插件裡把資訊顯示在玩家畫面上：側邊欄計分板、標題與副標題、動作列、Tab 列表頁首頁尾、Boss 條，並讓分數在伺服器重啟後還在。Use when a Pumpkin plugin shows a sidebar scoreboard, a title, an action bar message, a tab list header or a boss bar, when scores are gone after a restart, a boss bar vanishes right after it was shown, or a player who joined later does not see it. Uses Scoreboard, BossBar and the Player display methods of pumpkin-plugin-api. Not for Paper/Spigot/Bukkit (ScoreboardManager, BossBar of Bukkit, Adventure) and not for chat messages."
---

# Pumpkin Scoreboard and Display

## Purpose

Put information on a player's screen and keep it there. Two things here work until the first
restart or the first rejoin: the scoreboard is empty after every server start, and a boss bar
exists only as long as the plugin holds its handle and only for the players it was given. The
project in `assets/template/` shows a coin score on the sidebar that survives restarts, greets
with a title, confirms on the action bar, and runs an event boss bar that later joiners also see.
It is compiled, loaded into the pinned server release, and played by a test client that prints
what the server put on its screen.

## Triggers

- 計分板、側邊欄、顯示分數 / scoreboard, sidebar, show a score
- 標題、副標題、動作列訊息 / title, subtitle, action bar message
- Boss 條、進度條、活動提示 / boss bar, progress bar, event banner
- Tab 列表頁首頁尾 / tab list header and footer
- 重啟後分數不見、Boss 條一閃就消失 / scores gone after restart, boss bar disappears at once
- `get_scoreboard`, `add_objective`, `set_display_slot`, `show_title`, `show_actionbar`, `BossBar`

## When not to use

- A line in chat: that is `send_system_message(text, false)`.
- Text floating in the world: that is a text display entity.
- Paper, Spigot or Bukkit: `ScoreboardManager`, Bukkit's `BossBar` and Adventure do not exist here.

## Versions

| Item | Value |
|---|---|
| Server | Pumpkin 0.3.0 (release `0.3.0+26.4-26.70`) |
| API crate | `pumpkin-plugin-api = "=0.3.0"` (MIT OR Apache-2.0) |
| Compilation target | `wasm32-wasip3` |
| Toolchain | Rust 1.97 or newer, stable channel |

## Inputs

| Input | Required | Notes |
|---|---|---|
| What to show | yes | Which values or texts, where (sidebar, title, action bar, boss bar, tab list), to whom |
| Lifetime | no | Whether a value must survive a restart, and when a bar ends |

## Where to show what

| Place | Call | Stays |
|---|---|---|
| Sidebar, tab list numbers, below the name | `Scoreboard` objective in a display slot | until removed or the server stops |
| Middle of the screen | `show_title`, `show_subtitle`, after `send_title_animation(in, stay, out)` in ticks | for the given times |
| Above the hotbar | `show_actionbar(text)` | a few seconds |
| Top of the screen with a progress value | `BossBar` | while the plugin holds the handle |
| Tab list | `set_tab_list_header_footer(header, footer)`, `set_tab_list_name(Some(name))` | until the player leaves |

## What the server does

| Fact | Consequence | Checked |
|---|---|---|
| The scoreboard is empty after every server start: no objectives, no scores | Create objectives in `on_load`; keep values that matter somewhere else and write them back | run |
| The scoreboard of a world is shared with the vanilla `scoreboard` command | Names can collide with objectives an operator made; pick a clear name | run |
| `add_objective` for an existing name logs a warning and keeps the old objective | Check `has_objective` first | run |
| `add_score` and `update_score` on a missing objective log a warning and store nothing; `add_score` still returns the amount | Read the score back with `get_score`, which is `None` then | run |
| A Java client that joins is sent the existing objectives, display slots, scores and teams with their members | No per-player setup is needed for a shared sidebar or team (not so for Bedrock, next row) | run (client view) |
| A Bedrock client that joins is **not** sent the display slot of an objective made earlier, so it has no sidebar, also on a rejoin and after a restart. It is sent what changes while it is online: `add_objective` (it arrives as a sidebar, even before `set_display_slot`), `set_display_slot`, `update_score` | For Bedrock players, call `set_display_slot` again in the join handler and write their score after it. Lines of other holders are not sent again until their score changes | run (headless Bedrock client) |
| Tab list header, footer and list name are not sent again after a rejoin or a restart | Set them in the join handler | run (client view); setting them from the join handler is not run |
| Teams (`create_team`, `add_player_to_team`) stay over a rejoin and are gone after a restart | Create them in `on_load` and add players when they join | run (client view); doing so from those handlers is not run |
| `update_team` empties the member list on the server, and the client is not told until it joins again | Read `get_team_players` before the update and add each one again after it | run (server and client view); adding one player again restored it |
| A boss bar is removed from every player when its handle is dropped | A bar created in a handler and not stored is gone when the handler returns. Keep the handle in a `static` | run (client view) |
| `thread_local!` storage is empty again in the next handler call | Use `static` with a `Mutex`, not `thread_local!` with `RefCell` | run |
| `BossBar::add_player` only reaches players it is called for, and does nothing for a player who is already on its list; leaving does not take a player off the list | For a joiner: `remove_player`, then `add_player` | run (client view) |
| `add_player` and `remove_player` consume the `Player` handle | Look the player up again for each call | compiled |
| Boss bar methods are `async`; `Scoreboard` and title methods are not | Never hold a lock across a boss bar call: store an `Arc<BossBar>`, clone it out, release, await | compiled and run |
| Score holders are plain strings, longer than 16 characters are accepted | A sidebar line does not have to be a player name | run |
| `send_title_animation` sets the times for titles shown after it | Call it before `show_title` | run (order of packets) |

## A score that survives restarts

The scoreboard shows the value; the value itself is saved on the player.

```rust
/// Creates the objective and puts it on the sidebar. Called when the plugin loads.
pub fn prepare(server: &Server) -> Result<(), String> {
    let scoreboard = scoreboard(server)?;
    // Adding an objective that exists only logs a warning and keeps the old one.
    if !scoreboard.has_objective(OBJECTIVE) {
        scoreboard.add_objective(OBJECTIVE, TextComponent::text(OBJECTIVE_TITLE), RenderType::Integer, None);
    }
    scoreboard.set_display_slot(DisplaySlot::Sidebar, OBJECTIVE);
    Ok(())
}

/// Puts the value saved on the player back on the scoreboard. Called when the player joins.
pub async fn restore(server: &Server, player: &Player) -> Result<i32, String> {
    let coins = player.get_int(NAMESPACE, SAVED).await.unwrap_or(0);
    let scoreboard = scoreboard(server)?;
    // A Bedrock client that joins is not sent the display slot of an existing objective.
    scoreboard.set_display_slot(DisplaySlot::Sidebar, OBJECTIVE);
    scoreboard.update_score(&player.get_name(), OBJECTIVE, coins, None);
    Ok(coins)
}
```

```rust
/// The one scoreboard every command and every player sees.
fn scoreboard(server: &Server) -> Result<Scoreboard, String> {
    let world = server.get_world_by_name(OVERWORLD).ok_or_else(|| format!("there is no world {OVERWORLD}"))?;
    Ok(world.get_scoreboard())
}
```

Changing it: scoreboard first, read back, then save and confirm.

```rust
        // `add_score` on a missing objective changes nothing and still returns the amount:
        // read the score back instead of trusting the result.
        scoreboard.add_score(&player.get_name(), OBJECTIVE, amount);
        let Some(coins) = scoreboard.get_score(&player.get_name(), OBJECTIVE) else {
            return Err(failed("The coins could not be counted; see the server log."));
        };
        player.set_int(NAMESPACE, SAVED, coins).await;
        // Above the hotbar, gone after a few seconds, not in the chat history.
        player.show_actionbar(TextComponent::text(&format!("Coins: {coins}")));
```

`get_int` and `set_int` come from `persistent_data::PersistentDataHolder`. A ranking that includes
offline players needs a file instead: data on a player is only reachable while the player is online.

## A title

```rust
        // Times first: they apply to the title that follows.
        player.send_title_animation(FADE_IN_TICKS, STAY_TICKS, FADE_OUT_TICKS);
        player.show_title(TextComponent::text(&format!("Welcome {name}")));
        player.show_subtitle(TextComponent::text("Earn coins with /coins add"));
```

## A boss bar that stays

```rust
static RUNNING: Mutex<Option<Arc<BossBar>>> = Mutex::new(None);

fn running() -> Option<Arc<BossBar>> {
    RUNNING.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

/// Stores or takes the handle. Never held across an `.await`.
fn swap(bar: Option<Arc<BossBar>>) -> Option<Arc<BossBar>> {
    std::mem::replace(&mut *RUNNING.lock().unwrap_or_else(PoisonError::into_inner), bar)
}
```

```rust
        let bar = Arc::new(BossBar::new(TextComponent::text(title.trim()), BossBarColor::Yellow, BossBarDivision::NoDivision));
        // Store the handle before the first await: a second start then finds it.
        swap(Some(Arc::clone(&bar)));
        bar.set_health(FULL).await;
        for player in server.get_all_players() {
            bar.add_player(player).await;
        }
```

Health is the filled part, from 0.0 to 1.0. Players who join while it runs:

```rust
pub async fn show_to(server: &Server, name: &str) {
    let Some(bar) = running() else { return };
    if let Some(player) = server.get_player_by_name(name) {
        bar.remove_player(player).await;
    }
    if let Some(player) = server.get_player_by_name(name) {
        bar.add_player(player).await;
    }
}
```

Ending it:

```rust
        // Take the handle out first: a player who joins now is no longer added.
        let Some(bar) = swap(None) else {
            return Err(failed("No event is running."));
        };
        bar.remove_all().await;
```

## Checklist

1. Objectives are created in `on_load`, guarded by `has_objective`.
2. Every value that must outlive a restart is saved elsewhere and written back (on join, or on load).
3. A changed score is read back with `get_score` before it is reported.
4. `send_title_animation` comes before `show_title`.
5. A boss bar handle lives in a `static`, as `Arc`, and is taken out to end the bar.
6. No `thread_local!` for state that the next handler call needs.
7. The join handler adds the joiner to running bars, after removing them first.
8. No lock is held across an `.await`.
9. Tab list header, footer and name are set again on every join.
10. After `update_team` the members are added again.
11. If Bedrock players may join, the join handler calls `set_display_slot` again: without it they see no sidebar. `restore` does this.
12. Test with a restart and with a second join; look at it from a client, and from a Bedrock client if those matter.

## Verification status

| Behaviour | Status |
|---|---|
| Template compiles and loads; the console is refused where a player is needed | compiled and run on the server |
| A joining client receives the objective, the sidebar slot and its score | played by the test client, which prints what it was sent |
| Adding coins updates the score and shows the action bar text | played by the test client |
| After a server restart the objective is there again and the player's score is restored | played by the test client |
| The welcome title and subtitle are sent on joining | played by the test client |
| A started bar is sent once, is not removed while the event runs, a second start is refused | played by the test client |
| A player who rejoins is sent the running bar; stopping removes it | played by the test client |
| Scoreboard empty after restart; duplicate and missing objectives; shared with the vanilla command; `thread_local!` not kept | played by the test client, the warnings read from the server log |
| Tab list header, footer and list name are sent, and not again after a rejoin or restart | played by the test client |
| A team: created, joined, updated, left, removed; after a rejoin and a restart | played by the test client |
| The player list and below name slots are sent to the client | played by the test client |
| How any of this looks on a real client (position, colours, timing of fades) | not run: the test client prints packets, it does not render |
| Number formats, sidebar slots per team colour, the list name as other players get it, removing it with `None` | not run |
| Name tags, team settings other than prefix and colour (friendly fire, collision, name tag visibility), per-player scoreboards | not run |
| Bedrock: the score, title, subtitle, action bar and boss bar are sent, the score survives a restart, a rejoining player gets the bar, `/event` is refused without operator rights | played by a headless Bedrock client (join, chat, commands, received screen packets); menu clicks, blocks, movement not run |
| Bedrock: the sidebar is sent on joining and after a restart, because the join handler sets the display slot again; without that call no display slot arrives | played by a headless Bedrock client; whether and how a real Bedrock client draws it was not checked |
| Bedrock: teams, tab list, effects, how anything is drawn | not run |
