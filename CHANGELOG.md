# Changelog

Notable changes to the skills and their verification. Versions of the skill collection are the
`version` of `skills/skills-registry.yml`.

## 0.5.0 - 2026-12-25

### Added

- Skill `pumpkin-data-storage` 1.0.0: a template that keeps a message of the day in a file of the
  data folder and a visit count on each player. Documents what was measured on the server: without
  a declared file permission every file call answers `NotFound`, a plugin with permissions is not
  loaded on a server without a console unless it is pre-approved, and `World` custom data does not
  survive a restart in this release.
- Skill `pumpkin-items` 1.0.0: a one-time starter kit with a sword marked by custom data, a check
  of the held item, and selling diamonds for emeralds. Documents what was measured: an unknown id
  becomes air, `count_item` finds nothing for a namespaced id, `remove_by_id` returns what was not
  removed. One runtime scenario and four player scenarios.
- Skill `pumpkin-world-blocks` 1.0.0: a pillar next to the player that can be removed again, and
  a report of the block stood on. Documents what was measured: a block set without
  `NOTIFY_LISTENERS` is invisible to clients, `set_block_by_name` answers `true` where nothing is
  placed. Fixture `ghost-block` is the negative control. One runtime and five player scenarios.
- Skill `pumpkin-scoreboard-display` 1.0.0: a sidebar score saved on the player and restored on
  joining, a welcome title, and an event boss bar. Documents what was measured: the scoreboard is
  empty after a restart, a boss bar goes away with its handle and is not sent to a rejoining
  player, `thread_local!` state does not last between handler calls. One runtime and two player
  scenarios.
- Skill `pumpkin-player-state` 1.0.0: a home saved on the player with its world, `/heal`, `/gm`.
  Documents what was measured: a teleport into another world is not finished when the call
  returns, the destination is not checked, `set_gamemode` answers `false` for the current mode.
  One runtime and five player scenarios.
- Player scenarios run on a fixed world seed, and the block scenarios on a platform placed for
  them: with random seeds the player sometimes spawned in the sea or next to a tree, and the same
  seed failed every time.
- Test client: a `state` scenario that reports how far the player moved, its health, food, level
  and game mode.
- Test client: prints what the server shows besides chat (`CLIENT SHOW objective | slot | score |
  title | subtitle | actionbar | tablist | bossbar ...`), from the moment of joining.
- Test client: a `column` scenario, which is `chat` followed by the blocks the client sees two
  east of where it stood.
- Test client: an `inventory` scenario, which is `chat` followed by `CLIENT OWNS <item> x<count>`
  for every slot the player holds.
- Fixture `no-fs-permission`: uses the data folder without the permission and reports the errors.
- Runtime scenarios can `restart` the server in the same folder; player scenarios can `rejoin`,
  optionally after a restart, and append to `pumpkin.toml`. Four runtime scenarios and one player
  scenario for the new skill.
- Evaluation task `saved-data` for the new skill; the grader restarts the server to check it. Its
  reference solution passes the self-test. No agent has attempted it yet.

## 0.4.0 - 2026-12-24

### Added

- Skill `pumpkin-commands` 1.0.0: a `/points` template with subcommands, an alias, typed and optional
  arguments, suggestions and a per-subcommand permission.
- Skill `pumpkin-events` 1.0.0: a template that filters and rewrites chat, replaces the join message
  and protects a block type. Fixture `event-order` shows that handlers run in registration order
  whatever their priority.
- Skill `pumpkin-scheduler` 1.0.0: a chat countdown (repeating task that cancels itself, can be
  stopped) and a delayed tip after joining.
- Evaluation tasks `points-command`, `chat-and-blocks` and `countdown`, one per new skill; their
  reference solutions pass the grader's self-test.
- Test client: a `chat` scenario (says lines, prints every answer, `~N` waits N ticks) and a `mine`
  scenario. Player scenarios can expect server log lines, forbid client lines and set top-level
  server settings. Thirteen new player scenarios and three runtime scenarios.

### Changed

- Evaluation: Claude Code's own skills and plugins no longer count as contamination (they must be
  equal across runs instead); both conditions may read the web; a stand-in folder for `.cargo/`.
  Two trial runs are recorded in `eval/RESULTS.md`; there is no result yet.

## 0.3.0 - 2026-12-24

### Added

- Skill `pumpkin-menu-gui` 1.0.0: chest menus with buttons, as a shop template with pages and a
  confirmation dialog.
- A test client (`verify/client/`, built on azalea) and `scripts/client-check.mjs`: eight scenarios
  in which a player joins the test server and clicks, including a negative control (a menu left at
  the defaults can be robbed). Local only, not part of CI.
- Runtime scenario `menu-gui-loads`; fixture `unsafe-menu`.
- Evaluation framework in `eval/` with three tasks (`minimal-plugin`, `upgrade-from-0-2`,
  `shop-menu`), `scripts/eval-generate.mjs` and `scripts/eval-score.mjs`. No agent runs yet.

## 0.2.0 - 2026-12-24

### Added

- Runtime check on Windows x64 (a second pinned server binary in `targets.json`).
- Test fixtures in `verify/fixtures/` and five scenarios: a plugin built with the previous API is
  refused, an `on_load` error is reported, a permission without pre-approval is denied, a pre-approved
  permission loads, and a permission written with colons is still denied.
- `check-skills.mjs` checks the fixtures and that workflows pin actions to a commit SHA.
- Dependabot for the pinned actions.

### Changed

- `pumpkin-project-setup` 1.1.0: the load failure table now quotes messages seen on a real server for
  the three cases above.
- Workflow actions are pinned to full commit SHAs.

## 0.1.0 - 2026-12-24

First version, for Pumpkin `0.3.0+26.4-26.70`.

### Added

- Skill `pumpkin-project-setup` 1.0.0: a minimal plugin project as a real Cargo template, build and
  install steps, a load failure table, and upgrade notes from the 0.2.x API.
- `targets.json` as the only place versions are written.
- `scripts/check-skills.mjs`: registry and folders, frontmatter, versions against `targets.json`,
  Rust code blocks as contiguous excerpts of the template, self-contained skills.
- `scripts/compile-templates.mjs`: release build of every template, warnings as errors.
- `scripts/runtime-check.mjs`: loads the compiled templates into the pinned Pumpkin server and judges
  the run from the log, with a negative control that must be detected as a failure.
- Workflows `skills-compile.yml` and `skills-runtime.yml`.
