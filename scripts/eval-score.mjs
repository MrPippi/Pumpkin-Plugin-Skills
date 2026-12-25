#!/usr/bin/env node
/**
 * Grades the projects that scripts/eval-generate.mjs collected. Starts no agent and costs nothing.
 *
 *   node scripts/eval-score.mjs <run folder>        writes results.json and summary.md into it
 *   node scripts/eval-score.mjs --self-test         grades the reference solutions; all must pass
 *
 * A run passes when `cargo build --release` in its project produces exactly one plugin for the
 * current target, every static check holds, the server loads it and logs what the task expects,
 * and every player scenario passes. The player scenarios need the test client:
 * node scripts/client-check.mjs --build
 *
 * --self-test builds a known good project per task (the skill's template renamed, or the
 * task's `reference` folder) and grades it with the same checks. A task whose reference fails
 * has a broken grader; fix that before spending agent runs on it. A task's starting project,
 * the unsolved task, must fail.
 */
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { CACHE_DIR, SKILLS_DIR, readTargets, readText, rel } from './lib/repo.mjs';
import { readRegistry } from './lib/registry.mjs';
import { packageName } from './lib/templates.mjs';
import { CARGO_DIR_STAND_IN, CONDITIONS, PLUGIN_NAME, environmentDrift, loadTasks } from './lib/eval.mjs';
import { CLIENT, runClientScenario } from './lib/client-run.mjs';
import { downloadServer, freePort, runServer, serverConfig } from './lib/pumpkin-server.mjs';
import { judge } from './lib/server-log.mjs';

const TARGET_DIR = path.join(CACHE_DIR, 'eval-target');
const BUILD_TIMEOUT_MS = 20 * 60 * 1000;

const sourceFiles = (dir) =>
  fs.readdirSync(dir, { withFileTypes: true, recursive: true })
    .filter((e) => e.isFile() && /\.(rs|toml)$/.test(e.name) && !e.parentPath.split(path.sep).includes('target'))
    .map((e) => path.join(e.parentPath, e.name));

/** Builds the project as its author left it (its own .cargo/config.toml decides the target). */
function build(project, target) {
  const outDir = path.join(TARGET_DIR, target, 'release');
  if (fs.existsSync(outDir)) for (const file of fs.readdirSync(outDir).filter((f) => f.endsWith('.wasm'))) fs.rmSync(path.join(outDir, file));
  if (!fs.existsSync(path.join(project, 'Cargo.toml'))) return { ok: false, detail: 'no Cargo.toml in the project folder' };
  // The agent could not write .cargo/ and was told to use this folder instead. Its files replace
  // those of a .cargo/ the task started with: that folder is what the agent could not change.
  const standIn = path.join(project, CARGO_DIR_STAND_IN);
  if (fs.existsSync(standIn)) fs.cpSync(standIn, path.join(project, '.cargo'), { recursive: true, force: true });
  // Every project is a package named the same and they share one target folder. Cargo takes the
  // output of the project built before for up to date when the sources of this one are older, and
  // would hand over the other project's plugin. Remove the package's output first; the
  // dependencies stay built.
  const env = { ...process.env, CARGO_TARGET_DIR: TARGET_DIR };
  const cleaned = spawnSync('cargo', ['clean', '--release', '-p', packageName(readText(path.join(project, 'Cargo.toml')))], { cwd: project, encoding: 'utf8', env });
  if (cleaned.status !== 0) return { ok: false, detail: `cargo clean failed, the project cannot be built on its own:\n${(cleaned.stderr ?? '').split('\n').slice(0, 4).join('\n')}` };
  const result = spawnSync('cargo', ['build', '--release'], { cwd: project, encoding: 'utf8', timeout: BUILD_TIMEOUT_MS, env });
  if (result.status !== 0) return { ok: false, detail: `cargo build --release failed:\n${(result.stderr ?? '').split('\n').filter((l) => /^(error|warning: unused)/.test(l)).slice(0, 8).join('\n') || result.error?.message}` };
  const built = fs.existsSync(outDir) ? fs.readdirSync(outDir).filter((f) => f.endsWith('.wasm')) : [];
  if (built.length !== 1) return { ok: false, detail: `expected one .wasm for ${target}, found ${built.length} (the build ran, but not for the target the server loads)` };
  return { ok: true, wasm: path.join(outDir, built[0]) };
}

