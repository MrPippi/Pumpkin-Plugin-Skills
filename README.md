<div align="center">

# Pumpkin Plugin Skills

**Agent Skills for [Pumpkin](https://github.com/Pumpkin-MC/Pumpkin) plugins, where every template was compiled, loaded and played before you got it**

[![Pumpkin 0.3.1](https://img.shields.io/badge/Pumpkin-0.3.1-e67e22)](https://github.com/Pumpkin-MC/Pumpkin)
[![Rust 1.97+](https://img.shields.io/badge/Rust-1.97%2B-orange)](https://www.rust-lang.org)
[![Skills](https://img.shields.io/badge/skills-16-blue)](#skill-catalog)
[![Agent Skills](https://img.shields.io/badge/format-Agent%20Skills-8a63d2)](https://agentskills.io)
[![Skills compile](https://github.com/MrPippi/Pumpkin-Plugin-Skills/actions/workflows/skills-compile.yml/badge.svg)](https://github.com/MrPippi/Pumpkin-Plugin-Skills/actions/workflows/skills-compile.yml)
[![Skills runtime](https://github.com/MrPippi/Pumpkin-Plugin-Skills/actions/workflows/skills-runtime.yml/badge.svg)](https://github.com/MrPippi/Pumpkin-Plugin-Skills/actions/workflows/skills-runtime.yml)
[![License: MIT](https://img.shields.io/github/license/MrPippi/Pumpkin-Plugin-Skills)](LICENSE)

English · [繁體中文](README.zh-TW.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Português (BR)](README.pt-BR.md) · [Русский](README.ru.md)

<table>
<tr>
<td align="center"><h3>16</h3>skills, each with a<br>complete Cargo project</td>
<td align="center"><h3>223</h3>scenarios on a real server<br>30 server · 174 Java player · 19 Bedrock player</td>
<td align="center"><h3>21/21 vs 12/21</h3>projects the server loaded,<br>with and without the skills</td>
</tr>
</table>

</div>

```bash
npx skills add MrPippi/Pumpkin-Plugin-Skills
```

Then ask your AI coding tool in plain words: *"Add a /shop command that opens a chest menu where nothing can be taken out."*

> [!NOTE]
> **Unofficial.** Not affiliated with or endorsed by the Pumpkin project, Mojang or Microsoft. Pumpkin is in early development and its plugin API changes between releases, so the skills pin one release: Pumpkin 0.3.1. Scenario counts are those of v0.12.2.

## What the numbers mean

Pumpkin is the Minecraft server written in Rust; its plugins are WebAssembly components. The skills give an AI coding tool three things it cannot reliably find on its own: the build setup the server accepts, the calls of the plugin API as they really behave, and the mistakes the API does not report.

- **The measured difference is the build setup.** In our own small evaluation, agents without the skills configured a compile target the server does not load in 11 of 18 projects, and in 9 of 21 in a later run on other tasks. In those two runs every project written with the skills loaded; in a third, 1 of 12 did not, because it asked for a file permission the test server does not grant.
- **It is not better code.** Once both sides were told the target, the agent without skills wrote working plugins too, at about twice the turns and cost.
- **Small sample, one model, our own tasks.** Method, numbers, grader errors and limits are in [`eval/RESULTS.md`](eval/RESULTS.md).

## Skill catalog

16 skills, all compiled for `wasm32-wasip3` and run on Pumpkin 0.3.1. The machine-readable index is [`skills/skills-registry.yml`](skills/skills-registry.yml).

| Category | Skill | What it does |
|----------|-------|--------------|
| Project | [`pumpkin-project-setup`](skills/pumpkin-project-setup/SKILL.md) | A minimal plugin project that compiles and loads, a table of load failures with causes and fixes, and upgrade notes from the 0.2.x API |
| GUI | [`pumpkin-menu-gui`](skills/pumpkin-menu-gui/SKILL.md) | Chest menus with buttons (shop, pages, confirmation dialog) that handle only their own clicks, cannot be robbed and never charge twice |
| Commands | [`pumpkin-commands`](skills/pumpkin-commands/SKILL.md) | Commands with subcommands, aliases, typed and optional arguments, suggestions and per-subcommand permissions |
| Events | [`pumpkin-events`](skills/pumpkin-events/SKILL.md) | Event handlers that edit, cancel or observe (chat, join, block break), with the order handlers really run in |
| Scheduler | [`pumpkin-scheduler`](skills/pumpkin-scheduler/SKILL.md) | Delayed and repeating tasks that can be cancelled, do not start twice and do not linger |
| Storage | [`pumpkin-data-storage`](skills/pumpkin-data-storage/SKILL.md) | Data that survives a restart: files in the plugin's data folder, the file permission and its approval, values kept on players |
| Items | [`pumpkin-items`](skills/pumpkin-items/SKILL.md) | Building, giving, recognising and taking back items: marked custom items, counting and removing, a full inventory |
| World | [`pumpkin-world-blocks`](skills/pumpkin-world-blocks/SKILL.md) | Reading, placing and removing blocks so that server and players agree: positions, update flags, reading back |
| Display | [`pumpkin-scoreboard-display`](skills/pumpkin-scoreboard-display/SKILL.md) | Sidebar scoreboard whose scores are not reset by a rejoin or a restart, title, action bar, and a boss bar that stays and reaches later joiners |
| Player | [`pumpkin-player-state`](skills/pumpkin-player-state/SKILL.md) | Teleporting (a saved position keeps its world), health and hunger, game mode, experience and effects |
| Effects | [`pumpkin-particles-sounds`](skills/pumpkin-particles-sounds/SKILL.md) | Sounds and particles for one player or everyone nearby, stopping sounds, and coloured dust, which needs hand-built extra data |
| Recipes | [`pumpkin-recipes`](skills/pumpkin-recipes/SKILL.md) | Shaped and shapeless crafting recipes, tags as ingredients, a recipe for permitted players only, and what the server accepts but ignores |
| Mobs & AI | [`pumpkin-mobs-ai`](skills/pumpkin-mobs-ai/SKILL.md) | Spawning mobs and steering them, a pet that is still there after a restart, and which AI goals the server really runs |
| Worlds | [`pumpkin-worlds`](skills/pumpkin-worlds/SKILL.md) | A world of the plugin's own (arena, instance): opening and unloading it, border, game rules and time, sending players in and back to where they came from, also after they left the server inside |
| Holograms | [`pumpkin-display-entities`](skills/pumpkin-display-entities/SKILL.md) | Floating text with a live value, floating items that turn, and invisible boxes that take clicks: placed once, found again and repaired after a restart |
| Combat | [`pumpkin-combat`](skills/pumpkin-combat/SKILL.md) | Cancelling and changing damage, PvP that both sides agree to, the player behind an arrow, kills credited to the last attacker, and what a death event cannot do |

Each skill is one `SKILL.md` with a table of what the server really does, excerpts of its template, a checklist, and a record of what was and was not verified. It installs on its own and needs nothing outside its folder.

## How the skills are verified

```mermaid
flowchart LR
  S["<b>Static</b><br>code in the docs is<br>an excerpt of the template"] --> C["<b>Compile</b><br>release build,<br>warnings are errors"]
  C --> R["<b>Server</b><br>loaded into the<br>pinned release"]
  R --> J["<b>Java player</b><br>a test client clicks,<br>types and mines"]
  R --> B["<b>Bedrock player</b><br>a headless client joins,<br>chats, runs commands"]
```

| Layer | Script | What it checks |
|---|---|---|
| Static | `node scripts/check-skills.mjs` | Registry and folders agree, frontmatter, versions against `targets.json`, Rust code blocks are excerpts of the template, skills refer to nothing outside their folder |
| Compile | `node scripts/compile-templates.mjs` | Release build of every template for the WebAssembly target, warnings as errors, locked dependencies |
| Runtime | `node scripts/runtime-check.mjs` | Downloads the pinned server (SHA-256 checked), loads the compiled plugins on a loopback-only test server and judges the run from its log |
| Player | `node scripts/client-check.mjs` | A test client joins the test server and plays: menu clicks, commands in chat, chat messages, mining a block, and reports what it holds and is shown. Needs nightly Rust for the client. Run on Windows x64 and Linux x64 |
| Bedrock player | `node scripts/bedrock-check.mjs` | A headless Bedrock client joins the test server, chats, runs commands and reports what it is sent (chat, score, titles, boss bar, the items of an opened window). It does not click, mine or move. Needs Node.js 24 and its own npm packages (`--install`) |
| Evaluation (local only) | `node scripts/eval-score.mjs` | The same request given to an agent with and without the skills, both graded on a real server. See [`eval/`](eval/README.md) |

The runtime check does not trust the exit code: a Pumpkin server whose plugin failed to load still starts and exits with 0. Some scenarios are negative controls, such as a deliberately broken `.wasm`, that the checker must report as a failure.

The scripts need Node.js 22 or newer and no npm packages; only the Bedrock client in [`verify/bedrock-client/`](verify/bedrock-client) has them. Compiling needs rustup with the stable toolchain and the target above. The runtime check runs on Linux x64 and Windows x64, the platforms `targets.json` pins a server binary for. On Linux the pinned server needs glibc 2.43 or newer (Ubuntu 26.04; it does not start on 24.04). GitHub Actions runs the static and compile layers on every change ([`skills-compile.yml`](.github/workflows/skills-compile.yml)) and the runtime layer when skills, scripts or `verify/` change ([`skills-runtime.yml`](.github/workflows/skills-runtime.yml)). The player layer has its own workflow ([`skills-client.yml`](.github/workflows/skills-client.yml)) that runs weekly, on request, and when the test client changes: a scenario with a player in it fails by itself now and then, so it does not gate every change. The Bedrock layer likewise has [`skills-bedrock.yml`](.github/workflows/skills-bedrock.yml).

**What was not run** is written at the end of every skill, in a table that separates "played by the test client" from `not run`. Nothing here was looked at on a real game client: the checks read what the server sends, not what the screen shows.

## Install

Install straight from this repository with the [skills CLI](https://github.com/vercel-labs/skills). It needs [Node.js](https://nodejs.org) (for `npx`) and no account.

1. In the root of your plugin project, run:

   ```bash
   npx skills add MrPippi/Pumpkin-Plugin-Skills
   ```

2. Choose the skills to install. The CLI detects your AI tools (Claude Code, Codex, Cursor, ...), asks which of them to install for, and whether to symlink (recommended) or copy.
3. Check the result with `npx skills list`.

| Goal | Command |
|------|---------|
| List the available skills | `npx skills add MrPippi/Pumpkin-Plugin-Skills --list` |
| Install one skill | `npx skills add MrPippi/Pumpkin-Plugin-Skills --skill pumpkin-project-setup` |
| Install every skill for given tools without questions | `npx skills add MrPippi/Pumpkin-Plugin-Skills --skill '*' -a claude-code codex -y` |
| Install for all projects (for example `~/.claude/skills/`) | add `-g` to any `add` command |
| Check for updates | `npx skills check` |
| Update installed skills | `npx skills update` |
| Remove a skill | `npx skills remove pumpkin-project-setup` |

Skills do not update themselves. `npx skills check` compares the Git commit recorded in `skills-lock.json` with the newest commit of this repository, not a version number, so any new commit on `main` shows up as an update.

<details>
<summary>Manual installation</summary>

Copy the folders under `skills/` into the folder your AI tool loads skills from:

| Tool | Usual project path |
|------|--------------------|
| Claude Code | `.claude/skills/` |
| OpenAI Codex, Gemini CLI | `.agents/skills/` |
| Cursor | `.cursor/skills/` |
| GitHub Copilot | `.github/skills/` |

```bash
git clone https://github.com/MrPippi/Pumpkin-Plugin-Skills.git
mkdir -p .claude/skills
cp -r Pumpkin-Plugin-Skills/skills/pumpkin-* .claude/skills/   # adjust the target for your tool
```

</details>

> [!NOTE]
> Skill paths differ between tools and versions; check the documentation of yours. Many tools also read `.agents/skills/` as a shared location.

**Your tool does not support Agent Skills?** Point to the skills from its instruction file (`AGENTS.md`, `.cursorrules`, `.github/copilot-instructions.md`, ...):

```markdown
Before writing Pumpkin plugin code, find the matching skill in <skills-folder>/ by the
description at the top of each SKILL.md, follow that SKILL.md, and start from the Cargo project
in its assets/template/ folder.
```

**No AI tool at all?** Copy `skills/<skill>/assets/template/` and build it:

```bash
rustup target add wasm32-wasip3
cargo build --release
```

Requests that match a skill:

```text
"Set up a new Pumpkin plugin that the server actually loads"
"Give new players a starter kit once, also after a restart"
"Show each player's coins on the sidebar and keep them after a restart"
```

## Compatibility

| Item | Supported |
|------|-----------|
| Pumpkin server | Pumpkin 0.3.1 (release `0.3.1+26.4.1-26.70`) |
| Plugin API crate | `pumpkin-plugin-api = "=0.3.0"` (MIT OR Apache-2.0) |
| Compilation target | `wasm32-wasip3` |
| Toolchain | Rust 1.97 or newer (stable) |
| Paper, Spigot, Folia, Bukkit | Not covered. Use [MJP Skills](https://github.com/MrPippi/MJP-Skills), the sister project for Paper (Java) plugins |
| Bedrock clients | Join, chat, commands and received screen packets are run with a headless client; menu clicks, blocks and movement are not run, and nothing was tried with a real Bedrock client |

A plugin built for another API version is refused by the server, so the skills pin one release. Versions are written in one file, [`targets.json`](targets.json); templates, documents and CI must agree with it. Coming from the 0.2.x API? See the upgrade notes in [`pumpkin-project-setup`](skills/pumpkin-project-setup/SKILL.md).

## More

<details>
<summary><b>How an agent uses a skill</b></summary>

1. The agent matches your request to a skill through its description and trigger keywords.
2. It reads that skill's `SKILL.md`: when not to use it, the pinned versions, a table of what the server really does with the consequence of each fact, excerpts of the template, a checklist and the verification status. `examples.md` covers further situations.
3. It starts from the Cargo project in `assets/template/`, which carries the build setup the server needs (the compile target, the pinned API crate, the locked dependencies), and changes it to what you asked for.
4. Anything the skill marks `not run`, `source only` or `unverified` was not tested here; treat it as a starting point.

</details>

<details>
<summary><b>Repository structure</b></summary>

```text
Pumpkin-Plugin-Skills/
├── skills/                       # The skills; the only copy
│   ├── skills-registry.yml       # Index of all 16 skills
│   └── <skill-id>/
│       ├── SKILL.md
│       ├── examples.md           # At least two situations
│       └── assets/template/      # A Cargo project that builds on its own
├── verify/
│   ├── runtime/scenarios.json    # Server scenarios, judged from the server log
│   ├── client/                   # Test client and the scenarios that need a player
│   ├── bedrock-client/           # headless Bedrock client and its scenarios
│   └── fixtures/                 # Test plugins: broken or outdated on purpose, or trying single API calls
├── eval/                         # Evaluation: the same tasks with and without the skills
├── scripts/                      # Static check, template build, runtime check, player check, evaluation, release check
├── targets.json                  # The only place versions are written
├── CHANGELOG.md
└── CLAUDE.md                     # Maintainer rules for AI agents working in this repository (Traditional Chinese)
```

</details>

<details>
<summary><b>Contributing</b></summary>

Contributions are welcome. To add a skill:

1. Create `skills/<id>/` with a Cargo project under `assets/template/` (copy an existing template and change `[package] name`). It belongs to no workspace and has no `path` dependencies; commit its `Cargo.lock`.
2. Write `SKILL.md` and `examples.md` (at least two situations). Aim for under 300 lines in `SKILL.md`. Every `rust` code block must be a contiguous excerpt of a template file; wrong examples are marked `rust,bad`.
3. Add the entry to [`skills/skills-registry.yml`](skills/skills-registry.yml).
4. Add at least one scenario to `verify/runtime/scenarios.json`, and one to `verify/client/scenarios.json` when the behaviour needs a player. A plugin that must fail goes into `verify/fixtures/<name>/`, never into a skill.
5. Run the checks:

   ```bash
   node --test "scripts/tests/*.test.mjs"   # unit tests of the scripts
   node scripts/check-skills.mjs            # static, needs no Rust
   node scripts/compile-templates.mjs       # needs rustup stable and the target above
   node scripts/runtime-check.mjs           # Linux x64 or Windows x64
   node scripts/client-check.mjs --build    # player scenarios; builds the test client (nightly Rust)
   node scripts/bedrock-check.mjs --install  # Bedrock player scenarios; Node.js 24
   ```

6. Add the row to the skill table of every README, update the skill and scenario counts, and describe the change in `CHANGELOG.md`.

API facts come from the source of the pinned `pumpkin-plugin-api` crate or from a run, never from memory. A failing check gets a cause, not a looser check. The full rules are in [`CLAUDE.md`](CLAUDE.md).

</details>

[Evaluation](eval/RESULTS.md) · [Changelog](CHANGELOG.md) · [Maintainer rules](CLAUDE.md)

## License

[MIT](LICENSE) © MrPippi. The templates depend only on `pumpkin-plugin-api` (MIT OR Apache-2.0) and contain no code from the Pumpkin server, which is GPL-3.0.

Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft, and not affiliated with the Pumpkin project.
