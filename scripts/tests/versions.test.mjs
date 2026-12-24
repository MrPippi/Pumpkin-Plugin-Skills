import assert from 'node:assert/strict';
import test from 'node:test';
import { targetsProblems } from '../lib/repo.mjs';
import { versionMismatches } from '../lib/versions.mjs';

const TARGETS = {
  pumpkin: { release: '1.2.3+26.4-26.70', version: '1.2.3', repository: 'o/r' },
  pluginApi: { crate: 'pumpkin-plugin-api', requirement: '=1.2.3' },
  rust: { channel: 'stable', minimum: '1.97', target: 'wasm32-wasip3' },
  server: { 'linux-x64': { asset: 'pumpkin-X64-Linux', sha256: 'a'.repeat(64) } },
};
const found = (text) => versionMismatches(text, TARGETS).map((m) => m.found);

test('text that agrees with targets.json has no mismatch', () => {
  const text = [
    'Pumpkin 1.2.3, release `1.2.3+26.4-26.70`, download/1.2.3%2B26.4-26.70/pumpkin-X64-Linux',
    'pumpkin-plugin-api = "=1.2.3"',
    'pumpkin-plugin-api = { version = "=1.2.3", default-features = false }',
    'rust-version = "1.97"  # Rust 1.97 or newer, target wasm32-wasip3',
    `sha256 ${'a'.repeat(64)}`,
    'tracing = "0.1.44" and edition = "2024" are not Pumpkin versions',
  ].join('\n');
  assert.deepEqual(versionMismatches(text, TARGETS), []);
});

test('every kind of version is compared', () => {
  assert.deepEqual(found('release 1.2.4+26.4-26.70'), ['1.2.4+26.4-26.70']);
  assert.deepEqual(found('download/1.2.3%2B26.4-26.71/x'), ['1.2.3%2B26.4-26.71']);
  assert.deepEqual(found('needs Pumpkin 1.2.4'), ['1.2.4']);
  assert.deepEqual(found('pumpkin-plugin-api = "1.2.3"'), ['1.2.3']);
  assert.deepEqual(found('pumpkin-plugin-api = { version = "=1.2.2" }'), ['=1.2.2']);
  assert.deepEqual(found('`pumpkin-plugin-api` 1.2.2'), ['1.2.2']);
  assert.deepEqual(found('cargo build --target wasm32-wasip2'), ['wasm32-wasip2']);
  assert.deepEqual(found('Rust 1.96 or newer'), ['1.96']);
  assert.deepEqual(found('rust-version = "1.90"'), ['1.90']);
  assert.deepEqual(found(`sha256 ${'b'.repeat(64)}`), ['b'.repeat(64)]);
});

test('a line marked not-current is skipped, the next line is not', () => {
  const text = 'pumpkin-plugin-api = "0.2" # <!-- not-current -->\npumpkin-plugin-api = "0.2"';
  assert.deepEqual(versionMismatches(text, TARGETS).map((m) => m.line), [2]);
});

test('targets.json is validated', () => {
  assert.deepEqual(targetsProblems(TARGETS), []);
  const broken = structuredClone(TARGETS);
  broken.pumpkin.release = '9.9.9+1-1';
  broken.pluginApi.requirement = '^1.2';
  broken.server['linux-x64'].sha256 = 'ABC';
  assert.equal(targetsProblems(broken).length, 3);
  assert.ok(targetsProblems({}).length > 0);
});
