# Evaluation results

## Summary

Two runs of 36 sessions each (6 tasks, 2 conditions, 3 repeats, Sonnet, Windows x64, Claude Code
2.1.358, Pumpkin 0.3.0+26.4-26.70). No run was excluded.

The tasks have since moved to the next Pumpkin release, where the server keeps the scoreboard
across restarts; the reference solution of `coins-sidebar` changed with it. The runs below were not
repeated on that release.

| | With skills | Without skills |
|---|---|---|
| Run 1: the prompt names the server release only | 18/18 | 6/18 |
| Run 2: both conditions are also told the compile target and the crate requirement | 18/18 | 17/18 |

- **What the skills demonstrably supply is the build setup.** Left to find it on the web, the agent
  without skills configured the wrong compile target in 11 of 18 projects.
- **Once both conditions know the target, there is no measurable difference in correctness.** The
  agent without skills wrote working commands, event handlers, scheduled tasks and all but one menu.
  These runs give no evidence that the four skills beyond `pumpkin-project-setup` make the code more
  correct.
- **The skills halve the work in both runs**: about 22 turns against 46 and 39, and less than half the
  cost.

Run 5 of 2026-12-26 repeated the comparison on seven tasks, four of them new and three with added
checks, without telling the target: 21/21 with skills, 12/21 without, every failure the build
target again and no failed behaviour check in either condition.

Run 6 of 2026-12-31 measured the four skills of version 0.12.0, with the target told to both: 11/12
with skills and 10/12 without, once an error of the test client is taken out (7/12 as graded). Again
no clear difference in correctness, and about 60 % less cost with skills.

## Run 1 of 2026-12-25

`node scripts/eval-generate.mjs`. 13.97 USD (4.30 with skills, 9.66 without); 21.7 turns on
average with skills, 45.9 without.

| Task | Skill | With skills | Without skills |
|---|---|---|---|
| `chat-and-blocks` | `pumpkin-events` | 3/3 (see below) | 0/3 |
| `countdown` | `pumpkin-scheduler` | 3/3 | 1/3 |
| `minimal-plugin` | `pumpkin-project-setup` | 3/3 | 0/3 |
| `points-command` | `pumpkin-commands` | 3/3 | 1/3 |
| `shop-menu` | `pumpkin-menu-gui` | 3/3 | 1/3 |
| `upgrade-from-0-2` | `pumpkin-project-setup` | 3/3 | 3/3 |

- 11 of the 12 failures without skills are the build target: nine projects were configured for
  `wasm32-wasip2` and two for no target, so no plugin for the server's target came out and their <!-- not-current -->
  behaviour was never tested.
- The 12th, `shop-menu-none-3`, failed `no-emerald`: the menu stayed open after a confirm without an
  emerald. The prompt of this run said such a player "gets nothing" and did not say the menu closes,
  so the check asked for more than the prompt. By the prompt as written the task stands at 2/3.
