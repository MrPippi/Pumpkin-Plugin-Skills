#!/usr/bin/env node
/**
 * Loads the compiled templates into a real Pumpkin server and checks what the server says.
 *
 *   node scripts/compile-templates.mjs
 *   node scripts/runtime-check.mjs [--logs] [scenario ...]      --logs prints every server log, not only those of failed scenarios
 *
 * The server binary is the one targets.json pins for this platform; it is downloaded once into
 * .cache/server/ and its SHA-256 is checked. Each scenario in verify/runtime/scenarios.json
 * runs in a new temporary folder on a free 127.0.0.1 port: the plugins go into plugins/, the
 * script waits for the server to start, sends the scenario's console commands, then `stop`.
 *
 * The verdict comes from the log, never from the exit code: a server whose plugin failed to
 * load still starts and exits with 0. A scenario with `"verdict": "fail"` is a negative control
 * that passes only when the checker reports the plugin failure. A step that takes too long
 * kills the server and prints its log.
 */
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { CACHE_DIR, REPO_ROOT, readTargets, readText, rel } from './lib/repo.mjs';
import { readRegistry } from './lib/registry.mjs';
import { listFixtures, listTemplates } from './lib/templates.mjs';
import { downloadServer, freePort, pinnedServer, runServer, serverConfig } from './lib/pumpkin-server.mjs';
import { judge } from './lib/server-log.mjs';

const SCENARIOS_PATH = path.join(REPO_ROOT, 'verify', 'runtime', 'scenarios.json');
const SCENARIO_ID = /^[a-z0-9]+(?:-[a-z0-9]+)*$/;
const PLUGIN_FILE = /^[\w.-]+\.wasm$/;

function loadScenarios(only, registry) {
  const { scenarios } = JSON.parse(readText(SCENARIOS_PATH));
  if (!Array.isArray(scenarios) || !scenarios.length) throw new Error(`${rel(SCENARIOS_PATH)} lists no scenarios`);
  const skillIds = registry.skills.map((skill) => skill.id);
  for (const s of scenarios) {
    const at = (message) => new Error(`${rel(SCENARIOS_PATH)}: scenario ${JSON.stringify(s.id)}: ${message}`);
    if (!SCENARIO_ID.test(s.id ?? '')) throw at('id must be lowercase words joined by hyphens');
    if (!Array.isArray(s.plugins) || !s.plugins.length) throw at('"plugins" must list at least one plugin');
    if (!['pass', 'fail'].includes(s.expect?.verdict)) throw at('"expect.verdict" must be "pass" or "fail"');
    const unknownSkill = (s.skills ?? []).find((id) => !skillIds.includes(id));
    if (unknownSkill || !s.skills?.length) throw at(`"skills" must name registered skills (got ${JSON.stringify(s.skills)})`);
  }
  const ids = scenarios.map((s) => s.id);
  const duplicate = ids.find((id, i) => ids.indexOf(id) !== i);
  if (duplicate) throw new Error(`${rel(SCENARIOS_PATH)}: scenario "${duplicate}" is listed twice`);
  const unknown = only.filter((id) => !ids.includes(id));
  if (unknown.length) throw new Error(`Unknown scenario(s): ${unknown.join(', ')}. Known: ${ids.join(', ')}`);
  return scenarios.filter((s) => only.length === 0 || only.includes(s.id));
}

/** Puts a scenario's plugins into `pluginsDir`: a compiled template or fixture, or a file with the given text. */
function installPlugins(scenario, projects, pluginsDir) {
  fs.mkdirSync(pluginsDir, { recursive: true });
  for (const plugin of scenario.plugins) {
    if (plugin.template || plugin.fixture) {
      const [kind, id] = plugin.template ? ['templates', plugin.template] : ['fixtures', plugin.fixture];
      const built = projects[kind].find((p) => p.id === id);
      if (!built) throw new Error(`${scenario.id}: "${id}" is not one of the ${kind} (${projects[kind].map((p) => p.id).join(', ')})`);
      if (!fs.existsSync(built.wasm)) throw new Error(`${rel(built.wasm)} is missing. Run: node scripts/compile-templates.mjs`);
      fs.copyFileSync(built.wasm, path.join(pluginsDir, path.basename(built.wasm)));
    } else if (PLUGIN_FILE.test(plugin.file ?? '') && typeof plugin.text === 'string') {
      fs.writeFileSync(path.join(pluginsDir, plugin.file), plugin.text);
    } else {
      throw new Error(`${scenario.id}: a plugin is {"template": "<registry path>"}, {"fixture": "<folder in verify/fixtures>"} or {"file": "<name>.wasm", "text": "<content>"}`);
    }
  }
}

async function runScenario(scenario, projects, binary) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), `pumpkin-runtime-${scenario.id}-`));
  try {
    installPlugins(scenario, projects, path.join(dir, 'plugins'));
    fs.writeFileSync(path.join(dir, 'pumpkin.toml'), serverConfig(await freePort()) + (scenario.pumpkinToml ? `\n${scenario.pumpkinToml}` : ''));
    const run = await runServer(binary, dir, scenario.commands ?? []);
    return { scenario, run, ...judge(run, scenario.expect) };
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
}

function report(server, results, allLogs) {
  const lines = [];
  for (const r of results) {
    const control = r.scenario.expect.verdict === 'fail';
    lines.push(`${r.ok ? 'PASS' : 'FAIL'}  ${r.scenario.id} (${r.scenario.skills.join(', ')})${control ? ' [negative control]' : ''}, server exit code ${r.run.exitCode}`);
    for (const d of r.detected ?? []) lines.push(`      detected as expected: ${d.message}`);
    for (const p of r.problems) lines.push(`      ${p.kind}: ${p.message}`);
    for (const n of r.notes) lines.push(`      ${n}`);
  }
  console.log(`\n${server}\n${lines.join('\n')}`);

  for (const r of results.filter((x) => allLogs || !x.ok)) {
    console.log(`\n----- server log of ${r.scenario.id} -----\n${r.run.lines.join('\n')}\n----- end of log -----`);
  }

  if (process.env.GITHUB_STEP_SUMMARY) {
    const md = [`### Runtime checks: ${server}`, '', '| Scenario | Skills | Expected verdict | Result |', '|---|---|---|---|'];
    for (const r of results) {
      md.push(`| \`${r.scenario.id}\` | ${r.scenario.skills.map((s) => `\`${s}\``).join(', ')} | ${r.scenario.expect.verdict} | ${r.ok ? '✅' : '❌'} |`);
    }
    fs.appendFileSync(process.env.GITHUB_STEP_SUMMARY, `${md.join('\n')}\n`);
  }
}

async function main() {
  const targets = readTargets();
  pinnedServer(targets); // fails here, before any download, on a platform without a pinned server
  const registry = readRegistry();
  const args = process.argv.slice(2);
  const scenarios = loadScenarios(args.filter((arg) => arg !== '--logs'), registry);
  const projects = { templates: listTemplates(registry, targets), fixtures: listFixtures(targets) };

  const binary = await downloadServer(targets, path.join(CACHE_DIR, 'server', targets.pumpkin.release));
  const server = `Pumpkin ${targets.pumpkin.release} (${rel(binary)}, SHA-256 verified)`;
  const results = [];
  for (const scenario of scenarios) {
    console.log(`running ${scenario.id} ...`);
    results.push(await runScenario(scenario, projects, binary));
  }
  report(server, results, args.includes('--logs'));
  if (results.some((r) => !r.ok)) process.exit(1);
}

main().catch((error) => {
  console.error(error.message);
  process.exit(1);
});
