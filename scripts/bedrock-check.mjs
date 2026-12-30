#!/usr/bin/env node
/**
 * Runs the scenarios with a Bedrock Edition player: a headless client joins a real Pumpkin server,
 * chats, runs commands and prints what the server sends to the screen.
 *
 *   node scripts/compile-templates.mjs
 *   node scripts/bedrock-check.mjs --install         runs `npm ci` in verify/bedrock-client first
 *   node scripts/bedrock-check.mjs [--logs] [scenario ...]
 *
 * Each scenario in verify/bedrock-client/scenarios.json runs on a new loopback-only server with
 * Bedrock on and authentication off. The fields are those of verify/client/scenarios.json without
 * `client`; `say` is described in verify/bedrock-client/client.mjs.
 *
 * The client has its own npm packages and runs as a child process: this script imports none.
 * Scenarios run one at a time, because the server's NetherNet discovery port is fixed (7551).
 */
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { CACHE_DIR, REPO_ROOT, readTargets, readText, rel } from './lib/repo.mjs';
import { readRegistry } from './lib/registry.mjs';
import { listFixtures, listTemplates } from './lib/templates.mjs';
import { installPlugins } from './lib/plugins-dir.mjs';
import { reportResults, runClientScenario, selectScenarios } from './lib/client-run.mjs';
import { downloadServer, freeNethernetPort, pinnedServer, serverConfig, udpPortFree } from './lib/pumpkin-server.mjs';

const CLIENT_DIR = path.join(REPO_ROOT, 'verify', 'bedrock-client');
const CLIENT = path.join(CLIENT_DIR, 'client.mjs');
const SCENARIOS_PATH = path.join(CLIENT_DIR, 'scenarios.json');
/** Hard-coded in the server: where Bedrock clients find a NetherNet server on the local network. */
const DISCOVERY_PORT = 7551;
/** The server says so when it listens on every interface; a test server must not. */
const EVERY_INTERFACE = /\b0\.0\.0\.0:\d+|\[::\]:\d+/;
/** The server starts anyway when it cannot open Bedrock, and the client then only times out. */
const NOT_LISTENING = /Failed to bind Bedrock/;

function install() {
  // No arguments come from outside; a shell is needed because npm is a .cmd file on Windows
  const result = spawnSync('npm ci --ignore-scripts --no-fund', { cwd: CLIENT_DIR, stdio: 'inherit', shell: true });
  if (result.status !== 0) throw new Error('npm ci in verify/bedrock-client failed');
}

const driver = (version, bedrockPort) => ({
  config: (port, options) => serverConfig(port, { ...options, bedrockPort }),
  command: (session) => [process.execPath, [CLIENT, version, ...(session.say ?? [])]],
});

async function play(scenario, projects, binary, version) {
  if (!(await udpPortFree(DISCOVERY_PORT))) {
    throw new Error(
      `UDP port ${DISCOVERY_PORT} is in use. The test server needs it: stop the other Pumpkin or Bedrock ` +
        'server, the Minecraft Bedrock client or the other run of this script, then try again.',
    );
  }
  const result = await runClientScenario(
    scenario,
    (dir) => installPlugins(scenario, projects, dir),
    binary,
    driver(version, await freeNethernetPort()),
  );
  const found = [
    ...result.serverLines.filter((line) => EVERY_INTERFACE.test(line)).map((line) => `the server listens on every interface: ${line}`),
    ...result.serverLines.filter((line) => NOT_LISTENING.test(line)).map((line) => `the server could not open Bedrock: ${line}`),
  ];
  return found.length ? { ...result, ok: false, problems: [...found, ...result.problems] } : result;
}

async function main() {
  const args = process.argv.slice(2);
  const unknown = args.filter((arg) => arg.startsWith('--') && !['--install', '--logs'].includes(arg));
  if (unknown.length) throw new Error(`Unknown argument(s): ${unknown.join(', ')}`);
  const targets = readTargets();
  if (!targets.bedrock?.version) throw new Error('targets.json names no bedrock.version');
  pinnedServer(targets);
  const registry = readRegistry();
  const { scenarios } = JSON.parse(readText(SCENARIOS_PATH));
  const selected = selectScenarios(
    scenarios,
    args.filter((arg) => !arg.startsWith('--')),
    registry.skills.map((skill) => skill.id),
    rel(SCENARIOS_PATH),
  );
  if (args.includes('--install')) install();
  if (!fs.existsSync(path.join(CLIENT_DIR, 'node_modules'))) {
    throw new Error('verify/bedrock-client/node_modules is missing. Run: node scripts/bedrock-check.mjs --install');
  }
  const projects = { templates: listTemplates(registry, targets), fixtures: listFixtures(targets) };
  const binary = await downloadServer(targets, path.join(CACHE_DIR, 'server', targets.pumpkin.release));

  const results = [];
  for (const scenario of selected) {
    console.log(`running ${scenario.id} ...`);
    results.push(await play(scenario, projects, binary, targets.bedrock.version));
  }
  console.log(`\nPumpkin ${targets.pumpkin.release} with the Bedrock test client (Bedrock ${targets.bedrock.version})`);
  reportResults(results, args.includes('--logs'));
  if (results.some((r) => !r.ok)) process.exitCode = 1;
}

main().catch((error) => {
  console.error(error.message);
  process.exit(1);
});
