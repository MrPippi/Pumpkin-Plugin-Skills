/**
 * Runs one player scenario: a fresh offline-mode server on the loopback interface plus a test
 * client. The default is the Java client of verify/client (scripts/client-check.mjs and
 * scripts/eval-score.mjs); scripts/bedrock-check.mjs passes its own driver.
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
/** The second player of a scenario with a `guest`. */
const GUEST_NAME = 'guest';
const GUEST_ATTEMPTS = 3;
const GUEST_SPAWN_MS = 15_000;
const READY_WORD = 'probe-ready';
const SETUP_ATTEMPTS = 5;
const SETUP_ACK_MS = 2_000;
/** Time the server gets to save a player who left before the next session starts. */
const LEAVE_SETTLE_MS = 1_500;
/**
 * Every player scenario runs in the same world. With a random seed the outcome depended on the
 * terrain at the spawn point. `PUMPKIN_TEST_SEED` overrides it, to reproduce a run.
 */
const WORLD_SEED = '20261225';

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

function startServer(binary, dir) {
  let out = '';
  const child = spawn(binary, [], { cwd: dir, stdio: ['pipe', 'pipe', 'pipe'] });
  child.stdout.on('data', (chunk) => (out += chunk));
  child.stderr.on('data', (chunk) => (out += chunk));
  child.stdin.on('error', () => {});
  return { child, exit: new Promise((resolve) => child.once('close', resolve)), output: () => out };
}

async function stopServer(server) {
  server.child.stdin.write('stop\n');
  // The timer is cleared: a pending one would keep the script alive after its last scenario
  let timer = null;
  const stopped = await Promise.race([server.exit.then(() => true), new Promise((r) => (timer = setTimeout(() => r(false), STOP_TIMEOUT_MS)))]);
  clearTimeout(timer);
  if (!stopped) server.child.kill('SIGKILL');
}

/**
 * How a kind of client is run: `config` makes the server's pumpkin.toml from a free TCP port and
 * the keys every scenario has, `command` is the program and arguments of one session.
 */
const JAVA_CLIENT = {
  config: (port, options) => serverConfig(port, options),
  command: (session, port) => [CLIENT, [`127.0.0.1:${port}`, session.client, ...(session.say ?? [])]],
};

/** Starts one client process and collects what it prints. */
function startClient([program, args], env = {}) {
  let out = '';
  const child = spawn(program, args, { stdio: ['ignore', 'pipe', 'pipe'], env: { ...process.env, ...env } });
  child.stdout.on('data', (chunk) => (out += chunk));
  child.stderr.on('data', (chunk) => (out += chunk));
  const text = () => out.replace(/\r/g, '');
  return {
    child,
    text,
    exit: new Promise((resolve) => child.once('close', resolve)),
    /** Waits for a line; also ends when the client does. */
    printed: (pattern, ms) => waitUntil(() => pattern.test(text()) || child.exitCode !== null, ms),
  };
}

/**
 * One client from joining to leaving, and the guest beside it when the session has one. `note` says
 * why the session could not be played. The lines of the guest start with `GUEST` instead of `CLIENT`.
 */
async function playSession(session, server, port, driver) {
  const notes = [];
  const clients = [];
  const output = () => clients.map((client, index) => (index === 0 ? client.text() : client.text().replace(/^CLIENT /gm, 'GUEST '))).join('\n');
  try {
    const started = await waitUntil(() => STARTED.test(server.output()) || server.child.exitCode !== null, START_TIMEOUT_MS);
    if (!started || server.child.exitCode !== null) return { out: '', code: null, note: 'the server did not start', notes };
    clients.push(startClient(driver.command(session, port)));
    await clients[0].printed(SPAWNED, CLIENT_TIMEOUT_MS);
    if (session.guest) {
      // On a busy machine a client now and then misses the first packets and never spawns
      for (let attempt = 1; !SPAWNED.test(clients[1]?.text() ?? ''); attempt += 1) {
        if (attempt > GUEST_ATTEMPTS) return { out: output(), code: null, note: 'the guest did not spawn', notes };
        if (attempt > 1) {
          notes.push(`the guest did not spawn on attempt ${attempt - 1}`);
          clients.pop().child.kill('SIGKILL');
          await waitUntil(() => false, LEAVE_SETTLE_MS);
        }
        clients.push(startClient(driver.command(session.guest, port), { PROBE_NAME: GUEST_NAME }));
        await clients[1].printed(SPAWNED, GUEST_SPAWN_MS);
      }
    }
    if (clients.every(({ child }) => child.exitCode === null)) {
      notes.push(...(await sendSetup(session.setup ?? [], server.child, server.output)));
      // The clients wait for this word in chat before they touch anything
      server.child.stdin.write(`say ${READY_WORD}\n`);
      const ready = await Promise.all(clients.map((client) => client.printed(/^CLIENT READY$/m, SETUP_ACK_MS * SETUP_ATTEMPTS)));
      if (ready.includes(false)) notes.push(`the client did not see "${READY_WORD}" in chat`);
    }
    let note = null;
    if (!(await waitUntil(() => clients.every(({ child }) => child.exitCode !== null), CLIENT_TIMEOUT_MS))) {
      note = `the client did not finish in ${CLIENT_TIMEOUT_MS / 1000} s`;
      for (const { child } of clients) child.kill('SIGKILL');
    }
    const codes = await Promise.all(clients.map(({ exit }) => exit));
    if (codes.length > 1 && codes[1] !== 0) note ??= `the guest failed (exit code ${codes[1]})`;
    return { out: output(), code: codes[0], note, notes };
  } finally {
    for (const { child } of clients) if (child.exitCode === null) child.kill('SIGKILL');
  }
}