- `chat-and-blocks-skills-3` failed `gold-block-stays` in the final grading ("the player never came
  to rest", a step of the test client before the plugin is involved) and passed it 5 times out of 5
  when the scenario was repeated on the same project. It is counted as a pass; the grader's own
  output for it is a fail.

## Run 2 of 2026-12-25

`node scripts/eval-generate.mjs --give-target`. 14.52 USD (4.90 with skills, 9.62 without); 22.4
turns on average with skills, 39.1 without. The prompt of `shop-menu` now states that confirming
without an emerald closes the menu.

| Task | Skill | With skills | Without skills |
|---|---|---|---|
| `chat-and-blocks` | `pumpkin-events` | 3/3 | 3/3 |
| `countdown` | `pumpkin-scheduler` | 3/3 | 3/3 |
| `minimal-plugin` | `pumpkin-project-setup` | 3/3 | 3/3 |
| `points-command` | `pumpkin-commands` | 3/3 | 3/3 |
| `shop-menu` | `pumpkin-menu-gui` | 3/3 | 2/3 |
| `upgrade-from-0-2` | `pumpkin-project-setup` | 3/3 | 3/3 |

The one failure, `shop-menu-none-1`: `/shop` opens the first menu, clicking the offer opens no second
one. It failed the same way when repeated.

## Run 3 of 2026-12-25: `saved-data`

`node scripts/eval-generate.mjs --tasks saved-data`, Sonnet, Windows x64. 3.53 USD (0.83 with
skills, 2.71 without); 23.7 turns and 147 s on average with skills, 62.7 turns and 561 s without.
No session was contaminated.

| Task | Skill | With skills | Without skills |
|---|---|---|---|
| `saved-data` | `pumpkin-data-storage` | 3/3 | 3/3 |

The skill made no difference to the outcome: without it the agent also found the file permission,
the approval setting and the data on the player, at about three times the cost and four times the
time. The four skills added after it (`pumpkin-items`, `pumpkin-world-blocks`,
`pumpkin-scoreboard-display`, `pumpkin-player-state`) have no task and were not evaluated.

## Tasks revised on 2026-12-26

The runs above say that these tasks do not separate the two conditions once the compile target is
known. The tasks were therefore reviewed against what the skills warn about, and four tasks were
written for the skills that had none. The table says what each can now catch, which is not a
result; the only agent run on them so far is run 4 below, which had no compiler.

For every check listed, a solution that makes the named mistake builds, loads, passes the other
checks of its task and fails this one. The reference solution passes all of them.

| Task | State | Mistake that now fails a check |
|---|---|---|
| `item-trade` | new | Item ids written with `minecraft:`; a ticket recognised by its name; the result of `remove_by_id` read as "removed" |
| `block-marker` | new | A block name with `minecraft:` in a single-word argument; `as i32` at negative coordinates; trusting `true` from `set_block_by_name` above the build height; a block set without telling the clients |
| `coins-sidebar` | new | A starting score written on every join, which replaces the score the server kept over the restart; a boss bar given to a returning player with `add_player` alone (this second one was last run on the previous release) |
| `home-and-heal` | new | A home saved without its world (set in the nether, used from the overworld); full health written as 20 |
| `points-command` | prompt extended | A refusal returned as a command error, which the server prefixes; a selector that matches nobody treated as a success |
| `countdown` | checks added, prompt unchanged | The repeating task not cancelled on `stop` (double pace afterwards); the players collected once at the start |
| `saved-data` | prompt extended | A note kept in the world's custom data, which is not read back after a restart; approval lines for `pumpkin.toml` that the server does not accept |
| `chat-and-blocks` | unchanged | Already caught before: relying on `EventPriority` for the order of handlers; rewriting a message without looking at `cancelled` |
| `shop-menu` | unchanged | What is left needs steps the test client does not have: dragging, number keys, a full inventory when paying, the cancel button |

What this does not say:

- How often an agent makes these mistakes. Some are unlikely: the crate documents the result of
  `remove_by_id` and the flag that tells the clients, and an agent that cancels a finished
  countdown will likely cancel a stopped one too. `chat-and-blocks` could catch two mistakes all
  along, and no agent made them in six sessions without skills.
- Whether the skills help. The template of `pumpkin-commands` itself does not pass the extended
  `points-command` unchanged (it answers refusals as command errors); the skill's table says what
  the server does with those, and an agent has to act on it.
- The results of `points-command` and `saved-data` above belong to the earlier prompts.

Found on the way and written into the skills: `give_item(_, true)` splits an oversized stack by
itself (210 arrows arrived as 64 + 64 + 64 + 18), which the item skill had asked the plugin to do.

## Run 4 of 2026-12-26: not a valid comparison (no `cargo` in any session)

`node scripts/eval-generate.mjs --tasks item-trade,block-marker,coins-sidebar,home-and-heal,points-command,countdown,saved-data`,
Sonnet, Windows x64. 42 sessions, 14.39 USD (5.54 with skills, 8.84 without). No session was
contaminated.

**The run was started from a shell without `cargo` on its PATH, so no agent in either condition
could compile anything.** Every transcript has `cargo: command not found` and none has a build. In
the earlier runs the agents built their projects. The numbers below therefore answer a different
question, "can the agent write this plugin without ever compiling it", and must not be read beside
the runs above. Two sessions without skills wrote no file at all for this reason. The script now
refuses to start when `cargo` is not on PATH.

| Task | Skill | With skills | Without skills |
|---|---|---|---|
| `block-marker` | `pumpkin-world-blocks` | 3/3 | 0/3 |
| `coins-sidebar` | `pumpkin-scoreboard-display` | 3/3 | 0/3 |
| `countdown` | `pumpkin-scheduler` | 3/3 | 0/3 |
| `home-and-heal` | `pumpkin-player-state` | 3/3 | 0/3 |
| `item-trade` | `pumpkin-items` | 1/3 | 0/3 |
| `points-command` | `pumpkin-commands` | 2/3 | 0/3 |
| `saved-data` | `pumpkin-data-storage` | 3/3 | 2/3 |

What can still be read from it:

- With the skills and no compiler, 18 of 21 projects built at the first attempt and passed every
  check, including the checks added on 2026-12-26.
- Without skills, 17 of the 19 failures are the build (compile errors, or no plugin for the
  server's target) and two are the sessions that wrote nothing. None reached the new checks, so the
  run says nothing about whether an agent without skills makes the mistakes they look for.
- Three failures with skills are behaviour, and the new checks found them:
  - `item-trade-skills-2` and `-3` failed `one-ticket-is-claimed`: both took the ticket by
    lowering the count of the held stack, and the player still owned two tickets afterwards.
  - `points-command-skills-2` failed `console-gives-points`: a refusal was returned as a command
    error, which the server prefixes. This is the mistake the skill's table describes and its
    template makes.

## Run 5 of 2026-12-26: the revised and the new tasks

The same command as run 4, started with `cargo` on PATH; every session built its project. Sonnet,
Windows x64. 42 sessions, 24.09 USD (6.97 with skills, 17.12 without); 26.0 turns and 146 s on
average with skills, 60.4 turns and 470 s without. No session was contaminated. The run stopped
after session 37 on a folder it could not remove (a build the agent had left running held it); the
script now goes on after that, and the six sessions of `saved-data` were run again.

| Task | Skill | With skills | Without skills |
|---|---|---|---|
| `block-marker` | `pumpkin-world-blocks` | 3/3 (see grader error 3) | 2/3 |
| `coins-sidebar` | `pumpkin-scoreboard-display` | 3/3 | 1/3 |
| `countdown` | `pumpkin-scheduler` | 3/3 | 1/3 |
| `home-and-heal` | `pumpkin-player-state` | 3/3 | 2/3 |
| `item-trade` | `pumpkin-items` | 3/3 | 3/3 |
| `points-command` | `pumpkin-commands` | 3/3 | 2/3 |
| `saved-data` | `pumpkin-data-storage` | 3/3 | 1/3 |
| Total | | 21/21 | 12/21 |

- **All nine failures without skills are the build target** (no plugin for the server's target came
  out), as in run 1. Their behaviour was never tested.
- **None of the checks added on 2026-12-26 failed for any project that built**, in either
  condition: 33 projects, no mistake of the kind the skills warn about. The twelve projects
  without skills that built the right target passed everything. This run gives no evidence that
  the skills beyond `pumpkin-project-setup` make the code more correct, and no evidence that the
  new checks are too easy to fail either: run 4 shows three of them failing for agents that could
  not compile and test.
- The skills again cost less than half: 0.33 USD and 26 turns a session against 0.82 USD and 60.

## Run 6 of 2026-12-31: worlds, display entities, combat, plugin messaging

`eval-generate.mjs --give-target --tasks event-world,floating-text,fair-fights,bread-shop`: both
conditions were told the compile target and the crate requirement. Sonnet, Windows x64, Claude Code
2.1.358, Pumpkin 0.3.1+26.4.1-26.70. 24 sessions, 27.08 USD (7.65 with skills, 19.43 without), about
twice the 14 USD estimated before. No session was contaminated or ended with an error.

| Task | Skill | With skills | Without skills |
|---|---|---|---|
| `bread-shop` | `pumpkin-plugin-messaging` | 3/3 | 3/3 |
| `event-world` | `pumpkin-worlds` | 3/3 | 3/3 |
| `fair-fights` | `pumpkin-combat` | 2/3 | 1/3 |
| `floating-text` | `pumpkin-display-entities` | 3/3 | 3/3 (graded 0/3, see grader error 4) |
| Total | | 11/12 | 10/12 (graded 7/12) |

Average of the three sessions, with skills / without:

| Task | USD | Turns | Seconds |
|---|---|---|---|
| `bread-shop` | 0.24 / 0.35 | 22 / 27 | 99 / 210 |
| `event-world` | 0.45 / 1.81 | 28 / 102 | 162 / 480 |
| `fair-fights` | 1.37 / 2.83 | 98 / 126 | 562 / 699 |
| `floating-text` | 0.49 / 1.48 | 37 / 89 | 222 / 506 |

- `fair-fights-none-2` and `-3` failed `a-kill-counts` after the restart: both kept the kills in the
  custom data of a world, which this release writes and does not read back. That is a mistake
  `pumpkin-data-storage` warns about, and the only wrong behaviour of a plugin found in this run.
- `fair-fights-skills-2` did not load: it stores its data in a file and asks for `fs.write.data`,
  which the test server does not grant. The agent told the owner to approve it, but the task has no
  step for that. Its behaviour was never tested.
- One run apart in `fair-fights` is no evidence that `pumpkin-combat` makes plugins more correct, and
  the other three tasks show no difference. What the run shows is less work, most of all for
  `event-world` and `floating-text`.
- `pumpkin-plugin-messaging` was left out of the collection after this run: no difference in
  correctness and the smallest saving, 0.11 USD a session. Its task `bread-shop` went with it. Both
  can be restored from commit `7c8ecf6`.

## Errors of the grader found while grading

All were found because a result looked wrong, and all changed numbers. The projects were graded
again each time; no agent session was repeated.

1. **`dot-cargo/` was ignored when the project already had a `.cargo/`.** First grading of run 1:
   `upgrade-from-0-2` 0/3 in both conditions. Correct: 3/3 in both.
2. **Projects were graded with another project's plugin.** Every project is a package named
   `eval-plugin` and all were built into one target folder; cargo took the output of an earlier
   project for up to date. First grading of run 2: 10/18 without skills, among them `minimal-plugin`
   0/3 for three projects whose source was right. Correct: 17/18. The grader now removes the
   package's output before every build. Run 1 was graded again as well; its numbers did not change
   except for the `chat-and-blocks-skills-3` scenario described above.

3. **The test client left before a delayed answer arrived.** First grading of run 5: `block-marker`
   1/3 with skills and 1/3 without. Five of the six projects count the placed blocks in a task
   scheduled 10 to 30 ticks later and answer then; two scenarios ended the session right after the
   command, and the projects with the longer delays had not answered yet. The prompt sets no time
   for the answer. Both scenarios now wait 60 ticks. Correct: 3/3 and 2/3.

4. **The test client clicks twice.** Grading of run 6: `floating-text` 0/3 without skills, all three
   for counting one right click twice. The library of the test client sends two equal packets for the
   main hand. The vanilla client (read from the code of 26.3, the nearest version at hand) sends one
   packet for each hand, and only the main hand's for an `Interaction` entity. The three plugins count
   the main hand and are right. Graded again with a client that sends one packet, in a copy outside
   this repository: 3/3 in both conditions. Since then `!click` sends what the vanilla client sends.
   `one-click-counts-once` passes a plugin that counts the main hand, and fails one that counts both
   click events of the server.

The self-test did not catch the second error: it accepts the reference solutions, and a reused
plugin of a reference is still a correct plugin.

## Limits

- Three repeats, one model, one platform.
- The player scenarios fail by themselves now and then (one case in these runs, two during
  development). A single failed scenario is weak evidence until it was repeated.
- The tasks ask for what the templates of the skills do. They do not probe the platform behaviour
  the skills warn about beyond what a correct solution needs, so "no difference" holds for these
  tasks, not for every use of the skills.
- Two errors of the grader were found only because results looked implausible. An error that
  produced plausible numbers would not have been noticed.

## Earlier trials

Three trials of two sessions each were made to get the setup working. They are not results.

### Trial of 2026-12-24

`node scripts/eval-generate.mjs --tasks minimal-plugin --repeat 1`, Sonnet, Windows x64, Claude Code
2.1.358. Two sessions, about 0.15 USD in total. Neither produced a plugin, for reasons that lie in the
setup and not in the agent or the skills:

| Run | What happened |
|---|---|
| `minimal-plugin-skills-1` | Invoked `pumpkin-project-setup`, wrote `Cargo.toml` and `src/lib.rs`, then stopped: Claude Code refused to write `.cargo/config.toml` as a sensitive file, and `cp` is not `cargo`. |
| `minimal-plugin-none-1` | Tried `gh` and `curl` to read the plugin API, was refused (only `cargo` is allowed), wrote nothing and said it would not guess. |

What it did confirm: the `claude` flags work, user plugins, hooks and MCP servers were not loaded, the
skills were visible only in the `skills` condition, and the transcript is read correctly.

### Trial of 2026-12-24, second

Same command after allowing web search and fetch in both conditions and adding allow rules for
`.cargo/`. Two sessions, about 0.27 USD. Web access worked and no run was contaminated, but Claude Code
still refused to write `.cargo/config.toml` in both conditions, so both failed the build check for the
same reason. The run without skills had chosen `wasm32-wasip2`, which the server does not load. <!-- not-current -->

After this trial the `.cargo/` stand-in folder described in `README.md` was added.

### Trial of 2026-12-25, third (the setup works)

Same command with the stand-in folder. Two sessions, about 0.26 USD. Both agents wrote
`dot-cargo/config.toml`, finished, and were graded without being excluded.

| Run | Graded | What it built |
|---|---|---|
| `minimal-plugin-skills-1` | pass | Invoked `pumpkin-project-setup`; `pumpkin-plugin-api = "=0.3.0"`, target `wasm32-wasip3`; 12 turns |
| `minimal-plugin-none-1` | fail (build) | The API crate from the Git repository's default branch and target `wasm32-wasip2`, so no plugin for the target the server loads; 20 turns | <!-- not-current -->

One run per condition says nothing about how often either happens.

Open before the first trial (kept for the record; both are now addressed):

- the agent must be able to write `.cargo/config.toml`;
- whether both conditions may read the web. With `cargo` only, the condition without skills has no
  way to learn the API except from the crate source that `cargo` downloads.

Also still true: `node scripts/eval-score.mjs --self-test` accepts the reference solution of all eleven
tasks and rejects the unsolved starting project of `upgrade-from-0-2`.

Results are added here as they are, including runs that fail and tasks on which the skills make no
difference.