function staticChecks(task, project) {
  const text = sourceFiles(project).map((file) => readText(file)).join('\n');
  return task.static.map((check) => {
    const required = check.require ? new RegExp(check.require, 'm').test(text) : true;
    const forbidden = check.forbid ? new RegExp(check.forbid, 'm').test(text) : false;
    return { id: check.id, ok: required && !forbidden, detail: check.what };
  });
}

async function serverCheck(task, wasm, binary) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), `pumpkin-eval-${task.id}-`));
  try {
    fs.mkdirSync(path.join(dir, 'plugins'));
    fs.copyFileSync(wasm, path.join(dir, 'plugins', path.basename(wasm)));
    fs.writeFileSync(path.join(dir, 'pumpkin.toml'), serverConfig(await freePort()));
    const verdict = judge(await runServer(binary, dir, task.runtime.commands ?? []), task.runtime.expect);
    return { id: 'server', ok: verdict.ok, detail: verdict.problems.map((p) => `${p.kind}: ${p.message}`).join('; ') };
  } finally {
    fs.rmSync(dir, { recursive: true, force: true, maxRetries: 5, retryDelay: 500 });
  }
}

async function playerCheck(scenario, wasm, binary) {
  const fill = (dir) => {
    fs.mkdirSync(dir, { recursive: true });
    fs.copyFileSync(wasm, path.join(dir, path.basename(wasm)));
  };
  const run = await runClientScenario(scenario, fill, binary);
  const missing = (scenario.serverLog ?? []).filter((pattern) => !run.serverLines.some((line) => new RegExp(pattern).test(line)));
  const problems = [...run.problems, ...run.notes, ...missing.map((pattern) => `no server log line matches /${pattern}/`), ...run.clientLines.filter((l) => /^CLIENT FAIL/.test(l))];
  return { id: scenario.id, ok: run.ok && missing.length === 0, detail: problems.join('; ') };
}

async function grade(task, project, targets, binary) {
  const built = build(project, targets.rust.target);
  if (!built.ok) return { pass: false, checks: [{ id: 'build', ok: false, detail: built.detail }] };
  const checks = [{ id: 'build', ok: true, detail: '' }, ...staticChecks(task, project), await serverCheck(task, built.wasm, binary)];
  for (const scenario of task.client) checks.push(await playerCheck(scenario, built.wasm, binary));
  return { pass: checks.every((c) => c.ok), checks };
}

/** A known good project for the task: its `reference` folder, or its skill's template renamed. */
function referenceProject(task, registry) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), `pumpkin-eval-reference-${task.id}-`));
  if (task.reference) {
    fs.cpSync(path.join(task.dir, task.reference), dir, { recursive: true });
    return dir;
  }
  const template = registry.skills.find((skill) => skill.id === task.skill).templates[0];
  fs.cpSync(path.join(SKILLS_DIR, ...template.split('/')), dir, { recursive: true });
  const manifest = path.join(dir, 'Cargo.toml');
  fs.writeFileSync(manifest, readText(manifest).replace(/^name = "[^"]+"/m, `name = "${PLUGIN_NAME}"`));
  for (const file of sourceFiles(path.join(dir, 'src'))) {
    // The minimal task asks for one specific log line; the template logs another
    fs.writeFileSync(file, readText(file).replace('tracing::info!("{} {} loaded", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));', 'tracing::info!("{} is up", env!("CARGO_PKG_NAME"));'));
  }
  return dir;
}

const cell = (runs) => (runs.length ? `${runs.filter((r) => r.pass).length}/${runs.length}` : '-');

function summary(results, title) {
  const lines = [`## ${title}`, '', '| Task | Skill | With skills | Without skills |', '|---|---|---|---|'];
  for (const task of [...new Set(results.map((r) => r.task))]) {
    const of = (condition) => results.filter((r) => r.task === task && r.condition === condition && !r.contaminated?.length);
    lines.push(`| \`${task}\` | \`${results.find((r) => r.task === task).skill}\` | ${cell(of('skills'))} | ${cell(of('none'))} |`);
  }
  const excluded = results.filter((r) => r.contaminated?.length);
  if (excluded.length) lines.push('', `Not counted (something other than the skills differed): ${excluded.map((r) => `${r.task}-${r.condition}-${r.repeat}`).join(', ')}`);
  lines.push('', '### Failed checks', '');
  const failed = results.flatMap((r) => r.checks.filter((c) => !c.ok).map((c) => `- \`${r.task}-${r.condition}-${r.repeat}\` ${c.id}: ${c.detail.replace(/\s+/g, ' ').slice(0, 300)}`));
  lines.push(...(failed.length ? failed : ['None.']));
  return `${lines.join('\n')}\n`;
}

