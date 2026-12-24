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
 * Local only for now: the client needs nightly Rust, and it is not part of the CI workflows.
 */
import { spawn, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { CACHE_DIR, REPO_ROOT, readTargets, readText, rel } from './lib/repo.mjs';
import { readRegistry } from './lib/registry.mjs';
import { listFixtures, listTemplates } from './lib/templates.mjs';
import { installPlugins } from './lib/plugins-dir.mjs';
import { downloadServer, freePort, pinnedServer, serverConfig, START_TIMEOUT_MS, STOP_TIMEOUT_MS } from './lib/pumpkin-server.mjs';
import { STARTED, toLines } from './lib/server-log.mjs';

const CLIENT_DIR = path.join(REPO_ROOT, 'verify', 'client');
const SCENARIOS_PATH = path.join(CLIENT_DIR, 'scenarios.json');
const CLIENT_TARGET = path.join(CACHE_DIR, 'client-target');
const CLIENT = path.join(CLIENT_TARGET, 'release', process.platform === 'win32' ? 'probe-client.exe' : 'probe-client');
const CLIENT_TIMEOUT_MS = 120_000;
const SPAWNED = /^CLIENT SPAWNED$/m;
const READY_WORD = 'probe-ready';
const SETUP_ATTEMPTS = 5;
const SETUP_ACK_MS = 2_000;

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

const waitUntil = (test, ms) =>
  new Promise((resolve) => {
    const started = Date.now();
    const timer = setInterval(() => {
      const done = test();
      if (done || Date.now() - started > ms) {
        clearInterval(timer);
        resolve(Boolean(done));
      }
    }, 50);
  });

/**
 * Sends the setup commands in order. A command the console does not answer with its `ack`
 * pattern is sent again: right after the client spawns, a command that targets the player can
 * find no player yet and then does nothing, without any message. Named groups of an `ack`
 * fill `{name}` placeholders in the commands after it, so a later command can name the exact
 * block an earlier one placed instead of a position relative to a player who may have moved.
 */
async function sendSetup(setup, server, output) {
  const notes = [];
  let known = {};
  for (const step of setup) {
    const command = step.command.replace(/\{(\w+)\}/g, (whole, name) => known[name] ?? whole);
    const pattern = new RegExp(step.ack);
    let answer = null;
    for (let attempt = 1; attempt <= SETUP_ATTEMPTS && !answer; attempt += 1) {
      const sent = output().length;
      server.stdin.write(`${command}\n`);
      await waitUntil(() => (answer = toLines(output().slice(sent)).map((line) => line.match(pattern)).find(Boolean) ?? null), SETUP_ACK_MS);
      if (answer && attempt > 1) notes.push(`"${command}" was answered on attempt ${attempt}`);
    }
    if (!answer) notes.push(`"${command}" was never answered with /${step.ack}/`);
    known = { ...known, ...(answer?.groups ?? {}) };
  }
  return notes;
}

async function runScenario(scenario, projects, binary) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), `pumpkin-client-${scenario.id}-`));
  const port = await freePort();
  installPlugins(scenario, projects, path.join(dir, 'plugins'));
  fs.writeFileSync(path.join(dir, 'pumpkin.toml'), serverConfig(port, { offlineClients: true }));

  let serverOut = '';
  let clientOut = '';
  let clientCode = null;
  let client = null;
  let note = null;
  const notes = [];
  const server = spawn(binary, [], { cwd: dir, stdio: ['pipe', 'pipe', 'pipe'] });
  server.stdout.on('data', (chunk) => (serverOut += chunk));
  server.stderr.on('data', (chunk) => (serverOut += chunk));
  server.stdin.on('error', () => {});
  const serverExit = new Promise((resolve) => server.once('close', resolve));
  try {
    if (!(await waitUntil(() => STARTED.test(serverOut) || server.exitCode !== null, START_TIMEOUT_MS)) || server.exitCode !== null) {
      note = 'the server did not start';
    } else {
      client = spawn(CLIENT, [`127.0.0.1:${port}`, scenario.client], { stdio: ['ignore', 'pipe', 'pipe'] });
      client.stdout.on('data', (chunk) => (clientOut += chunk));
      client.stderr.on('data', (chunk) => (clientOut += chunk));
      const clientExit = new Promise((resolve) => client.once('close', resolve));
      await waitUntil(() => SPAWNED.test(clientOut.replace(/\r/g, '')) || client.exitCode !== null, CLIENT_TIMEOUT_MS);
      if (client.exitCode === null) {
        notes.push(...(await sendSetup(scenario.setup ?? [], server, () => serverOut)));
        // The client waits for this word in chat before it touches anything
        server.stdin.write(`say ${READY_WORD}\n`);
        const ready = await waitUntil(() => /^CLIENT READY$/m.test(clientOut.replace(/\r/g, '')) || client.exitCode !== null, SETUP_ACK_MS * SETUP_ATTEMPTS);
        if (!ready) notes.push(`the client did not see "${READY_WORD}" in chat`);
      }
      if (!(await waitUntil(() => client.exitCode !== null, CLIENT_TIMEOUT_MS))) {
        note = `the client did not finish in ${CLIENT_TIMEOUT_MS / 1000} s`;
        client.kill('SIGKILL');
      }
      clientCode = await clientExit;
    }
  } finally {
    if (client && client.exitCode === null) client.kill('SIGKILL');
    server.stdin.write('stop\n');
    const stopped = await Promise.race([serverExit.then(() => true), new Promise((r) => setTimeout(() => r(false), STOP_TIMEOUT_MS))]);
    if (!stopped) server.kill('SIGKILL');
    fs.rmSync(dir, { recursive: true, force: true, maxRetries: 5, retryDelay: 500 });
  }

  const clientLines = toLines(clientOut);
  const missing = (scenario.output ?? []).filter((pattern) => !clientLines.some((line) => new RegExp(pattern).test(line)));
  const problems = [];
  if (note) problems.push(note);
  if (scenario.expect === 'pass' && clientCode !== 0) problems.push(`the client failed (exit code ${clientCode})`);
  if (scenario.expect === 'fail' && clientCode !== 1) problems.push(`negative control: the client was expected to fail a step (exit code 1), got exit code ${clientCode}`);
  for (const pattern of missing) problems.push(`no client line matches /${pattern}/`);
  return { scenario, ok: problems.length === 0, problems, notes, clientLines, serverLines: toLines(serverOut) };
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
    results.push(await runScenario(scenario, projects, binary));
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
