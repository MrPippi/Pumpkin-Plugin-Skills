# Changelog

Notable changes to the skills and their verification. Versions of the skill collection are the
`version` of `skills/skills-registry.yml`.

## 0.12.2 - 2026-12-31

### Added

- `scripts/release-check.mjs`, to be run before a release: state of the tree and of the workflows on
  `main`, links, newer releases of what is pinned, and a list of what has to be read by hand.
  `CLAUDE.md` describes the steps of a release.
- `check-skills.mjs` compares the scenario counts and the version in every README, the first entry of
  this file and the task list of the evaluation with the files they describe, and requires a
  checklist and a verification status in every skill.
- `pumpkin-project-setup` 1.1.3: a checklist and a verification status, which it was the only skill
  to lack.

### Changed

- The Java test client uses azalea 0.18.0 from crates.io, the first release for Minecraft 26.4.1, in
  place of a commit of its main branch. The code is the same.

### Fixed

- Scenarios that start by taking an item from the player's inventory (`drag-carried`, crafting) could
  look before the item had arrived. The test client now waits for it.
- The READMEs named the wrong version beside the scenario counts, said that every project written with
  the skills loaded (one of run 6 did not), that the server check runs on every change, and that all
  test plugins are broken or outdated on purpose.
- `pumpkin-events` 1.0.4 names the fourth event that was run. `pumpkin-mobs-ai` 1.0.3 and
  `pumpkin-particles-sounds` 1.0.1 no longer give "one test client" as the reason why something was
  not run. `pumpkin-world-blocks` 1.0.2 says that other worlds were not run with its template.
- `eval/README.md`, `eval/RESULTS.md` and `eval-generate.mjs` had old task counts and an old limit of the
  test client.

## 0.12.1 - 2026-12-31

### Changed

- `pumpkin-events` 1.0.3: which plugin sees an event first depends on the order in which the system
  lists the plugin files, and that is not fixed on Linux.
- `pumpkin-mobs-ai` 1.0.2: more about mobs that sink into the floor when the server starts again.
- Scenarios: 30 server, 174 Java player, 19 Bedrock player.

### Fixed

- `combat-fall-alone-does-not-kill` failed when the template was loaded before the probe, which then
  logged the damage the template had already lowered. It now checks the damage after all plugins, and
  the new `probe-combat-fall-kills` shows that the same fall kills without the template.
- `combat-fall-after-a-hit-is-a-kill` could fail in the same way: the template had already changed the
  death message that the probe logged. It now checks the damage of the fall instead.
- `probe-mob-goals-return-after-restart` failed when the mob had sunk through the platform while the
  server started. It brings the mob back before it looks at what the mob does,
  and the player stands farther away, so that the mob does not kill the player first.

## 0.12.0 - 2026-12-31

### Added

- `pumpkin-worlds`: a world of the plugin's own, with opening, unloading, border, game rules, time,
  and the way in and back. It says what goes wrong without an error: blocks placed in an empty world
  vanish unless their chunk is force-loaded, an empty world name ends the plugin, the border and the
  time are not saved, the border holds and hurts nobody, and a player who leaves the server inside
  comes back in the main world. Template `my-worlds`.
- `pumpkin-display-entities`: floating text with a live value, turning items and invisible boxes that
  take clicks. They are saved with the world, so the skill is about finding them again; an item
  display loses its item at every restart, and the template puts it back. Template `my-holograms`.
- `pumpkin-combat`: cancelling and changing damage, PvP by consent, the player behind a projectile,
  kills credited to the last attacker. It says what a death event cannot do: cancelling it saves
  nobody and loses the inventory, and its `keep_inventory` is ignored. Template `my-combat`.
- Player scenarios can have a second player: `guest` in `verify/client/scenarios.json`.
- The Java test client prints its health when the server sends it, the world border, the start and
  end of rain, and what a display or interaction entity shows; `!click <Kind>`, `!hit <Kind>` and
  `!throw <Kind>` pick the entity.
- Fixtures `world-probe`, `display-probe` and `combat-probe`.
- Evaluation tasks `event-world`, `floating-text` and `fair-fights`, one for each new skill, each with
  a reference solution. The paid run is run 6 in `eval/RESULTS.md`: the skills saved about 60 % of the
  cost and showed no clear difference in correctness. A fourth skill, `pumpkin-plugin-messaging`, was
  measured in the same run and left out, because it saved the least.
- Scenarios: 30 server, 173 Java player, 19 Bedrock player. The Bedrock scenarios were also run on
  Linux x64 (Ubuntu 26.04).

### Fixed

- The Java test client sent two packets for the main hand on every right click on an entity. It now
  sends what the vanilla client sends: one for each hand, and only one to an `Interaction` entity
  or a villager. `pumpkin-mobs-ai` said that every right click arrives as two equal events; it can be two, one for
  each hand, and the skill now names the event that tells the hand.
