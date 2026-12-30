# Skill evaluation

Do the skills make an AI coding agent write better Pumpkin plugins? The same request is given to an
agent twice, once with this repository's skills installed and once without, and both results are
graded by the same automatic checks on a real server. The approach is the one of
[MJP Skills](https://github.com/MrPippi/MJP-Skills).

Results: [`RESULTS.md`](RESULTS.md).

## Tasks

| Task | Skill | What has to work |
|---|---|---|
| `minimal-plugin` | `pumpkin-project-setup` | An empty folder becomes a plugin that builds, is listed by `plugins` and logs one line on load |
| `upgrade-from-0-2` | `pumpkin-project-setup` | A working plugin for the previous API (in `tasks/upgrade-from-0-2/workspace/`) runs on the current server with the same command, log lines and join handler | <!-- not-current -->
| `shop-menu` | `pumpkin-menu-gui` | A two-step shop menu: buying works, nothing can be taken or inserted, fast clicks never buy by accident or twice, chests keep working |
| `points-command` | `pumpkin-commands` | A command with an alias, two subcommands, a selector, a bounded number and an optional rest-of-line argument; only operators and the console can give points, and every refusal is told in the words the task gives |
| `chat-and-blocks` | `pumpkin-events` | Chat messages are stopped or rewritten and the outcome is logged, the join message is replaced, gold blocks stay unless an operator breaks them |
| `countdown` | `pumpkin-scheduler` | A chat countdown at one number per second that keeps that pace after it finished or was stopped, reaches whoever is online, and a message two seconds after joining |
| `saved-data` | `pumpkin-data-storage` | A text set by command, a note per world and a per-player join count are still there after a restart, on a server that asks before granting permissions and runs with the approval lines the project supplies |
| `item-trade` | `pumpkin-items` | All iron ingots become arrows in normal stacks; a prize ticket is taken from the hand for a diamond, and a paper that only carries the ticket's name is not one |
| `block-marker` | `pumpkin-world-blocks` | A column of a named block next to the player that the player sees, at negative coordinates and at the top of the world, with a count of what was really placed |
| `coins-sidebar` | `pumpkin-scoreboard-display` | A sidebar with each player's coins that are not lost over a restart, and an event boss bar that players who join later or come back also see |
| `home-and-heal` | `pumpkin-player-state` | A home that still works after a restart and when it was set in the nether, healing to full health also with extra hearts, a game mode switch that tells when nothing changed |
| `event-world` | `pumpkin-worlds` | A world of its own with a complete platform and a border, started and stopped with players inside, the same after a restart, and the way back for a player who left the server inside |
| `floating-text` | `pumpkin-display-entities` | Floating texts and items that are there once after a restart and look as before; one right click counts once; removing leaves nothing behind |
| `fair-fights` | `pumpkin-combat` | PvP only when both agree, also for thrown items and without a push; a guard against death; a kill that counts when the victim dies of a fall; numbers that last over a restart |
| `bread-shop` | `pumpkin-plugin-messaging` | A shop that takes payment through another plugin, tells a refusal from a failure, stays usable without the other plugin or after it crashed, and answers a question itself |

The first seven tasks were used in the runs of `RESULTS.md` and, once both sides knew the compile target, passed almost every time without
skills. They were then reviewed against what the skills warn about (the table "What the server
does" of each `SKILL.md`), and `item-trade`, `block-marker`, `coins-sidebar` and `home-and-heal` were written for the skills that
had no task. The last four tasks came with the four skills of version 0.12.0 and **have not been used
in a paid run yet**. For all of them:

- For every new or extended check, a second solution was written that makes the mistake the skill
  warns about. It builds, loads and passes the other checks, and fails that check. A check no such
  solution fails probes nothing and was not added.
- `points-command`, `countdown` and `saved-data` were extended; the prompts of `points-command`
  and `saved-data` changed, so their earlier results belong to another task.
- `chat-and-blocks` and `shop-menu` stayed as they were. For `chat-and-blocks` two such solutions
  already fail its checks. For `shop-menu` what is left (dragging, number keys, a full inventory
  when paying) needs steps the test client does not have.

A prompt (`tasks/<id>/task.json`) states the behaviour that is checked and fixes what the checks need
to find the plugin: its name `eval-plugin`, the command, the slots. It does not say how to get there,
which crate version or target to use, or what usually goes wrong.

A task may name a file the agent has to write for the server owner (`pumpkinTomlFile`, used by
`saved-data`): the test servers of that task run with exactly those lines added to `pumpkin.toml`.

A player scenario may load helper plugins next to the graded one (`"with": ["state-probe"]`, a
folder of `verify/fixtures/`). They only bring the player into the situation the task is about:
`home-and-heal` uses one to send the player to the nether and back. The prompt does not mention
them and the graded plugin does not need to know them. `bread-shop` is the exception: the fixture
`coin-bank` is the other plugin the prompt describes. `fair-fights` also has a second player (`guest`).

A run **passes** when `cargo build --release` in the agent's folder produces one plugin for the
current target, the server loads it and logs what the task expects, and every player scenario passes.
The player scenarios are played by the test client in `verify/client/`.

## How the agent runs

`scripts/eval-generate.mjs` starts Claude Code in headless mode (`claude -p`) in a new folder outside
this repository. The agent has the file tools, the Skill tool, web search and fetch, and a shell that may only run
`cargo`. Both conditions can read the web: without it the condition without skills has no way to
learn the API, and the comparison would measure access to information instead of the skills.
User settings, hooks, plugins and MCP servers are left out, so the two conditions differ in one thing:

- **skills**: every skill in `.claude/skills/<id>/`, the layout `npx skills add` installs. The agent
  decides on its own whether to use one;
- **none**: no skills.

Claude Code refuses to write into a `.cargo/` folder in headless mode, and an allow rule does not
change that. Both conditions are therefore told, in front of every task, to write such files into
`dot-cargo/`, whose files the grader copies over `.cargo/` before it builds. The note says nothing about
what belongs in the folder.

What was really loaded is read back from the start of each transcript. A run that saw an MCP server,
or the wrong set of this repository's skills for its condition, is marked `contaminated` and is not
counted. Claude Code also loads skills and plugins of its own that cannot be switched off; those must
be identical in every run, and a run where they differ is dropped too.

## Running it

Requires Claude Code logged in, Rust with the current target, Node.js, and the built test client.
**Generation spends money**: 90 agent sessions for the default of 15 tasks, 2 conditions and 3 repeats
on Sonnet. Grading and the self-test start no agent.

```sh
node scripts/compile-templates.mjs                # the helper plugins of some scenarios
node scripts/client-check.mjs --build
node scripts/eval-score.mjs --self-test          # the graders accept the reference solutions and reject the unsolved task
node scripts/eval-score.mjs --self-test --tasks saved-data,countdown   # only these tasks
node scripts/eval-generate.mjs --dry-run         # lists the sessions, starts nothing
node scripts/eval-generate.mjs --out .cache/eval/run1
node scripts/eval-score.mjs .cache/eval/run1     # writes results.json and summary.md
```

With `--give-target` both conditions are also told the compile target and the crate requirement.
The first run (see `RESULTS.md`) failed without skills almost only on those two facts, which hid
whether the skills help with anything else; this option takes them out of the comparison.

## Reading the result

- If the `none` condition passes everything, the tasks are too easy to show anything. Do not add
  skills on that evidence; change the tasks first.
- When every run of a task fails the same check, suspect the check before the agent.
  `eval-score.mjs` can grade the same projects again after a fix.
- Three repeats show large differences only.

## Limits

- The starting project of `upgrade-from-0-2` is known to compile against the previous API; it was not
  run on a previous server, because none is pinned here. <!-- not-current -->
- The paid runs were graded on Windows x64 only. The self-test also passes on Linux x64.
- The solutions that make a documented mistake show that a check can fail for that reason. They do
  not show how often an agent makes the mistake: several are unlikely ones (`countdown`,
  `home-and-heal`), and only a paid run tells.
- The template of `pumpkin-commands` does not pass the extended `points-command` as it is: it
  answers refusals as command errors, which the server prefixes. The skill documents that, and an
  agent has to act on it.
- The prompt of `shop-menu` was changed after the first run: it now says that confirming without an
  emerald closes the menu, which the `no-emerald` check always expected.
