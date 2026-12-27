<div align="center">

# Pumpkin Plugin Skills

**Compiled and server-tested Agent Skills for Pumpkin plugin development**

Rust plugins built as WebAssembly components for [Pumpkin](https://github.com/Pumpkin-MC/Pumpkin), for any AI coding tool that reads `SKILL.md`

[![Pumpkin 0.3.0](https://img.shields.io/badge/Pumpkin-0.3.0-e67e22)](https://github.com/Pumpkin-MC/Pumpkin)
[![Rust 1.97+](https://img.shields.io/badge/Rust-1.97%2B-orange)](https://www.rust-lang.org)
[![Skills](https://img.shields.io/badge/skills-10-blue)](#skill-catalog)
[![Agent Skills](https://img.shields.io/badge/format-Agent%20Skills-8a63d2)](https://agentskills.io)
[![Skills compile](https://github.com/MrPippi/Pumpkin-Plugin-Skills/actions/workflows/skills-compile.yml/badge.svg)](https://github.com/MrPippi/Pumpkin-Plugin-Skills/actions/workflows/skills-compile.yml)
[![Skills runtime](https://github.com/MrPippi/Pumpkin-Plugin-Skills/actions/workflows/skills-runtime.yml/badge.svg)](https://github.com/MrPippi/Pumpkin-Plugin-Skills/actions/workflows/skills-runtime.yml)
[![License: MIT](https://img.shields.io/github/license/MrPippi/Pumpkin-Plugin-Skills)](LICENSE)

[**Skill catalog**](#skill-catalog) · [**Evaluation**](eval/RESULTS.md) · [**Changelog**](CHANGELOG.md)

English · [繁體中文](README.zh-TW.md)

</div>

---

Pumpkin Plugin Skills gives AI coding tools a checked way to write plugins for Pumpkin, the Minecraft server written in Rust: the build setup the server accepts, the calls of the plugin API as they really behave, and the mistakes the API does not report. In our own small evaluation the skills supplied what an agent cannot reliably find on its own, the build setup: without them 11 of 18 projects were configured for a compile target the server does not load, and 9 of 21 in a later run on other tasks. Once both sides were told the target, the agent without skills wrote working plugins too, at about twice the turns and cost. Method, numbers and limits are in [`eval/`](eval/RESULTS.md).

Each skill is one `SKILL.md` with a table of what the server really does, excerpts of a template, a checklist and a record of what was and was not verified. The template is a complete Cargo project that ships inside the skill.

> [!NOTE]
> **Unofficial.** This project is not affiliated with or endorsed by the Pumpkin project, Mojang or Microsoft. Pumpkin is in early development and its plugin API changes between releases, so the skills pin one release.

## Highlights

- **Compiled**: CI builds every template for the WebAssembly target on each change, with warnings as errors and locked dependencies.
- **Run on a real server**: every compiled plugin is loaded into the pinned Pumpkin release and judged from the server log; scenarios are in [`verify/runtime/`](verify/runtime).
- **Played by a test client**: behaviour that needs a player (menu clicks, commands in chat, mining, what the player holds and is shown) is played by a client that joins the test server; scenarios are in [`verify/client/`](verify/client).
- **The code you read is the code that was built**: Rust in a `SKILL.md` must be an exact excerpt of the skill's template; a script compares them.
- **Honest about what was not run**: every skill ends with a verification table that separates "played by the test client" from `not run`.
- **Any tool**: the open [Agent Skills](https://agentskills.io) format works with Claude Code, OpenAI Codex, Cursor, GitHub Copilot, Gemini CLI and others.
- **Self-contained**: each skill installs on its own and needs nothing outside its folder.

## Table of contents

- [Quick start](#quick-start)
- [Skill catalog](#skill-catalog)
- [How it works](#how-it-works)
- [Compatibility](#compatibility)
- [How the skills are verified](#how-the-skills-are-verified)
- [Repository structure](#repository-structure)
- [Contributing](#contributing)
- [License](#license)

---

## Quick start

### 1. Install the skills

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

### 2. Describe what you need

Say what you want in plain words. The tool matches your request against the description and trigger keywords of each skill:

```text
"Set up a new Pumpkin plugin that the server actually loads"
"Add a /shop command that opens a chest menu where nothing can be taken out"
"Give new players a starter kit once, also after a restart"
"Show each player's coins on the sidebar and keep them after a restart"
```

---

## Skill catalog

10 skills, all compiled for `wasm32-wasip3` and run on Pumpkin 0.3.0. The machine-readable index is [`skills/skills-registry.yml`](skills/skills-registry.yml).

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
| Display | [`pumpkin-scoreboard-display`](skills/pumpkin-scoreboard-display/SKILL.md) | Sidebar scoreboard that is restored after restarts, title, action bar, and a boss bar that stays and reaches later joiners |
| Player | [`pumpkin-player-state`](skills/pumpkin-player-state/SKILL.md) | Teleporting (a saved position keeps its world), health and hunger, game mode, experience and effects |

---

## How it works

```text
Your request ──▶ skill description ──▶ SKILL.md ──▶ assets/template/ ──▶ Generated plugin
                 (trigger keywords)     (what the      (Cargo.toml, Cargo.lock,
                                        server does,   .cargo/config.toml, src/:
                                        excerpts,      a project that was compiled
                                        checklist)     and run on the server)
```

1. The agent matches your request to a skill through its description and trigger keywords.
2. It reads that skill's `SKILL.md`: when not to use it, the pinned versions, a table of what the server really does with the consequence of each fact, excerpts of the template, a checklist and the verification status. `examples.md` covers further situations.
3. It starts from the Cargo project in `assets/template/`, which carries the build setup the server needs (the compile target, the pinned API crate, the locked dependencies), and changes it to what you asked for.
4. Anything the skill marks `not run`, `source only` or `unverified` was not tested here; treat it as a starting point.

---

## Compatibility

| Item | Supported |
|------|-----------|
| Pumpkin server | Pumpkin 0.3.0 (release `0.3.0+26.4-26.70`) |
| Plugin API crate | `pumpkin-plugin-api = "=0.3.0"` (MIT OR Apache-2.0) |
| Compilation target | `wasm32-wasip3` |
| Toolchain | Rust 1.97 or newer (stable) |
| Paper, Spigot, Folia, Bukkit | Not covered. Use [MJP Skills](https://github.com/MrPippi/MJP-Skills), the sister project for Paper (Java) plugins |
| Bedrock clients | Join, chat, commands and received screen packets are run with a headless client; menu clicks, blocks and movement are not run, and nothing was tried with a real Bedrock client |

A plugin built for another API version is refused by the server, so the skills pin one release. Versions are written in one file, [`targets.json`](targets.json); templates, documents and CI must agree with it. Coming from the 0.2.x API? See the upgrade notes in [`pumpkin-project-setup`](skills/pumpkin-project-setup/SKILL.md).

---

## How the skills are verified

| Layer | Script | What it checks |
|---|---|---|
| Static | `node scripts/check-skills.mjs` | Registry and folders agree, frontmatter, versions against `targets.json`, Rust code blocks are excerpts of the template, skills refer to nothing outside their folder |
| Compile | `node scripts/compile-templates.mjs` | Release build of every template for the WebAssembly target, warnings as errors, locked dependencies |
| Runtime | `node scripts/runtime-check.mjs` | Downloads the pinned server (SHA-256 checked), loads the compiled plugins on a loopback-only test server and judges the run from its log |
| Player | `node scripts/client-check.mjs` | A test client joins the test server and plays: menu clicks, commands in chat, chat messages, mining a block, and reports what it holds and is shown. Needs nightly Rust for the client. Run on Windows x64 and Linux x64 |
| Bedrock player | `node scripts/bedrock-check.mjs` | A headless Bedrock client joins the test server, chats, runs commands and reports what it is sent (chat, score, titles, boss bar, the items of an opened window). It does not click, mine or move. Needs Node.js 24 and its own npm packages (`--install`) |
| Evaluation (local only) | `node scripts/eval-score.mjs` | The same request given to an agent with and without the skills, both graded on a real server. See [`eval/`](eval/README.md) |

The runtime check does not trust the exit code: a Pumpkin server whose plugin failed to load still starts and exits with 0. Some scenarios are negative controls, such as a deliberately broken `.wasm`, that the checker must report as a failure.

The scripts need Node.js 22 or newer and no npm packages; only the Bedrock client in [`verify/bedrock-client/`](verify/bedrock-client) has them. Compiling needs rustup with the stable toolchain and the target above. The runtime check runs on Linux x64 and Windows x64, the platforms `targets.json` pins a server binary for. The first three layers run in GitHub Actions on every change ([`skills-compile.yml`](.github/workflows/skills-compile.yml), [`skills-runtime.yml`](.github/workflows/skills-runtime.yml)). The player layer has its own workflow ([`skills-client.yml`](.github/workflows/skills-client.yml)) that runs weekly, on request, and when the test client changes: a scenario with a player in it fails by itself now and then, so it does not gate every change. The Bedrock layer likewise has [`skills-bedrock.yml`](.github/workflows/skills-bedrock.yml).

---

## Repository structure

```text
Pumpkin-Plugin-Skills/
├── skills/                       # The skills; the only copy
│   ├── skills-registry.yml       # Index of all 10 skills
│   └── <skill-id>/
│       ├── SKILL.md
│       ├── examples.md           # At least two situations
│       └── assets/template/      # A Cargo project that builds on its own
├── verify/
│   ├── runtime/scenarios.json    # Server scenarios, judged from the server log
│   ├── client/                   # Test client and the scenarios that need a player
│   ├── bedrock-client/           # headless Bedrock client and its scenarios
│   └── fixtures/                 # Plugins that are broken or outdated on purpose (negative controls)
├── eval/                         # Evaluation: the same tasks with and without the skills
├── scripts/                      # Static check, template build, runtime check, player check, evaluation
├── targets.json                  # The only place versions are written
├── CHANGELOG.md
└── CLAUDE.md                     # Maintainer rules for AI agents working in this repository (Traditional Chinese)
```

---

## Contributing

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

6. Add the row to the skill table of both READMEs, update the skill count, and describe the change in `CHANGELOG.md`.

API facts come from the source of the pinned `pumpkin-plugin-api` crate or from a run, never from memory. A failing check gets a cause, not a looser check. The full rules are in [`CLAUDE.md`](CLAUDE.md).

---

## License

[MIT](LICENSE) © MrPippi. The templates depend only on `pumpkin-plugin-api` (MIT OR Apache-2.0) and contain no code from the Pumpkin server, which is GPL-3.0.

Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft, and not affiliated with the Pumpkin project.
