---
name: pumpkin-scoreboard-display
description: "在 Pumpkin（Rust 寫的 Minecraft 伺服器）插件裡把資訊顯示在玩家畫面上：側邊欄計分板、標題與副標題、動作列、Tab 列表頁首頁尾、Boss 條，並讓分數在玩家重新加入與伺服器重啟後不歸零。Use when a Pumpkin plugin shows a sidebar scoreboard, a title, an action bar message, a tab list header or a boss bar, when a score is back at 0 after a rejoin or a restart, a boss bar vanishes right after it was shown, or a player who joined later does not see it. Uses Scoreboard, BossBar and the Player display methods of pumpkin-plugin-api. Not for Paper/Spigot/Bukkit (ScoreboardManager, BossBar of Bukkit, Adventure) and not for chat messages."
---

# Pumpkin Scoreboard and Display

## Purpose

Put information on a player's screen and keep it there. The two kinds of display last
differently: the server keeps the scoreboard across restarts, so a plugin that writes a starting
value on every load or join wipes what was kept, and a boss bar exists only as long as the plugin
holds its handle and only for the players it was given. The project in `assets/template/` shows a
coin score on the sidebar that is still there after a restart, greets with a title, confirms on
the action bar, and runs an event boss bar that later joiners also see.
It is compiled, loaded into the pinned server release, and played by a test client that prints
what the server put on its screen.

## Triggers

- 計分板、側邊欄、顯示分數 / scoreboard, sidebar, show a score
- 標題、副標題、動作列訊息 / title, subtitle, action bar message
- Boss 條、進度條、活動提示 / boss bar, progress bar, event banner
- Tab 列表頁首頁尾 / tab list header and footer
- 重新加入或重啟後分數歸零、Boss 條一閃就消失 / score back at 0 after a rejoin or restart, boss bar disappears at once
- `get_scoreboard`, `add_objective`, `set_display_slot`, `show_title`, `show_actionbar`, `BossBar`

## When not to use

- A line in chat: that is `send_system_message(text, false)`.
- Text floating in the world: that is a text display entity.
- Paper, Spigot or Bukkit: `ScoreboardManager`, Bukkit's `BossBar` and Adventure do not exist here.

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
| What to show | yes | Which values or texts, where (sidebar, title, action bar, boss bar, tab list), to whom |
| Lifetime | no | Whether a value must survive a restart, and when a bar ends |

## Where to show what

| Place | Call | Stays |
|---|---|---|
| Sidebar, tab list numbers, below the name | `Scoreboard` objective in a display slot | until removed, also across restarts |
| Middle of the screen | `show_title`, `show_subtitle`, after `send_title_animation(in, stay, out)` in ticks | for the given times |
| Above the hotbar | `show_actionbar(text)` | a few seconds |
| Top of the screen with a progress value | `BossBar` | while the plugin holds the handle |
| Tab list | `set_tab_list_header_footer(header, footer)`, `set_tab_list_name(Some(name))` | until the player leaves |

## What the server does

| Fact | Consequence | Checked |
|---|---|---|
| The server keeps the scoreboard across restarts: objectives, display slots, scores and teams with their members | Create an objective only when `has_objective` says it is missing. No second copy of the values is needed | run (client view, after a normal stop; a crash is not run) |
| A score written in `on_load` or in the join handler replaces the kept one | Give a starting value only to a holder for whom `get_score` is `None` | run |
| The scoreboard of a world is shared with the vanilla `scoreboard` command | Names can collide with objectives an operator made; pick a clear name | run |
| `add_objective` for an existing name logs a warning and keeps the old objective | Check `has_objective` first | run |
| `add_score` and `update_score` on a missing objective log a warning and store nothing; `add_score` still returns the amount | Read the score back with `get_score`, which is `None` then | run |
| A Java client that joins is sent the existing objectives, display slots, scores and teams with their members | No per-player setup is needed for a shared sidebar or team (not so for Bedrock, next row) | run (client view) |
| A Bedrock client that joins is **not** sent the display slot of an objective made earlier, so it has no sidebar, also on a rejoin and after a restart. While it is online, `add_objective` and a first score send it nothing; `set_display_slot` sends the sidebar together with the score | For Bedrock players, call `set_display_slot` again in the join handler. `welcome` does this | run (headless Bedrock client, one score holder) |
| Tab list header, footer and list name are not sent again after a rejoin or a restart | Set them in the join handler | run (client view); setting them from the join handler is not run |
| Teams (`create_team`, `add_player_to_team`) and their members stay over a rejoin and a restart; `update_team` keeps the members | Do not build them again on every load or join | run (server and client view) |
| A boss bar is removed from every player when its handle is dropped | A bar created in a handler and not stored is gone when the handler returns. Keep the handle in a `static` | run (client view) |
| `thread_local!` storage is empty again in the next handler call | Use `static` with a `Mutex`, not `thread_local!` with `RefCell` | run |
| `BossBar::add_player` only reaches players it is called for, and does nothing for a player who is already on its list; leaving does not take a player off the list | For a joiner: `remove_player`, then `add_player` | run (client view) |
| `add_player` and `remove_player` consume the `Player` handle | Look the player up again for each call | compiled |
| Boss bar methods are `async`; `Scoreboard` and title methods are not | Never hold a lock across a boss bar call: store an `Arc<BossBar>`, clone it out, release, await | compiled and run |
| Score holders are plain strings, longer than 16 characters are accepted | A sidebar line does not have to be a player name | run |
| `send_title_animation` sets the times for titles shown after it | Call it before `show_title` | run (order of packets) |

