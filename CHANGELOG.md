# Changelog

Notable changes to the skills and their verification. Versions of the skill collection are the
`version` of `skills/skills-registry.yml`.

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
