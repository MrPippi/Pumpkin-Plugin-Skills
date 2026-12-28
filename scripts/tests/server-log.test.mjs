import assert from 'node:assert/strict';
import test from 'node:test';
import { judge, listedPlugins, runProblems, stripAnsi, toLines } from '../lib/server-log.mjs';

const ESC = '\u001b';
const GOOD = [
  `${ESC}[32mINFO${ESC}[0m Loaded my-plugin (0.1.0)`,
  'INFO my-plugin 0.1.0 loaded',
  `INFO Server is now running. Connect using port: ${ESC}[33mJava Edition:${ESC}[0m 127.0.0.1:25565`,
  `Plugins (1): ${ESC}[32mmy-plugin${ESC}[0m`,
].join('\r\n');
const BROKEN = [
  `${ESC}[31mERROR${ESC}[0m Failed to load plugin from "plugins/broken.wasm": Wasm plugin initialization error: nope`,
  'INFO Server is now running. Connect using port: Java Edition: 127.0.0.1:25565',
  `${ESC}[31mNo plugins are loaded on the server.${ESC}[0m`,
].join('\n');
const run = (output, extra = {}) => ({ lines: toLines(output), exitCode: 0, timedOut: null, ...extra });
const kinds = (problems) => problems.map((p) => p.kind);

test('colour codes and carriage returns are removed', () => {
  assert.equal(stripAnsi(`${ESC}[1;31mred${ESC}[0m ${ESC}]8;;https://e.org${ESC}\\link${ESC}]8;;${ESC}\\`), 'red link');
  assert.deepEqual(toLines(GOOD)[0], 'INFO Loaded my-plugin (0.1.0)');
});

test('the plugins answer is parsed', () => {
  assert.deepEqual(listedPlugins(toLines(GOOD)), ['my-plugin']);
  assert.deepEqual(listedPlugins(['Plugins (2):  a, b']), ['a', 'b']);
  assert.deepEqual(listedPlugins(toLines(BROKEN)), []);
  assert.equal(listedPlugins(['nothing']), null);
});

test('a healthy run has no problems', () => {
  const expect = { verdict: 'pass', plugins: ['my-plugin'], log: ['Loaded my-plugin \\(0\\.1\\.0\\)'] };
  assert.deepEqual(runProblems(run(GOOD), expect), []);
  assert.equal(judge(run(GOOD), expect).ok, true);
});

test('a failed plugin load is a problem even though the server exits with 0', () => {
  const problems = runProblems(run(BROKEN), { plugins: ['my-plugin'] });
  assert.deepEqual(kinds(problems), ['plugin-failure', 'plugin-list']);
  assert.equal(judge(run(BROKEN), { verdict: 'pass', plugins: [] }).ok, false);
});

test('expectations and server health are checked', () => {
  assert.deepEqual(kinds(runProblems(run(GOOD), { plugins: ['other'] })), ['plugin-list']);
  assert.deepEqual(kinds(runProblems(run(GOOD), { log: ['never logged'] })), ['log']);
  assert.deepEqual(kinds(runProblems(run('INFO Server is now running'), { plugins: [] })), ['plugin-list']);
  assert.deepEqual(kinds(runProblems(run(GOOD, { exitCode: 1 }))), ['exit']);
  assert.deepEqual(kinds(runProblems(run('booting', { exitCode: null, timedOut: 'start' }))), ['timeout', 'startup']);
  for (const line of ['Failed to initialize plugin x: Initialization failed: no', 'Permission denied for plugin "x", skipping loading.']) {
    assert.deepEqual(kinds(runProblems(run(`${GOOD}\n${line}`))), ['plugin-failure']);
  }
});

test('a plugin with a reserved name is a failure, though it is logged differently', () => {
  const output = GOOD.replace(/^/, 'ERROR Loader error: Runtime error: Plugin "pumpkin": name pumpkin is reserved by the server\n');
  assert.deepEqual(kinds(runProblems(run(output))), ['plugin-failure']);
});

test('what the server says about commands when it unloads a plugin is no failure', () => {
  const output = `${GOOD}\nWARN Plugin my-plugin: Loader error: Commands of the plugin stay in the command tree, its library stays loaded until restart`;
  assert.deepEqual(runProblems(run(output)), []);
});

test('a negative control passes only when the failure is detected', () => {
  const expect = { verdict: 'fail', plugins: [], problems: ['Failed to load plugin from .*broken\\.wasm'] };
  const detected = judge(run(BROKEN), expect);
  assert.equal(detected.ok, true);
  assert.equal(detected.detected.length, 1);

  assert.equal(judge(run(GOOD), { ...expect, plugins: ['my-plugin'] }).ok, false, 'nothing failed');
  assert.equal(judge(run(BROKEN), { ...expect, problems: ['unsupported version'] }).ok, false, 'another failure than expected');
  assert.equal(judge(run(BROKEN.replace(/INFO Server is now running.*\n/, '')), expect).ok, false, 'the server never started');
  assert.equal(judge(run(BROKEN, { exitCode: null, timedOut: 'stop' }), expect).ok, false, 'the server hung');
  assert.throws(() => judge(run(GOOD), { verdict: 'maybe' }), /verdict/);
});
