# Pumpkin Plugin Skills

English | [繁體中文](README.zh-TW.md)

Agent Skills for writing plugins for [Pumpkin](https://github.com/Pumpkin-MC/Pumpkin), the Minecraft
server written in Rust. Pumpkin plugins are Rust crates compiled to WebAssembly components.

> **Unofficial.** This project is not affiliated with or endorsed by the Pumpkin project, Mojang or
> Microsoft. Pumpkin is in early development and its plugin API changes between releases.

The skills use the open `SKILL.md` format, so they work with any coding agent that supports it
(Claude Code, Codex, Cursor, GitHub Copilot, Gemini CLI and others).

## Why these skills

They do not retell the official documentation and they do not teach Rust. Their value is that **every
template is compiled and loaded into a real Pumpkin server** before it is published:

- A template is a real Cargo project inside the skill, not code pasted into Markdown. What you copy is what was built.
- The Rust shown in a `SKILL.md` must be an exact excerpt of that template; a script compares them.
- Versions are written in one file, [`targets.json`](targets.json); templates, documents and CI must agree with it.

## Supported versions

| Item | Version |
|---|---|
| Pumpkin server | Pumpkin 0.3.0 (release `0.3.0+26.4-26.70`) |
| Plugin API crate | `pumpkin-plugin-api = "=0.3.0"` |
| Compilation target | `wasm32-wasip3` |
| Toolchain | Rust 1.97 or newer (stable) |

A plugin built for another API version is refused by the server, so the skills pin one release.

## Skills

| Skill | What it does |
|---|---|
| [`pumpkin-project-setup`](skills/pumpkin-project-setup/SKILL.md) | A minimal plugin project that compiles and loads, a table of load failures with causes and fixes, and upgrade notes from the 0.2.x API |
| [`pumpkin-menu-gui`](skills/pumpkin-menu-gui/SKILL.md) | Chest menus with buttons (shop, pages, confirmation dialog) that handle only their own clicks, cannot be robbed and never charge twice |
| [`pumpkin-commands`](skills/pumpkin-commands/SKILL.md) | Commands with subcommands, aliases, typed and optional arguments, suggestions and per-subcommand permissions |
| [`pumpkin-events`](skills/pumpkin-events/SKILL.md) | Event handlers that edit, cancel or observe (chat, join, block break), with the order handlers really run in |
| [`pumpkin-scheduler`](skills/pumpkin-scheduler/SKILL.md) | Delayed and repeating tasks that can be cancelled, do not start twice and do not linger |
| [`pumpkin-data-storage`](skills/pumpkin-data-storage/SKILL.md) | Data that survives a restart: files in the plugin's data folder, the file permission and its approval, values kept on players |
| [`pumpkin-items`](skills/pumpkin-items/SKILL.md) | Building, giving, recognising and taking back items: marked custom items, counting and removing, a full inventory |
| [`pumpkin-world-blocks`](skills/pumpkin-world-blocks/SKILL.md) | Reading, placing and removing blocks so that server and players agree: positions, update flags, reading back |
| [`pumpkin-scoreboard-display`](skills/pumpkin-scoreboard-display/SKILL.md) | Sidebar scoreboard that is restored after restarts, title, action bar, and a boss bar that stays and reaches later joiners |
| [`pumpkin-player-state`](skills/pumpkin-player-state/SKILL.md) | Teleporting (a saved position keeps its world), health and hunger, game mode, experience and effects |

More skills (data storage, sandbox permissions) are planned and will be
listed here once they pass the same checks.

## Install

With the [`skills`](https://github.com/vercel-labs/skills) CLI:

```sh
# list what the repository offers
npx skills add MrPippi/Pumpkin-Plugin-Skills --list

# install one skill
npx skills add MrPippi/Pumpkin-Plugin-Skills --skill pumpkin-project-setup
```

Or copy a folder from `skills/` into your agent's skills folder (for Claude Code: `.claude/skills/`).
Each skill is self-contained: it needs nothing outside its own folder.

To use a template without an agent, copy `skills/<skill>/assets/template/` and build it:

```sh
rustup target add wasm32-wasip3
cargo build --release
```

## How the skills are verified

| Layer | Script | What it checks |
|---|---|---|
| Static | `node scripts/check-skills.mjs` | Registry and folders agree, frontmatter, versions against `targets.json`, Rust code blocks are excerpts of the template, skills refer to nothing outside their folder |
| Compile | `node scripts/compile-templates.mjs` | Release build of every template for the WebAssembly target, warnings as errors, locked dependencies |
| Runtime | `node scripts/runtime-check.mjs` | Downloads the pinned server (SHA-256 checked), loads the compiled plugins on a loopback-only test server and judges the run from its log |
| Player (local only) | `node scripts/client-check.mjs` | A test client joins the test server and plays: menu clicks, commands in chat, chat messages, mining a block. Needs nightly Rust for the client, so it is not part of CI |

The runtime check does not trust the exit code: a Pumpkin server whose plugin failed to load still
starts and exits with 0. One scenario is a negative control with a deliberately broken `.wasm` that the
checker must report as a failure.

The scripts need Node.js 22 or newer and no npm packages. Compiling needs rustup with the stable
toolchain and the target above. The runtime check runs on Linux x64 and Windows x64, the platforms
`targets.json` pins a server binary for. Both run in GitHub Actions on every change
([`skills-compile.yml`](.github/workflows/skills-compile.yml),
[`skills-runtime.yml`](.github/workflows/skills-runtime.yml)).

A third layer, comparing what an agent writes with and without a skill, is planned.

## Evaluation

[`eval/`](eval/README.md) measures whether the skills change what an AI coding agent produces: the same
request with and without the skills, graded on a real server. Results, when there are any, are in
[`eval/RESULTS.md`](eval/RESULTS.md).

## Related

- [MJP Skills](https://github.com/MrPippi/MJP-Skills): the sister project for Paper (Java) plugins. Use it, not this one, for Paper, Spigot or Folia.

## License

[MIT](LICENSE). The templates depend only on `pumpkin-plugin-api` (MIT OR Apache-2.0) and contain no
code from the Pumpkin server, which is GPL-3.0.