- `world-probe-what-is-saved` expected a path with `/` in a log line and failed on Windows.
- The check scripts end after all their output is written. Before, a failed run lost the rest of its
  report when the output went through a pipe, as on GitHub Actions, with the failed scenario in it.
- `probe-mob-frozen-does-not-walk` compares the mob's place with the one where it was frozen. It took
  the spawn point before, which the mob can leave between two commands on a slow machine.
- `pumpkin-mobs-ai` said that players see a new `Ageable` baby or villager profession once they join
  again. That was only so when the mob had been unloaded in between: every player is shown the old
  look until the mob is loaded again. The scenario `probe-mob-data-shown-late` now checks both cases.

## 0.11.0 - 2026-12-29

### Added

- `pumpkin-mobs-ai`: spawning mobs and steering them from a repeating task, with a pet that follows,
  waits when clicked and is found again after a restart. It says what the server accepts and does
  not run: an `AiGoal` of a plugin is never called, five built-in goals are ignored, goals are gone
  after a restart, and one right click arrives as two events. Template `my-mobs`.
- The Java test client can print the mobs it sees, click and hit them. Fixture `mob-probe`.
- Scenarios: 25 server, 141 Java player, 16 Bedrock player.

### Changed

- The Linux binary of the pinned server needs glibc 2.43 (Ubuntu 26.04) and does not start on
  Ubuntu 24.04. The READMEs and `pumpkin-project-setup` say so.
- All server and Java player scenarios also pass on Linux x64 (Ubuntu 26.04 in WSL). The Bedrock
  scenarios were run on Windows x64 only.

### Fixed

- `pumpkin-player-state` said that a player is still in the old world right after a teleport into
  another one. The server runs that teleport next to the handler, so the old world, the new world,
  and the new world with the old position can all be read there. The advice is unchanged: do not
  read it back. The two scenarios that expected the old world accept both.

## 0.10.0 - 2026-12-29

### Added

- `pumpkin-recipes`: shaped and shapeless crafting recipes, tags as ingredients, and a recipe for
  permitted players only. It says what the server accepts and then ignores: cooking recipes of
  plugins have no effect, the result loses its custom name, a pattern is not matched mirrored, and
  `CraftItemEvent.recipe_id` names the item made, not the recipe. Template `my-recipes`.
- The Java test client can craft in the player's grid and at a table and use a furnace, and prints
  the recipe book it is sent. Fixture `recipe-probe`.
- Scenarios: 23 server, 113 Java player, 15 Bedrock player.

### Changed

- `pumpkin-project-setup`: every message in the table of load failures was reproduced on the server.
  A plugin name with a colon is refused with another text than the table said.
- The checks report a plugin that the server refuses with `Loader error` (a reserved name).

## 0.9.0 - 2026-12-29

### Added

- `pumpkin-particles-sounds`: sounds for one player or everyone nearby, stopping sounds, particles,
  and coloured dust, which the plain particle call silently drops and the raw call needs 8 bytes of
  extra data for. A Bedrock player is sent none of it. Template `my-effects` with `/fx`.
- The Java test client prints the sound and particle packets it is sent; the Bedrock client would
  print them, and the server never sent one. `state-probe` has an `fx` group.
- Scenarios: 21 server, 89 Java player, 15 Bedrock player.

## 0.8.0 - 2026-12-29

### Changed

- Pinned server release: Pumpkin `0.3.1+26.4.1-26.70` (Minecraft 26.4.1). The plugin API crate is
  unchanged: no newer `pumpkin-plugin-api` is published, so the templates still build against
  `=0.3.0`. All templates were compiled, loaded and played again on the new release (Windows x64;
  Linux not run).
- `pumpkin-scoreboard-display`: the server now keeps the scoreboard across restarts (objectives,
  display slots, scores, teams with their members), and `update_team` keeps the members. The
  template no longer saves a second copy of the score on the player; it gives a starting score only
  to a player who has none, because a score written on every join replaces the kept one. The
  pitfalls and the example about an empty scoreboard after a restart are replaced accordingly.
- `pumpkin-scoreboard-display`: a Bedrock player who is online is no longer sent a sidebar by
  `add_objective`; `set_display_slot` sends it together with the score.
- `pumpkin-menu-gui`, `pumpkin-events`: inside spawn protection the server now refuses a
  non-operator who opens a chest.
- The Java test client uses azalea from one commit of its main branch: no crates.io release speaks
  the protocol of Minecraft 26.4.1.
- Evaluation: the reference solution of `coins-sidebar` follows the new template. The published
  results were measured on the previous release and were not repeated.
- The READMEs lead with the evidence: skill count, scenarios run on a real server and the
  evaluation result, then the one-line install and what the numbers do and do not show. The
  verification layers are drawn as a diagram; the agent workflow, repository structure and
  contributing guide are folded away.

### Added

- README translations: Simplified Chinese, Japanese, Korean, Spanish, Brazilian Portuguese and
  Russian. They were machine-translated from the English original and not reviewed by native
  speakers. `check-skills.mjs` checks the skill table, skill count and versions of each.

