# Evaluation results

No result yet. Three trials of two sessions each were made to get the setup working; the third
shows that it works. Two sessions are not a measurement.

## Trial of 2026-12-24 (not a result)

`node scripts/eval-generate.mjs --tasks minimal-plugin --repeat 1`, Sonnet, Windows x64, Claude Code
2.1.358. Two sessions, about 0.15 USD in total. Neither produced a plugin, for reasons that lie in the
setup and not in the agent or the skills:

| Run | What happened |
|---|---|
| `minimal-plugin-skills-1` | Invoked `pumpkin-project-setup`, wrote `Cargo.toml` and `src/lib.rs`, then stopped: Claude Code refused to write `.cargo/config.toml` as a sensitive file, and `cp` is not `cargo`. |
| `minimal-plugin-none-1` | Tried `gh` and `curl` to read the plugin API, was refused (only `cargo` is allowed), wrote nothing and said it would not guess. |

What it did confirm: the `claude` flags work, user plugins, hooks and MCP servers were not loaded, the
skills were visible only in the `skills` condition, and the transcript is read correctly.

## Trial of 2026-12-24, second (not a result)

Same command after allowing web search and fetch in both conditions and adding allow rules for
`.cargo/`. Two sessions, about 0.27 USD. Web access worked and no run was contaminated, but Claude Code
still refused to write `.cargo/config.toml` in both conditions, so both failed the build check for the
same reason. The run without skills had chosen `wasm32-wasip2`, which the server does not load. <!-- not-current -->

After this trial the `.cargo/` stand-in folder described in `README.md` was added.

## Trial of 2026-12-25, third (the setup works; not a result)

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
