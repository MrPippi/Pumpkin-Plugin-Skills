/**
 * Runs one player scenario: a fresh offline-mode server on the loopback interface plus the test
 * client of verify/client (scripts/client-check.mjs and scripts/eval-score.mjs).
 */
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { CACHE_DIR } from './repo.mjs';
import { freePort, serverConfig, START_TIMEOUT_MS, STOP_TIMEOUT_MS } from './pumpkin-server.mjs';
import { STARTED, toLines } from './server-log.mjs';

export const CLIENT_TARGET = path.join(CACHE_DIR, 'client-target');
export const CLIENT = path.join(CLIENT_TARGET, 'release', process.platform === 'win32' ? 'probe-client.exe' : 'probe-client');
const CLIENT_TIMEOUT_MS = 120_000;
const SPAWNED = /^CLIENT SPAWNED$/m;
const READY_WORD = 'probe-ready';
const SETUP_ATTEMPTS = 5;
const SETUP_ACK_MS = 2_000;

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

/**
 * @param scenario `{ id, client, say?, setup?, expect: 'pass'|'fail', output?, absent?, log? }` as in
 *   verify/client/scenarios.json. `say` are the chat lines of the `chat` scenario, `rootToml` are top-level keys for pumpkin.toml, `absent` are patterns no
 *   client line may match, `log` are patterns the server log must match.
 * @param fillPlugins called with the plugins folder of the new server
 */
export async function runClientScenario(scenario, fillPlugins, binary) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), `pumpkin-client-${scenario.id}-`));
  const port = await freePort();
  fillPlugins(path.join(dir, 'plugins'));
  fs.writeFileSync(path.join(dir, 'pumpkin.toml'), serverConfig(port, { offlineClients: true, rootToml: scenario.rootToml }));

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
      client = spawn(CLIENT, [`127.0.0.1:${port}`, scenario.client, ...(scenario.say ?? [])], { stdio: ['ignore', 'pipe', 'pipe'] });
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
    // The timer is cleared: a pending one would keep the script alive after its last scenario
    let timer = null;
    const stopped = await Promise.race([serverExit.then(() => true), new Promise((r) => (timer = setTimeout(() => r(false), STOP_TIMEOUT_MS)))]);
    clearTimeout(timer);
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
  for (const pattern of scenario.absent ?? []) {
    const hit = clientLines.find((line) => new RegExp(pattern).test(line));
    if (hit) problems.push(`a client line matches /${pattern}/: ${hit}`);
  }
  const serverLines = toLines(serverOut);
  for (const pattern of scenario.log ?? []) {
    if (!serverLines.some((line) => new RegExp(pattern).test(line))) problems.push(`no server line matches /${pattern}/`);
  }
  return { scenario, ok: problems.length === 0, problems, notes, clientLines, serverLines };
}
