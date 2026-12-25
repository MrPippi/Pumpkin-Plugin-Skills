# Evaluation results

## Run of 2026-12-25

`node scripts/eval-generate.mjs`: 6 tasks, 2 conditions, 3 repeats, Sonnet, Windows x64, Claude Code
2.1.358, Pumpkin 0.3.0+26.4-26.70. 36 sessions, 13.97 USD (4.30 with skills, 9.66 without). No run
was excluded.

| Task | Skill | With skills | Without skills |
|---|---|---|---|
| `chat-and-blocks` | `pumpkin-events` | 3/3 | 0/3 |
| `countdown` | `pumpkin-scheduler` | 3/3 | 1/3 |
| `minimal-plugin` | `pumpkin-project-setup` | 3/3 | 0/3 |
| `points-command` | `pumpkin-commands` | 3/3 | 1/3 |
| `shop-menu` | `pumpkin-menu-gui` | 3/3 | 1/3 |
| `upgrade-from-0-2` | `pumpkin-project-setup` | 3/3 | 3/3 |
| Total | | 18/18 | 6/18 |

The agent with skills needed 21.7 turns on average, the agent without 45.9.

### What the difference consists of

- **11 of the 12 failures without skills are the build target.** Nine projects were configured for
  `wasm32-wasip2` and two for no target at all, so no plugin for the target the server loads came out. <!-- not-current -->
  Their behaviour was therefore never tested.
- **The 12th failure is disputed.** `shop-menu-none-3` failed `no-emerald`: the menu stayed open after
  a confirm without an emerald. The prompt says such a player "gets nothing"; it does not say the menu
  closes. The check asks for more than the prompt, so by the prompt as written this run passed and
  the task stands at 2/3 without skills.
- **Every project without skills that did build behaved correctly**, apart from that disputed run:
  7 runs, among them all 3 of `upgrade-from-0-2`.

So this run shows that the skills reliably supply one fact an agent with web access often gets wrong,
the compile target, and that they halve the work. It does not show that the skills improve how
commands, events, the scheduler or menus are written: where the agent without skills got as far as a
loadable plugin, it passed. `upgrade-from-0-2` shows no difference at all.

### Corrected while grading

The first grading reported 0/3 for `upgrade-from-0-2` in both conditions. All six agents had written
the right target into `dot-cargo/`, but the grader used that folder only when the project had no
`.cargo/`, and this task starts with one. The grader now always lets `dot-cargo/` replace `.cargo/`;
the same projects were graded again. No agent session was repeated.

### Limits

- Three repeats, one model, one platform. 0/3 against 3/3 is a large difference; 1/3 against 3/3 is
  not far from what chance produces.
- The player scenarios have unexplained failures of their own about once in dozens of runs (seen
  twice during development). None was seen here, but a single failed scenario is weak evidence.
- To learn whether the skills help beyond the target, the tasks would have to tell both conditions
  the target, or the comparison would need many more runs that build.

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

Also still true: `node scripts/eval-score.mjs --self-test` accepts the reference solution of all six
tasks and rejects the unsolved starting project of `upgrade-from-0-2`.

Results are added here as they are, including runs that fail and tasks on which the skills make no
difference.
