/**
 * Headless Bedrock Edition test client for scripts/bedrock-check.mjs: joins the offline-mode test
 * server on this machine, says the given lines and prints what the server sends to the screen.
 *
 *   node client.mjs <bedrock version> [line ...]
 *
 * A line starting with `/` is run as a command, `~40` waits 40 ticks, `?<pattern>` waits until a
 * printed line matches the pattern (the client fails when none does), anything else is chat.
 * bedrock-protocol is a protocol library, not a bot: the only packets this client builds itself
 * are `text` (chat) and `command_request`. Menu clicks, block actions and movement would need
 * hand-built gameplay packets and are not done here.
 *
 * Exit code: 0 every line was sent (and every `?` line was seen), 1 a `?` line was not seen,
 * 2 the connection failed or ended, 3 watchdog. `BEDROCK_PACKETS=1` also prints every packet.
 */
import { createRequire } from 'node:module';
import { initialScreen, readPacket } from './screen.mjs';

const require = createRequire(import.meta.url);
const bedrock = require('bedrock-protocol');
// bedrock-protocol's own ping() loads the RakNet native module even for NetherNet, and that module
// ships no build for current Linux kernels: discovery uses the NetherNet transport directly.
const { NethernetClient } = require('bedrock-protocol/src/nethernet');

/** The test server is only ever on this machine. */
const HOST = '127.0.0.1';
const USERNAME = 'probe';
/** The pure-JavaScript WebRTC backend (the default, werift) times out against Pumpkin. */
const WEBRTC_BACKEND = 'wrtc';
const READY_WORD = 'probe-ready';
const TICK_MS = 50;
const DISCOVERY_TIMEOUT_MS = 15_000;
const CONNECT_TIMEOUT_MS = 20_000;
const WATCHDOG_MS = 90_000;
/** As in the Java client: the server gets this long to answer one line. */
const ANSWER_MS = 1_500;
const AWAIT_MS = 10_000;
/** After spawning, before the test script sends its setup commands. */
const SETTLE_MS = 1_000;
/** Time for the disconnect to reach the server before the process ends. */
const LEAVE_MS = 500;

const [version, ...lines] = process.argv.slice(2);
if (!version) {
  console.error('usage: node client.mjs <bedrock version> [line ...]');
  process.exit(2);
}

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const printed = [];
const print = (line) => {
  printed.push(line);
  console.log(line);
};
const toJson = (value) => JSON.stringify(value, (key, x) => (typeof x === 'bigint' ? String(x) : x));

let client = null;
let ending = false;
async function end(code, message) {
  if (ending) return;
  ending = true;
  if (message) print(message);
  try {
    client?.close();
  } catch (error) {
    console.log(`CLIENT closing failed: ${error.message}`);
  }
  await sleep(LEAVE_MS);
  process.exit(code);
}

const chatPacket = (message) => ({
  needs_translation: false,
  category: 'authored',
  type: 'chat',
  source_name: USERNAME,
  message,
  xuid: '',
  platform_chat_id: '',
  has_filtered_message: false,
});

const commandPacket = (command) => ({
  command,
  origin: { type: 'player', uuid: client.profile.uuid, request_id: 'probe', player_entity_id: 0n },
  internal: false,
  version: 'latest',
});

async function seen(pattern) {
  const regex = new RegExp(pattern);
  const until = Date.now() + AWAIT_MS;
  while (!printed.some((line) => regex.test(line))) {
    if (Date.now() > until) return false;
    await sleep(TICK_MS);
  }
  return true;
}

async function play() {
  for (const line of lines) {
    const wait = line.match(/^~(\d+)$/);
    if (wait) await sleep(Number(wait[1]) * TICK_MS);
    else if (line.startsWith('?')) {
      if (!(await seen(line.slice(1)))) return end(1, `CLIENT FAIL no line matched /${line.slice(1)}/`);
    } else {
      if (line.startsWith('/')) client.queue('command_request', commandPacket(line));
      else client.queue('text', chatPacket(line));
      await sleep(ANSWER_MS);
    }
  }
  return end(0, 'CLIENT PASS');
}

async function discover() {
  const finder = new NethernetClient({ host: HOST, webrtcBackend: WEBRTC_BACKEND });
  try {
    return await finder.ping(DISCOVERY_TIMEOUT_MS);
  } finally {
    finder.close();
  }
}

function connect(networkId) {
  client = bedrock.createClient({
    host: HOST,
    username: USERNAME,
    offline: true,
    transport: 'nethernet',
    skipPing: true,
    nethernet: { networkId, webrtcBackend: WEBRTC_BACKEND },
    version,
    connectTimeout: CONNECT_TIMEOUT_MS,
    conLog: () => {},
  });
  let screen = initialScreen;
  let ready = false;
  client.on('packet', (packet) => {
    const { name, params } = packet.data;
    if (process.env.BEDROCK_PACKETS) console.log(`PACKET ${name} ${toJson(params).slice(0, 500)}`);
    const result = readPacket(name, params, screen);
    screen = result.screen;
    for (const line of result.lines) {
      // Chat is printed from the ready word on, like the Java client; the screen from joining on
      if (!line.startsWith('CLIENT CHAT ')) print(line);
      else if (line.includes(READY_WORD)) ready = true;
      else if (ready) print(line);
    }
  });
  client.on('error', (error) => end(2, `CLIENT FAIL connection error: ${error.message}`));
  client.on('kick', (reason) => end(2, `CLIENT FAIL kicked: ${toJson(reason)}`));
  client.on('close', () => end(2, 'CLIENT FAIL connection closed'));
  client.once('spawn', async () => {
    await sleep(SETTLE_MS);
    print('CLIENT SPAWNED');
    while (!ready) await sleep(TICK_MS);
    print('CLIENT READY');
    await play();
  });
}

setTimeout(() => end(3, 'CLIENT FAIL timed out'), WATCHDOG_MS);
discover()
  .then((found) => connect(found.networkId))
  .catch((error) => end(2, `CLIENT FAIL no server answered discovery: ${error.message}`));
