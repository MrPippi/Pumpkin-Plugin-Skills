#!/usr/bin/env node
/**
 * Runs the scenarios that need a player: a test client joins a real Pumpkin server and clicks.
 *
 *   node scripts/compile-templates.mjs
 *   node scripts/client-check.mjs --build            builds verify/client first (needs its nightly toolchain)
 *   node scripts/client-check.mjs [--logs] [scenario ...]
 *
 * Each scenario in verify/client/scenarios.json runs on a new loopback-only server in offline
 * mode. Once the client reports that it spawned, the script sends the scenario's `setup`
 * console commands (each with the pattern of the console's answer, see sendSetup); the client then plays the scenario named in `client` and exits with 0 when
 * every step held. `"expect": "fail"` marks a negative control: it passes only when the client
 * fails and its output matches `output`.
 *
 * The client needs nightly Rust. In CI this runs in its own workflow (skills-client.yml): weekly,
 * on request and when the client changes, not on every change of a skill.
 */
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { CACHE_DIR, REPO_ROOT, readTargets, readText, rel } from './lib/repo.mjs';
import { readRegistry } from './lib/registry.mjs';
import { listFixtures, listTemplates } from './lib/templates.mjs';
import { installPlugins } from './lib/plugins-dir.mjs';
import { CLIENT, CLIENT_TARGET, runClientScenario } from './lib/client-run.mjs';
import { downloadServer, pinnedServer } from './lib/pumpkin-server.mjs';

const CLIENT_DIR = path.join(REPO_ROOT, 'verify', 'client');
const SCENARIOS_PATH = path.join(CLIENT_DIR, 'scenarios.json');

const capture = (command, args) => {
  const result = spawnSync(command, args, { encoding: 'utf8' });
  if (result.status !== 0) throw new Error(`${command} ${args.join(' ')} failed: ${(result.stderr || result.error?.message || '').trim()}`);
  return result.stdout.trim();
};

/**
 * Builds the client with the stable `cargo` and the nightly `rustc` named in
 * verify/client/rust-toolchain.toml. The nightly's own `cargo` stopped making progress on the
 * machine this was developed on, so it is not used. `RUSTUP_TOOLCHAIN` is removed because the
 * build script of azalea reads it to decide whether the compiler is a nightly.
 */
function buildClient() {
  const channel = readText(path.join(CLIENT_DIR, 'rust-toolchain.toml')).match(/^channel\s*=\s*"([^"]+)"/m)?.[1];
  if (!channel) throw new Error('verify/client/rust-toolchain.toml names no channel');
  capture('rustup', ['toolchain', 'install', channel, '--profile', 'minimal']);
  const rustc = capture('rustup', ['which', 'rustc', '--toolchain', channel]);
  const cargo = capture('rustup', ['which', 'cargo', '--toolchain', 'stable']);
  const { RUSTUP_TOOLCHAIN: _dropped, ...env } = process.env;
  const result = spawnSync(cargo, ['build', '--release', '--locked'], {
    cwd: CLIENT_DIR,
    stdio: 'inherit',
    env: { ...env, RUSTC: rustc, CARGO_TARGET_DIR: CLIENT_TARGET, PATH: `${path.dirname(rustc)}${path.delimiter}${env.PATH ?? env.Path ?? ''}` },
  });
  if (result.status !== 0) throw new Error('building verify/client failed');
}

function loadScenarios(only, registry) {
  const { scenarios } = JSON.parse(readText(SCENARIOS_PATH));
  const skillIds = registry.skills.map((skill) => skill.id);
  for (const s of scenarios) {
    const at = (message) => new Error(`${rel(SCENARIOS_PATH)}: scenario ${JSON.stringify(s.id)}: ${message}`);
    if (!/^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(s.id ?? '')) throw at('id must be lowercase words joined by hyphens');
    if (!Array.isArray(s.plugins)) throw at('"plugins" must be a list');
    if (typeof s.client !== 'string') throw at('"client" must name a scenario of verify/client');
    if ((s.setup ?? []).some((step) => typeof step.command !== 'string' || typeof step.ack !== 'string')) throw at('"setup" entries are {"command", "ack"}');
    if (!['pass', 'fail'].includes(s.expect)) throw at('"expect" must be "pass" or "fail"');
    if (!s.skills?.length || s.skills.some((id) => !skillIds.includes(id))) throw at(`"skills" must name registered skills (got ${JSON.stringify(s.skills)})`);
  }
  const ids = scenarios.map((s) => s.id);
  const duplicate = ids.find((id, i) => ids.indexOf(id) !== i);
  if (duplicate) throw new Error(`${rel(SCENARIOS_PATH)}: scenario "${duplicate}" is listed twice`);
  const unknown = only.filter((id) => !ids.includes(id));
  if (unknown.length) throw new Error(`Unknown scenario(s): ${unknown.join(', ')}. Known: ${ids.join(', ')}`);
  return scenarios.filter((s) => only.length === 0 || only.includes(s.id));
}

async function main() {
  const args = process.argv.slice(2);
  const flags = args.filter((arg) => arg.startsWith('--'));
  const targets = readTargets();
  pinnedServer(targets);
  const registry = readRegistry();
  const scenarios = loadScenarios(args.filter((arg) => !arg.startsWith('--')), registry);
  if (flags.includes('--build')) buildClient();
  if (!fs.existsSync(CLIENT)) throw new Error(`${rel(CLIENT)} is missing. Run: node scripts/client-check.mjs --build`);
  const projects = { templates: listTemplates(registry, targets), fixtures: listFixtures(targets) };
  const binary = await downloadServer(targets, path.join(CACHE_DIR, 'server', targets.pumpkin.release));

  const results = [];
  for (const scenario of scenarios) {
    console.log(`running ${scenario.id} ...`);
    results.push(await runClientScenario(scenario, (dir) => installPlugins(scenario, projects, dir), binary));
  }
  console.log(`\nPumpkin ${targets.pumpkin.release} with the test client (${rel(CLIENT)})`);
  for (const r of results) {
    console.log(`${r.ok ? 'PASS' : 'FAIL'}  ${r.scenario.id} (${r.scenario.skills.join(', ')})${r.scenario.expect === 'fail' ? ' [negative control]' : ''}`);
    for (const line of r.clientLines.filter((l) => /^CLIENT (?!SPAWNED|READY|PASS)/.test(l))) console.log(`      ${line}`);
    for (const problem of r.problems) console.log(`      problem: ${problem}`);
    for (const n of r.notes) console.log(`      note: ${n}`);
  }
  for (const r of results.filter((x) => flags.includes('--logs') || !x.ok)) {
    console.log(`\n----- ${r.scenario.id}: client -----\n${r.clientLines.join('\n')}\n----- ${r.scenario.id}: server -----\n${r.serverLines.join('\n')}\n----- end -----`);
  }
  if (results.some((r) => !r.ok)) process.exit(1);
}

main().catch((error) => {
  console.error(error.message);
  process.exit(1);
});
