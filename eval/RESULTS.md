# Evaluation results

No agent runs have been made yet.

What exists so far (2026-12-24, Pumpkin `0.3.0+26.4-26.70`, Windows x64):

- `node scripts/eval-score.mjs --self-test`: the graders accept the reference solution of all three
  tasks and reject the unsolved starting project of `upgrade-from-0-2`.
- `node scripts/eval-generate.mjs --dry-run`: 18 sessions planned (3 tasks, 2 conditions, 3 repeats,
  Sonnet). The generator has never started an agent, so its `claude` flags and its reading of the
  transcript are untested.

Results are added here as they are, including runs that fail and tasks on which the skills make no
difference.
