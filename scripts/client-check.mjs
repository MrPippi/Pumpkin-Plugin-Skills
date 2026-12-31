#!/usr/bin/env node
/**
 * Runs the scenarios that need a player: a test client joins a real Pumpkin server and clicks.
 *
 *   node scripts/compile-templates.mjs
 *   node scripts/client-check.mjs --build            builds verify/client first (needs its nightly toolchain)
 *   node scripts/client-check.mjs [--logs] [scenario ...]
 *   node scripts/client-check.mjs --part=2/6       every sixth scenario, from the second; CI runs the parts side by side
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
import { CLIENT, CLIENT_TARGET, partOf, reportResults, runClientScenario, selectScenarios } from './lib/client-run.mjs';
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
  return selectScenarios(scenarios, only, registry.skills.map((skill) => skill.id), rel(SCENARIOS_PATH), (s, at) => {
    if (typeof s.client !== 'string') throw at('"client" must name a scenario of verify/client');
  });
}

async function main() {
  const args = process.argv.slice(2);
  const flags = args.filter((arg) => arg.startsWith('--'));
  const unknown = flags.filter((flag) => !['--build', '--logs'].includes(flag) && !flag.startsWith('--part='));
  if (unknown.length) throw new Error(`Unknown argument(s): ${unknown.join(', ')}`);
  const targets = readTargets();
  pinnedServer(targets);
  const registry = readRegistry();
  const selected = loadScenarios(args.filter((arg) => !arg.startsWith('--')), registry);
  const part = flags.find((flag) => flag.startsWith('--part='))?.slice('--part='.length);
  const scenarios = part ? partOf(selected, part) : selected;
  if (part) console.log(`part ${part}: ${scenarios.length} of ${selected.length} scenarios`);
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
  reportResults(results, flags.includes('--logs'));
  if (results.some((r) => !r.ok)) process.exitCode = 1;
}

main().catch((error) => {
  console.error(error.message);
  process.exit(1);
});
