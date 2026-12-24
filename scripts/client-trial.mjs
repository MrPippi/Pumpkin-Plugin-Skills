#!/usr/bin/env node
/**
 * Trial: can a bot join the pinned Pumpkin server, open a container and click slots?
 *
 *   (cd verify/client && cargo build --release)      needs the nightly in rust-toolchain.toml
 *   node scripts/client-trial.mjs
 *
 * Starts a loopback-only offline-mode server, starts verify/client, and once the client reports
 * that it spawned, places a chest with one diamond next to it from the server console. The
 * client moves the diamond to another slot and reopens the chest; exit code 0 means the server
 * stored the move.
 */
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { CACHE_DIR, readTargets, rel } from './lib/repo.mjs';
import { downloadServer, freePort, serverConfig } from './lib/pumpkin-server.mjs';
import { STARTED, toLines } from './lib/server-log.mjs';

const CLIENT = path.join(CACHE_DIR, 'client-target', 'release', process.platform === 'win32' ? 'probe-client.exe' : 'probe-client');
const START_TIMEOUT_MS = 180_000;
const CLIENT_TIMEOUT_MS = 120_000;
/** Sent once the client is in the world: a chest beside it, with one diamond in its first slot. */
const SETUP = [
  'execute at probe run setblock ~1 ~ ~ minecraft:chest',
  'execute at probe run item replace block ~1 ~ ~ container.0 with minecraft:diamond 1',
];

const waitUntil = (test, ms) =>
  new Promise((resolve) => {
    const started = Date.now();
    const timer = setInterval(() => {
      const done = test();
      if (done || Date.now() - started > ms) {
        clearInterval(timer);
        resolve(Boolean(done));
      }
    }, 100);
  });

async function main() {
  if (!fs.existsSync(CLIENT)) throw new Error(`${rel(CLIENT)} is missing. Build it: (cd verify/client && CARGO_TARGET_DIR=../../.cache/client-target cargo build --release)`);
  const targets = readTargets();
  const binary = await downloadServer(targets, path.join(CACHE_DIR, 'server', targets.pumpkin.release));
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'pumpkin-client-trial-'));
  const port = await freePort();
  fs.writeFileSync(path.join(dir, 'pumpkin.toml'), serverConfig(port, { offlineClients: true }));

  let serverOut = '';
  let clientOut = '';
  const server = spawn(binary, [], { cwd: dir, stdio: ['pipe', 'pipe', 'pipe'] });
  server.stdout.on('data', (chunk) => (serverOut += chunk));
  server.stderr.on('data', (chunk) => (serverOut += chunk));
  server.stdin.on('error', () => {});
  const serverExit = new Promise((resolve) => server.once('close', resolve));
  let clientCode = null;
  let client = null;
  try {
    if (!(await waitUntil(() => STARTED.test(serverOut), START_TIMEOUT_MS))) throw new Error('the server did not start');

    client = spawn(CLIENT, [`127.0.0.1:${port}`], { stdio: ['ignore', 'pipe', 'pipe'] });
    client.stdout.on('data', (chunk) => (clientOut += chunk));
    client.stderr.on('data', (chunk) => (clientOut += chunk));
    const clientExit = new Promise((resolve) => client.once('close', resolve));

    const spawned = await waitUntil(() => /CLIENT SPAWNED/.test(clientOut) || client.exitCode !== null, CLIENT_TIMEOUT_MS);
    if (spawned && client.exitCode === null) for (const command of SETUP) server.stdin.write(`${command}\n`);
    await waitUntil(() => client.exitCode !== null, CLIENT_TIMEOUT_MS);
    if (client.exitCode === null) client.kill('SIGKILL');
    clientCode = await clientExit;
  } finally {
    if (client && client.exitCode === null) client.kill('SIGKILL');
    server.stdin.write('stop\n');
    const stopped = await Promise.race([serverExit.then(() => true), new Promise((r) => setTimeout(() => r(false), 60_000))]);
    if (!stopped) server.kill('SIGKILL');
    fs.rmSync(dir, { recursive: true, force: true, maxRetries: 5, retryDelay: 500 });
  }

  console.log(`----- client -----\n${toLines(clientOut).join('\n')}\n----- server -----\n${toLines(serverOut).join('\n')}\n-----`);
  console.log(clientCode === 0 ? 'PASS  the client opened the chest and the server stored its clicks' : `FAIL  client exit code ${clientCode}`);
  process.exit(clientCode === 0 ? 0 : 1);
}

main().catch((error) => {
  console.error(error.message);
  process.exit(1);
});
