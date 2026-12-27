/**
 * Downloads and runs the Pumpkin server pinned in targets.json (scripts/runtime-check.mjs).
 *
 * The binary comes from the GitHub release and is checked against the SHA-256 in targets.json
 * before it is ever executed. Every run gets its own empty folder and a free loopback port.
 */
import { spawn } from 'node:child_process';
import crypto from 'node:crypto';
import dgram from 'node:dgram';
import fs from 'node:fs';
import net from 'node:net';
import path from 'node:path';
import { pipeline } from 'node:stream/promises';
import { Readable } from 'node:stream';
import { judge, NO_PLUGINS, PLUGIN_LIST, STARTED, toLines } from './server-log.mjs';

const LOOPBACK = '127.0.0.1';
const USER_AGENT = 'pumpkin-plugin-skills-runtime-check';
export const START_TIMEOUT_MS = 180_000;
export const COMMAND_TIMEOUT_MS = 20_000;
export const STOP_TIMEOUT_MS = 60_000;

/** Key of this machine in targets.json `server`, for example linux-x64. */
export const hostPlatform = () => `${process.platform}-${process.arch}`;

/** The release asset for this machine; throws when targets.json pins none. */
export function pinnedServer(targets, platform = hostPlatform()) {
  const server = targets.server[platform];
  if (!server) {
    throw new Error(
      `targets.json pins no Pumpkin server for ${platform} (only ${Object.keys(targets.server).join(', ')}). ` +
        'Run this script on one of those platforms.',
    );
  }
  // GitHub needs the "+" of the tag percent-encoded
  const tag = encodeURIComponent(targets.pumpkin.release);
  return { ...server, url: `https://github.com/${targets.pumpkin.repository}/releases/download/${tag}/${server.asset}` };
}

async function sha256(file) {
  const hash = crypto.createHash('sha256');
  await pipeline(fs.createReadStream(file), hash);
  return hash.digest('hex');
}

/** Downloads the server into `dir` (reused when it is there and the checksum matches); returns its path. */
export async function downloadServer(targets, dir) {
  const server = pinnedServer(targets);
  const file = path.join(dir, server.asset);
  if (fs.existsSync(file) && (await sha256(file)) === server.sha256) return file;

  fs.mkdirSync(dir, { recursive: true });
  const partial = `${file}.partial`;
  const response = await fetch(server.url, { headers: { 'User-Agent': USER_AGENT } });
  if (!response.ok || !response.body) throw new Error(`${server.url}: HTTP ${response.status}`);
  await pipeline(Readable.fromWeb(response.body), fs.createWriteStream(partial));
  const actual = await sha256(partial);
  if (actual !== server.sha256) {
    fs.rmSync(partial, { force: true });
    throw new Error(`${server.asset}: SHA-256 ${actual} does not match targets.json (${server.sha256}); the download was deleted`);
  }
  fs.chmodSync(partial, 0o755);
  fs.renameSync(partial, file);
  return file;
}

/** A TCP port that is free on the loopback interface right now. */
export function freePort() {
  return new Promise((resolve, reject) => {
    const probe = net.createServer();
    probe.once('error', reject);
    probe.listen(0, LOOPBACK, () => {
      const { port } = probe.address();
      probe.close(() => resolve(port));
    });
  });
}

const bedrockConfig = (port) =>
  port === null
    ? '[networking.bedrock]\nenabled = false\n'
    : `[networking.bedrock]
enabled = true
online_mode = false

[networking.bedrock.authentication]
enabled = false

[networking.bedrock.nethernet]
address = "${LOOPBACK}:${port}"
`;

/**
 * A port that is free for TCP and for UDP on the loopback interface right now: NetherNet uses
 * both on the one port. A port that is free for one of them only is not rare on Windows, which
 * reserves ranges of ports per protocol.
 */
export async function freeNethernetPort(attempts = 20) {
  for (let attempt = 1; attempt <= attempts; attempt += 1) {
    const port = await freePort();
    if (await udpPortFree(port, [LOOPBACK])) return port;
  }
  throw new Error(`no port is free for both TCP and UDP on ${LOOPBACK} after ${attempts} tries`);
}

/**
 * Whether nobody holds the UDP port, neither on the loopback interface nor on every interface
 * (on Windows one can be bound while the other is taken, so both are tried).
 */
export async function udpPortFree(port, addresses = [LOOPBACK, '0.0.0.0']) {
  for (const address of addresses) {
    const free = await new Promise((resolve) => {
      const probe = dgram.createSocket('udp4');
      probe.once('error', () => probe.close(() => resolve(false)));
      probe.bind({ port, address, exclusive: true }, () => probe.close(() => resolve(true)));
    });
    if (!free) return false;
  }
  return true;
}

/**
 * pumpkin.toml of a test server. Only the changed keys are written; the server fills in the rest.
 * Loopback only, nothing announced on the network, no telemetry and no update check.
 * `offlineClients` lets the test client join without a Mojang account: no authentication and no
 * encryption, which is acceptable only because the server listens on the loopback interface.
 * `rootToml` are top-level keys (such as `spawn_protection = 0`); TOML wants them before the tables.
 * Bedrock is off unless `bedrockPort` is given: then it is on, without authentication, over
 * NetherNet on the loopback interface (the key is `nethernet.address`; `[networking.bedrock]
 * address` is ignored by the server, which then listens on every interface).
 */