## A score on the sidebar

The scoreboard is the only copy of the value: the server keeps it.

```rust
/// Creates the objective and puts it on the sidebar. Called when the plugin loads.
pub fn prepare(server: &Server) -> Result<(), String> {
    let scoreboard = scoreboard(server)?;
    // The objective is kept across restarts, so on every start but the first it is already there.
    // Adding an objective that exists only logs a warning and keeps the old one.
    if !scoreboard.has_objective(OBJECTIVE) {
        scoreboard.add_objective(OBJECTIVE, TextComponent::text(OBJECTIVE_TITLE), RenderType::Integer, None);
    }
    scoreboard.set_display_slot(DisplaySlot::Sidebar, OBJECTIVE);
    Ok(())
}

/// Gives a new player a line and returns the coins of the joiner. Called when a player joins.
pub fn welcome(server: &Server, player: &Player) -> Result<i32, String> {
    let scoreboard = scoreboard(server)?;
    // A Bedrock client that joins is not sent the display slot of an existing objective.
    scoreboard.set_display_slot(DisplaySlot::Sidebar, OBJECTIVE);
    let name = player.get_name();
    // Scores are kept across restarts. Writing the starting value on every join would wipe them:
    // only a player without a score gets one.
    if let Some(coins) = scoreboard.get_score(&name, OBJECTIVE) {
        return Ok(coins);
    }
    scoreboard.update_score(&name, OBJECTIVE, 0, None);
    Ok(0)
}
```

```rust
/// The one scoreboard every command and every player sees.
fn scoreboard(server: &Server) -> Result<Scoreboard, String> {
    let world = server.get_world_by_name(OVERWORLD).ok_or_else(|| format!("there is no world {OVERWORLD}"))?;
    Ok(world.get_scoreboard())
}
```

Changing it: add, read back, then confirm.

```rust
        // `add_score` on a missing objective changes nothing and still returns the amount:
        // read the score back instead of trusting the result.
        scoreboard.add_score(&player.get_name(), OBJECTIVE, amount);
        let Some(coins) = scoreboard.get_score(&player.get_name(), OBJECTIVE) else {
            return Err(failed("The coins could not be counted; see the server log."));
        };
        // Above the hotbar, gone after a few seconds, not in the chat history.
        player.show_actionbar(TextComponent::text(&format!("Coins: {coins}")));
```

The score of a player who is offline stays on the scoreboard. An operator can change any score
with the vanilla `scoreboard` command: a value that must not be changed that way, or that is not a
number, belongs in a file or on the player instead.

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
2. A starting score is written only where `get_score` is `None`, never on every load or join.
3. A changed score is read back with `get_score` before it is reported.
4. `send_title_animation` comes before `show_title`.
5. A boss bar handle lives in a `static`, as `Arc`, and is taken out to end the bar.
6. No `thread_local!` for state that the next handler call needs.
7. The join handler adds the joiner to running bars, after removing them first.
8. No lock is held across an `.await`.
9. Tab list header, footer and name are set again on every join.
10. If Bedrock players may join, the join handler calls `set_display_slot` again: without it they see no sidebar. `welcome` does this.
11. Test with a restart and with a second join; look at it from a client, and from a Bedrock client if those matter.

## Verification status

| Behaviour | Status |
|---|---|
| Template compiles and loads; the console is refused where a player is needed | compiled and run on the server |
| A joining client receives the objective, the sidebar slot and its score | played by the test client, which prints what it was sent |
| Adding coins updates the score and shows the action bar text | played by the test client |
| After a server restart the objective, the sidebar slot and the player's score are still there, and the player keeps earning from that score | played by the test client |
| The welcome title and subtitle are sent on joining | played by the test client |
| A started bar is sent once, is not removed while the event runs, a second start is refused | played by the test client |
| A player who rejoins is sent the running bar; stopping removes it | played by the test client |
| Objective, display slots and score kept over a restart; duplicate and missing objectives; shared with the vanilla command; `thread_local!` not kept | played by the test client, the warnings read from the server log |
| Tab list header, footer and list name are sent, and not again after a rejoin or restart | played by the test client |
| A team: created, joined, updated (members kept), left, removed; kept with its members after a rejoin and a restart | played by the test client |
| The player list and below name slots are sent to the client | played by the test client |
| How any of this looks on a real client (position, colours, timing of fades) | not run: the test client prints packets, it does not render |
| Number formats, sidebar slots per team colour, the list name as other players get it, removing it with `None` | not run |
| Name tags, team settings other than prefix and colour (friendly fire, collision, name tag visibility), per-player scoreboards | not run |
| Bedrock: the score, title, subtitle, action bar and boss bar are sent, the score survives a restart, a rejoining player gets the bar, `/event` is refused without operator rights | played by a headless Bedrock client (join, chat, commands, received screen packets); menu clicks, blocks, movement not run |
| Bedrock: the sidebar is sent on joining and after a restart, because the join handler sets the display slot again; without that call no display slot arrives | played by a headless Bedrock client; whether and how a real Bedrock client draws it was not checked |
| Bedrock: teams, tab list, effects, how anything is drawn | not run |