## 0.7.0 - 2026-12-27

### Added

- A Bedrock Edition player check: `scripts/bedrock-check.mjs` with a headless client
  (`verify/bedrock-client/`) that joins, chats, runs commands and prints what it is sent. Menu
  clicks, block actions and movement are not covered. It runs in its own workflow
  (`skills-bedrock.yml`).
- Bedrock rows in the verification status of the nine skills it exercises.
- `targets.json` names the Bedrock protocol version, and the version check covers it.
- `state-probe` can put its objective on the sidebar while a player is online.

### Fixed

- `pumpkin-scoreboard-display` said a joining client is sent the display slots. That holds for Java
  only: a Bedrock player who joins gets no sidebar. The template now sets the display slot again
  when a player joins, and the Bedrock check plays it.

## 0.6.1 - 2026-12-27

### Fixed

- `pumpkin-menu-gui`: a stack on the player's cursor was destroyed when a menu opened over it (server
  behaviour). The template now returns it to the inventory before opening.
- `pumpkin-menu-gui`: the confirm button bought on the drop key, number keys, the off hand key, shift
  and middle clicks, and on a drag that crossed it with a held stack. It now spends only on a left or
  right click with an empty cursor.

### Added

- Player scenarios for the menu template: number keys, drop key, double-click collect and drag (each
  with a control against a menu left at the defaults), a full inventory, disconnecting with the menu
  open.
- Player scenarios for every other way of pressing the confirm button, a drag with a held stack, the
  off hand key and a permission revoked while the menu is open.
- `pumpkin-player-state`: player scenarios for the End (teleport there and back, a home set there) and
  for night vision, strength, poison, instant damage and instant health. The skill records that the
  ender dragon threw the test player off a platform near the centre of the End.

## 0.6.0 - 2026-12-26

### Added

- Evaluation tasks for the four skills that had none: `item-trade`, `block-marker`,
  `coins-sidebar`, `home-and-heal`, each with a reference solution.
- Every new or extended evaluation check was shown to catch something: a solution that makes the
  mistake the skill warns about builds, loads, passes the other checks and fails that one. See
  `eval/RESULTS.md`.
- Evaluation run 5 on the seven new or changed tasks: 21/21 with skills, 12/21 without; every
  failure without skills is the build target, and no behaviour check failed in either condition.
  Run 4 is recorded as not comparable (no `cargo` in any session).
- `eval-generate.mjs` refuses unknown arguments and a PATH without `cargo`, and goes on when a
  workspace cannot be removed.
- Fixture `state-probe`: a plugin whose commands make one API call each and answer what the server
  reports. With it, 13 player scenarios verify what was "not run" or "run once by hand": status
  effects, flying, the tab list, teams, teleports into another world, a home set in the nether,
  health above the maximum, food and level.
- Test client: prints effects, flying abilities, teams, the world the player is put into, tab list
  names (`CLIENT SHOW effect | abilities | team | world | listname ...`) and the absolute position
  (`CLIENT STATE at ...`).
- `check-skills.mjs` checks that the skill table and the skill counts of both READMEs agree with
  the registry.
- `eval-score.mjs`: `--self-test --tasks a,b`; tasks can name a file of `pumpkin.toml` lines the
  agent has to write (`pumpkinTomlFile`), which the test servers then run with; player scenarios
  can load helper fixtures (`with`).
- The player scenarios and the evaluation self-test also pass on Linux x64 (WSL Ubuntu).
- Workflow `skills-client.yml` plays the player scenarios weekly, on request and when the test
  client changes.

### Changed

- Both READMEs follow the layout of MJP Skills: header with badges, highlights, quick start,
  skill catalog with categories, how it works, compatibility, repository structure, contributing.
- Evaluation tasks `points-command`, `countdown` and `saved-data` were extended to probe what
  the skills warn about. The prompts of `points-command` and `saved-data` changed; their earlier
  results belong to the earlier prompts. `saved-data` is now graded on a server that asks before
  granting permissions, with the approval lines the project supplies.
- `pumpkin-items` 1.0.1: `give_item(_, true)` splits an oversized stack by itself (210 arrows
  arrived as 64 + 64 + 64 + 18); the skill had said to split by hand in every case.
- `pumpkin-player-state` 1.0.1: measured and documented: effects and flying reach the client and
  are kept over rejoin and restart; `set_flying(true)` without `set_allow_flight(true)` leaves
  the client unable to fly; a home in the nether works; a teleport into stone is carried out; a
  block set in an unloaded chunk is lost, so a destination's chunk is loaded first.
- `pumpkin-scoreboard-display` 1.0.1: measured and documented: tab list header, footer and name
  are not sent again after a rejoin; a team is sent again after a rejoin and is gone after a
  restart; `update_team` empties the member list on the server while the client keeps showing it.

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
