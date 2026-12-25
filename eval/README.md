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
| `points-command` | `pumpkin-commands` | A command with an alias, two subcommands, a selector, a bounded number and an optional rest-of-line argument; only operators can give points |
| `chat-and-blocks` | `pumpkin-events` | Chat messages are stopped or rewritten and the outcome is logged, the join message is replaced, gold blocks stay unless an operator breaks them |
| `countdown` | `pumpkin-scheduler` | A chat countdown at one number per second that can be stopped and started again at the same pace, and a message two seconds after joining |
| `saved-data` | `pumpkin-data-storage` | A text set by command and a per-player join count are still there after the server was restarted. Added after both evaluation runs; no agent has attempted it yet |

A prompt (`tasks/<id>/task.json`) states the behaviour that is checked and fixes what the checks need
to find the plugin: its name `eval-plugin`, the command, the slots. It does not say how to get there,
which crate version or target to use, or what usually goes wrong.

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
**Generation spends money**: 42 agent sessions for the default of 7 tasks, 2 conditions and 3 repeats
on Sonnet. Grading and the self-test start no agent.

```sh
node scripts/client-check.mjs --build
node scripts/eval-score.mjs --self-test          # the graders accept the reference solutions and reject the unsolved task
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
- Only Windows x64 has been used for the player scenarios so far.
- The prompt of `shop-menu` was changed after the first run: it now says that confirming without an
  emerald closes the menu, which the `no-emerald` check always expected.
