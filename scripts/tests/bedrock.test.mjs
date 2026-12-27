import assert from 'node:assert/strict';
import dgram from 'node:dgram';
import test from 'node:test';
import { initialScreen, readPacket } from '../../verify/bedrock-client/screen.mjs';
import { selectScenarios } from '../lib/client-run.mjs';
import { freeNethernetPort, serverConfig, udpPortFree } from '../lib/pumpkin-server.mjs';
import { versionMismatches } from '../lib/versions.mjs';

const read = (packets) =>
  packets.reduce(
    ({ lines, screen }, [name, params]) => {
      const result = readPacket(name, params, screen);
      return { lines: [...lines, ...result.lines], screen: result.screen };
    },
    { lines: [], screen: initialScreen },
  );

test('Bedrock stays off unless a port is given', () => {
  assert.match(serverConfig(1234, { offlineClients: true }), /\[networking\.bedrock\]\nenabled = false\n/);
  assert.doesNotMatch(serverConfig(1234), /nethernet/);
});

test('a Bedrock server listens on the loopback interface only', () => {
  const config = serverConfig(1234, { offlineClients: true, bedrockPort: 5678 });
  assert.match(config, /\[networking\.bedrock\]\nenabled = true\nonline_mode = false\n/);
  assert.match(config, /\[networking\.bedrock\.authentication\]\nenabled = false\n/);
  assert.match(config, /\[networking\.bedrock\.nethernet\]\naddress = "127\.0\.0\.1:5678"\n/);
  assert.match(config, /\[networking\.java\]\naddress = "127\.0\.0\.1:1234"\n/);
});

test('a held UDP port is reported as in use', async () => {
  const port = await freeNethernetPort();
  assert.equal(await udpPortFree(port, ['127.0.0.1']), true);
  const holder = dgram.createSocket('udp4');
  await new Promise((resolve) => holder.bind({ port, address: '127.0.0.1', exclusive: true }, resolve));
  try {
    assert.equal(await udpPortFree(port, ['127.0.0.1']), false);
  } finally {
    holder.close();
  }
});

test('chat keeps the sender, drops formatting codes and shows the keys of translations', () => {
  const { lines } = read([
    ['text', { type: 'chat', source_name: 'probe', message: 'hi' }],
    ['text', { type: 'system', message: '§cRefused§r' }],
    ['text', { type: 'translation', message: '§c%commands.generic.unknown', parameters: ['event'] }],
  ]);
  assert.deepEqual(lines, ['CLIENT CHAT <probe> hi', 'CLIENT CHAT Refused', 'CLIENT CHAT %commands.generic.unknown [event]']);
});

test('a removed score is named as the line was sent', () => {
  const { lines } = read([
    ['set_score', { entries: [{ entry_type: 'fake_player', scoreboard_id: 7n, objective_name: 'coins', score: 5, custom_name: 'probe' }] }],
    ['set_score', { entries: [{ entry_type: 'remove', scoreboard_id: 7n, objective_name: 'coins' }] }],
  ]);
  assert.deepEqual(lines, ['CLIENT SHOW score coins probe = 5', 'CLIENT SHOW score coins probe reset']);
});

test('only the items of an opened window are printed, by name', () => {
  const content = (window_id) => ['inventory_content', { window_id, input: [{ network_id: 3, count: 8 }, { network_id: 0, count: 0 }] }];
  const { lines, screen } = read([
    ['item_registry', { itemstates: [{ name: 'minecraft:bread', runtime_id: 3 }] }],
    content('inventory'),
    ['container_open', { window_id: 'first', window_type: 'container' }],
    content('first'),
  ]);
  assert.deepEqual(lines, ['CLIENT SHOW container opened container', 'CLIENT SHOW container slot 0 bread x8']);
  assert.deepEqual(initialScreen.containers, []);
  assert.deepEqual(screen.containers, ['first']);
});

test('titles, the action bar, the sidebar and the boss bar', () => {
  const { lines } = read([
    ['set_title', { type: 'set_durations', text: '' }],
    ['set_title', { type: 'action_bar_message', text: 'Coins: 5' }],
    ['set_display_objective', { display_slot: 'sidebar', objective_name: 'coins', display_name: 'Coins' }],
    ['boss_event', { type: 'show_bar', title: 'Spike', progress: 1 }],
    ['boss_event', { type: 'register_player', title: '', progress: 0 }],
  ]);
  assert.deepEqual(lines, ['CLIENT SHOW actionbar Coins: 5', 'CLIENT SHOW slot sidebar shows "coins" titled Coins', 'CLIENT SHOW bossbar added Spike at 1']);
});

test('scenario selection keeps the order and rejects what is unknown', () => {
  const scenarios = ['a', 'b'].map((id) => ({ id, skills: ['s'], plugins: [], expect: 'pass' }));
  assert.deepEqual(selectScenarios(scenarios, ['b'], ['s'], 'f.json').map((s) => s.id), ['b']);
  assert.throws(() => selectScenarios(scenarios, ['c'], ['s'], 'f.json'), /Unknown scenario/);
  assert.throws(() => selectScenarios(scenarios, [], [], 'f.json'), /registered skills/);
});

test('a Bedrock version other than the pinned one is found', () => {
  const targets = { pumpkin: { release: 'x', version: '1.0.0' }, pluginApi: { requirement: '=1.0.0' }, rust: {}, server: {}, bedrock: { version: '1.26.70' } };
  const found = versionMismatches('Bedrock 1.26.70\nBedrock 1.26.60', targets).map((m) => `${m.line} ${m.found}`);
  assert.deepEqual(found, ['2 1.26.60']);
});