export const serverConfig = (port, { offlineClients = false, rootToml = '', seed = '', bedrockPort = null } = {}) => `${seed ? `seed = "${seed}"\n` : ''}${rootToml ? `${rootToml}\n\n` : ''}[networking.java]
address = "${LOOPBACK}:${port}"
${offlineClients ? 'online_mode = false\nencryption = false\n' : ''}
${bedrockConfig(bedrockPort)}
[networking.lan_broadcast]
enabled = false

[telemetry]
enabled = false

[update_checker]
enabled = false
`;

/**
 * Starts the server in `dir`, waits until it runs, sends `commands` to its console, stops it
 * with `stop` and resolves with what happened. A step that takes too long ends the run: the
 * process is killed and `timedOut` names the step.
 *
 * @returns {Promise<{ lines: string[], output: string, exitCode: number | null, timedOut: string | null }>}
 */
export function runServer(binary, dir, commands, timeouts = {}) {
  const startMs = timeouts.start ?? START_TIMEOUT_MS;
  const commandMs = timeouts.command ?? COMMAND_TIMEOUT_MS;
  const stopMs = timeouts.stop ?? STOP_TIMEOUT_MS;

  return new Promise((resolve, reject) => {
    const child = spawn(binary, [], { cwd: dir, stdio: ['pipe', 'pipe', 'pipe'] });
    let output = '';
    let exited = false;
    let timedOut = null;
    let watcher = null; // { test, done } of the step in progress

    const lines = () => toLines(output);
    const collect = (chunk) => {
      output += chunk.toString('utf8');
      if (watcher && watcher.test()) watcher.done(true);
    };
    child.stdout.on('data', collect);
    child.stderr.on('data', collect);
    child.stdin.on('error', () => {}); // the server may be gone when a command is written

    /** Resolves true when `test()` holds, false after `ms` or when the server exits first. */
    const waitFor = (test, ms) =>
      new Promise((done) => {
        if (test()) return done(true);
        if (exited) return done(false);
        const timer = setTimeout(() => finish(false), ms);
        const finish = (value) => {
          clearTimeout(timer);
          watcher = null;
          done(value);
        };
        watcher = { test, done: finish };
      });
    const exit = new Promise((done) => child.once('close', (code) => done(code)));
    const kill = (step) => {
      timedOut = step;
      child.kill('SIGKILL');
    };

    child.once('error', reject);
    child.once('close', () => {
      exited = true;
      if (watcher) watcher.done(false);
    });

    (async () => {
      const started = await waitFor(() => lines().some((line) => STARTED.test(line)), startMs);
      if (!started && !exited) kill(`"Server is now running" (${startMs / 1000} s)`);

      if (started) {
        for (const command of commands) {
          // Only output written after the command counts as its answer
          const sent = output.length;
          child.stdin.write(`${command}\n`);
          const answered = command !== 'plugins' || (await waitFor(
            () => toLines(output.slice(sent)).some((line) => PLUGIN_LIST.test(line) || NO_PLUGINS.test(line)),
            commandMs,
          ));
          if (!answered && !exited) {
            kill(`the answer to "${command}" (${commandMs / 1000} s)`);
            break;
          }
        }
        if (!timedOut && !exited) {
          child.stdin.write('stop\n');
          const timer = setTimeout(() => kill(`the server to stop (${stopMs / 1000} s)`), stopMs);
          await exit;
          clearTimeout(timer);
        }
      }
      const exitCode = await exit;
      resolve({ lines: lines(), output, exitCode, timedOut });
    })().catch(reject);
  });
}

/**
 * Runs the server in `dir` and judges the log. With `restart` (`{ commands, expect }`) a first
 * run that passed is followed by a second server process in the same folder, judged on its own
 * lines: that is how stored data is checked.
 *
 * @param {{ commands?: string[], expect: object, restart?: { commands?: string[], expect: object } }} spec
 * @returns {Promise<{ run: object, ok: boolean, problems: object[], notes: string[], detected?: object[] }>}
 */
export async function runAndJudge(binary, dir, spec) {
  const run = await runServer(binary, dir, spec.commands ?? []);
  const first = { run, ...judge(run, spec.expect) };
  if (!spec.restart || !first.ok) return first;
  const again = await runServer(binary, dir, spec.restart.commands ?? []);
  const second = judge(again, spec.restart.expect);
  const tag = (items) => (items ?? []).map((item) => ({ ...item, message: `after the restart: ${item.message}` }));
  return {
    run: { ...again, lines: [...run.lines, '----- restart -----', ...again.lines] },
    ok: second.ok,
    problems: tag(second.problems),
    detected: [...(first.detected ?? []), ...tag(second.detected)],
    notes: [...first.notes, ...second.notes.map((note) => `after the restart: ${note}`)],
  };
}