/** What a session's own lines do not show. `expect` is `{ output?, absent?, log? }`. */
function sessionProblems(expect, clientLines, serverLines) {
  const problems = [];
  for (const pattern of expect.output ?? []) {
    if (!clientLines.some((line) => new RegExp(pattern).test(line))) problems.push(`no client line matches /${pattern}/`);
  }
  for (const pattern of expect.absent ?? []) {
    const hit = clientLines.find((line) => new RegExp(pattern).test(line));
    if (hit) problems.push(`a client line matches /${pattern}/: ${hit}`);
  }
  for (const pattern of expect.log ?? []) {
    if (!serverLines.some((line) => new RegExp(pattern).test(line))) problems.push(`no server line matches /${pattern}/`);
  }
  return problems;
}

/**
 * @param scenario `{ id, client, say?, setup?, expect: 'pass'|'fail', output?, absent?, log?, rootToml?, pumpkinToml?, rejoin? }` as in
 *   verify/client/scenarios.json. `say` are the chat lines of the `chat` scenario, `rootToml` are top-level keys for pumpkin.toml,
 *   `pumpkinToml` is text appended to it, `absent` are patterns no client line may match, `log` are patterns the server log must match.
 *   `rejoin` lists further sessions of the same player on the same server folder, each `{ restart?, say?, output?, absent?, log? }`:
 *   the client joins again, after a server restart when `restart` is true. The patterns of a session are matched against the lines of
 *   that session only; a session has no `setup`. `guest` is a second player beside the first, `{ client, say }`: it is called `guest`,
 *   joins before the setup commands, and its lines start with `GUEST`.
 * @param fillPlugins called with the plugins folder of the new server
 * @param driver see JAVA_CLIENT
 */
export async function runClientScenario(scenario, fillPlugins, binary, driver = JAVA_CLIENT) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), `pumpkin-client-${scenario.id}-`));
  const port = await freePort();
  fillPlugins(path.join(dir, 'plugins'));
  fs.writeFileSync(
    path.join(dir, 'pumpkin.toml'),
    driver.config(port, { offlineClients: true, rootToml: scenario.rootToml, seed: process.env.PUMPKIN_TEST_SEED ?? WORLD_SEED }) + (scenario.pumpkinToml ? `\n${scenario.pumpkinToml}` : ''),
  );

  const sessions = [scenario, ...(scenario.rejoin ?? []).map((again) => ({ ...again, client: scenario.client, say: again.say ?? scenario.say, setup: [] }))];
  const played = [];
  const serverOutputs = [];
  let server = startServer(binary, dir);
  try {
    for (const session of sessions) {
      if (session.restart) {
        await stopServer(server);
        serverOutputs.push(server.output());
        server = startServer(binary, dir);
      }
      const logFrom = server.output().length;
      const result = await playSession(session, server, port, driver);
      // The server logs a little after the client left
      await waitUntil(() => false, session === sessions.at(-1) ? 0 : LEAVE_SETTLE_MS);
      played.push({ session, ...result, logFrom, server });
      if (result.note) break;
    }
  } finally {
    await stopServer(server);
    serverOutputs.push(server.output());
    fs.rmSync(dir, { recursive: true, force: true, maxRetries: 5, retryDelay: 500 });
  }

  const problems = [];
  const notes = [];
  played.forEach(({ session, out, code, note, notes: sessionNotes, logFrom, server: usedServer }, index) => {
    const label = index === 0 ? '' : `rejoin ${index}: `;
    const found = [];
    if (note) found.push(note);
    if (scenario.expect === 'pass' && code !== 0) found.push(`the client failed (exit code ${code})`);
    if (scenario.expect === 'fail' && code !== 1) found.push(`negative control: the client was expected to fail a step (exit code 1), got exit code ${code}`);
    // Up to the next session on the same server process, or to the end of that process
    const next = played[index + 1];
    const serverText = usedServer.output().slice(logFrom, next?.server === usedServer ? next.logFrom : undefined);
    found.push(...sessionProblems(session, toLines(out), toLines(serverText)));
    problems.push(...found.map((problem) => label + problem));
    notes.push(...sessionNotes.map((text) => label + text));
  });
  if (played.length < sessions.length) problems.push(`only ${played.length} of ${sessions.length} sessions were played`);

  const clientLines = played.flatMap(({ out }) => toLines(out));
  const serverLines = serverOutputs.flatMap((text) => toLines(text));
  return { scenario, ok: problems.length === 0, problems, notes, clientLines, serverLines };
}