async function main() {
  const args = process.argv.slice(2);
  const targets = readTargets();
  const registry = readRegistry();
  const tasks = loadTasks([], registry.skills.map((skill) => skill.id));
  if (tasks.some((task) => task.client.length) && !fs.existsSync(CLIENT)) throw new Error(`${rel(CLIENT)} is missing. Run: node scripts/client-check.mjs --build`);
  const binary = await downloadServer(targets, path.join(CACHE_DIR, 'server', targets.pumpkin.release));

  if (args.includes('--self-test')) {
    const results = [];
    for (const task of tasks) {
      const project = referenceProject(task, registry);
      try {
        const graded = await grade(task, project, targets, binary);
        results.push({ task: task.id, skill: task.skill, condition: 'skills', repeat: 1, ...graded });
        console.log(`${graded.pass ? 'PASS' : 'FAIL'}  reference of ${task.id}`);
        for (const check of graded.checks) console.log(`      ${check.ok ? 'ok  ' : 'FAIL'} ${check.id}${check.ok ? '' : `: ${check.detail}`}`);
      } finally {
        fs.rmSync(project, { recursive: true, force: true, maxRetries: 5, retryDelay: 500 });
      }
      if (task.workspace) {
        // The starting project is the unsolved task: a grader that passes it checks nothing
        const start = await grade(task, path.join(task.dir, task.workspace), targets, binary);
        results.push({ task: task.id, skill: task.skill, condition: 'none', repeat: 1, pass: !start.pass, checks: [] });
        console.log(`${start.pass ? 'FAIL' : 'PASS'}  starting project of ${task.id} is ${start.pass ? 'accepted, the grader is too weak' : `rejected (${start.checks.filter((c) => !c.ok).map((c) => c.id).join(', ')})`}`);
      }
    }
    if (results.some((r) => !r.pass)) process.exit(1);
    return;
  }

  const out = args.find((arg) => !arg.startsWith('--'));
  if (!out || !fs.existsSync(out)) throw new Error('usage: node scripts/eval-score.mjs <run folder> | --self-test');
  const results = [];
  for (const task of tasks) {
    const taskDir = path.join(out, task.id);
    if (!fs.existsSync(taskDir)) continue;
    for (const run of fs.readdirSync(taskDir).sort()) {
      const dir = path.join(taskDir, run);
      const meta = JSON.parse(readText(path.join(dir, 'meta.json')));
      if (!CONDITIONS.includes(meta.condition)) throw new Error(`${dir}: unknown condition ${meta.condition}`);
      const graded = meta.error
        ? { pass: false, checks: [{ id: 'agent', ok: false, detail: meta.error }] }
        : await grade(task, path.join(dir, 'project'), targets, binary);
      results.push({ task: task.id, skill: task.skill, condition: meta.condition, repeat: meta.repeat, model: meta.model, contaminated: meta.contaminated ?? [], environment: meta.environment ?? null, skillsUsed: meta.session?.skillsUsed ?? [], ...graded });
      console.log(`${graded.pass ? 'PASS' : 'FAIL'}  ${task.id}-${run}${meta.contaminated?.length ? ' (contaminated, not counted)' : ''}`);
    }
  }
  const drifted = environmentDrift(results.map((r) => ({ name: `${r.task}-${r.condition}-${r.repeat}`, environment: r.environment })));
  for (const r of results) if (drifted.includes(`${r.task}-${r.condition}-${r.repeat}`)) r.contaminated = [...r.contaminated, 'its built-in skills, plugins or tools differ from the other runs'];
  fs.writeFileSync(path.join(out, 'results.json'), `${JSON.stringify(results, null, 2)}\n`);
  const text = summary(results, `Pumpkin ${targets.pumpkin.release}, model ${results[0]?.model ?? 'unknown'}`);
  fs.writeFileSync(path.join(out, 'summary.md'), text);
  console.log(`\n${text}`);
}

main().catch((error) => {
  console.error(error.message);
  process.exit(1);
});
