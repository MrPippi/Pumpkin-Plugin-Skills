# Changelog

Notable changes to the skills and their verification. Versions of the skill collection are the
`version` of `skills/skills-registry.yml`.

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