/**
 * The parts of a scenarios.json both runners share. Throws on the first scenario that is wrong;
 * returns the scenarios named in `only`, or all of them.
 * @param own throws through `at` for the fields only one kind of client has
 */
export function selectScenarios(scenarios, only, skillIds, file, own = () => {}) {
  for (const s of scenarios) {
    const at = (message) => new Error(`${file}: scenario ${JSON.stringify(s.id)}: ${message}`);
    if (!/^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(s.id ?? '')) throw at('id must be lowercase words joined by hyphens');
    if (!Array.isArray(s.plugins)) throw at('"plugins" must be a list');
    own(s, at);
    if ((s.setup ?? []).some((step) => typeof step.command !== 'string' || typeof step.ack !== 'string')) throw at('"setup" entries are {"command", "ack"}');
    if (!['pass', 'fail'].includes(s.expect)) throw at('"expect" must be "pass" or "fail"');
    if (!s.skills?.length || s.skills.some((id) => !skillIds.includes(id))) throw at(`"skills" must name registered skills (got ${JSON.stringify(s.skills)})`);
  }
  const ids = scenarios.map((s) => s.id);
  const duplicate = ids.find((id, i) => ids.indexOf(id) !== i);
  if (duplicate) throw new Error(`${file}: scenario "${duplicate}" is listed twice`);
  const unknown = only.filter((id) => !ids.includes(id));
  if (unknown.length) throw new Error(`Unknown scenario(s): ${unknown.join(', ')}. Known: ${ids.join(', ')}`);
  return scenarios.filter((s) => only.length === 0 || only.includes(s.id));
}

/**
 * One part of the scenarios for a run split over several machines. `part` is `2/6`: every sixth
 * scenario from the second on, so that long scenarios, which stand side by side in the file, spread.
 */
export function partOf(scenarios, part) {
  const [, index, count] = part.match(/^(\d+)\/(\d+)$/)?.map(Number) ?? [];
  if (!(index >= 1 && index <= count)) throw new Error(`--part must look like 2/6 (got ${JSON.stringify(part)})`);
  const chosen = scenarios.filter((_, at) => at % count === index - 1);
  if (!chosen.length) throw new Error(`--part=${part} holds none of the ${scenarios.length} scenarios`);
  return chosen;
}

/** Prints the outcome of a run, with the whole output of the failed (or, with `logs`, all) scenarios. */
export function reportResults(results, logs) {
  for (const r of results) {
    console.log(`${r.ok ? 'PASS' : 'FAIL'}  ${r.scenario.id} (${r.scenario.skills.join(', ')})${r.scenario.expect === 'fail' ? ' [negative control]' : ''}`);
    for (const line of r.clientLines.filter((l) => /^(CLIENT|GUEST) (?!SPAWNED|READY|PASS)/.test(l))) console.log(`      ${line}`);
    for (const problem of r.problems) console.log(`      problem: ${problem}`);
    for (const n of r.notes) console.log(`      note: ${n}`);
  }
  for (const r of results.filter((x) => logs || !x.ok)) {
    console.log(`\n----- ${r.scenario.id}: client -----\n${r.clientLines.join('\n')}\n----- ${r.scenario.id}: server -----\n${r.serverLines.join('\n')}\n----- end -----`);
  }
}
