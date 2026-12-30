#!/usr/bin/env node
/**
 * Builds every Cargo template the registry lists and every test fixture in verify/fixtures/,
 * in release mode for the target in targets.json, with warnings as errors.
 *
 *   node scripts/compile-templates.mjs [template or fixture ...]
 *
 * Templates are independent projects (no workspace); they are built one by one into the shared
 * target directory .cache/cargo-target so their dependencies compile once. `--locked` makes a
 * stale Cargo.lock an error. Needs rustup's stable toolchain with the target installed:
 *
 *   rustup target add <rust.target from targets.json>
 */
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import { readTargets, rel } from './lib/repo.mjs';
import { readRegistry } from './lib/registry.mjs';
import { listFixtures, listTemplates, TARGET_DIR } from './lib/templates.mjs';

const WASM_MAGIC = Buffer.from([0x00, 0x61, 0x73, 0x6d]);

function capture(command, args) {
  const result = spawnSync(command, args, { encoding: 'utf8' });
  if (result.error) throw new Error(`${command} is not installed or not on PATH (${result.error.code})`);
  if (result.status !== 0) throw new Error(`${command} ${args.join(' ')} failed:\n${result.stderr}`);
  return result.stdout.trim();
}

const versionAtLeast = (version, minimum) => {
  const [a, b] = [version, minimum].map((v) => v.split('.').map(Number));
  return a[0] !== b[0] ? a[0] > b[0] : a[1] >= b[1];
};

/** Fails early, with the fix, when the toolchain cannot build the templates. */
function checkToolchain(rust, needed) {
  const rustc = capture('rustc', ['--version']);
  const version = rustc.match(/^rustc (\d+\.\d+)\.\d+/)?.[1];
  if (!version) throw new Error(`cannot read the Rust version from "${rustc}"`);
  if (!versionAtLeast(version, rust.minimum)) {
    throw new Error(`${rustc} is older than Rust ${rust.minimum}, the minimum in targets.json. Run: rustup update ${rust.channel}`);
  }
  const installed = capture('rustup', ['target', 'list', '--installed']).split(/\r?\n/);
  const missing = needed.filter((target) => !installed.includes(target));
  if (missing.length) throw new Error(`Rust target ${missing.join(', ')} is not installed. Run: rustup target add ${missing.join(' ')}`);
  return rustc;
}

function build(template) {
  const args = ['build', '--release', '--locked', '--target', template.target];
  const result = spawnSync('cargo', args, {
    cwd: template.dir,
    stdio: 'inherit',
    env: { ...process.env, CARGO_TARGET_DIR: TARGET_DIR, RUSTFLAGS: '-D warnings', CARGO_TERM_COLOR: process.env.CARGO_TERM_COLOR ?? 'auto' },
  });
  if (result.error) throw result.error;
  if (result.status !== 0) return `cargo ${args.join(' ')} failed (exit code ${result.status})`;
  if (!fs.existsSync(template.wasm)) return `built, but ${rel(template.wasm)} is missing`;
  const header = Buffer.alloc(4);
  const fd = fs.openSync(template.wasm, 'r');
  fs.readSync(fd, header, 0, 4, 0);
  fs.closeSync(fd);
  return header.equals(WASM_MAGIC) ? null : `${rel(template.wasm)} is not a WebAssembly file`;
}

function main() {
  const targets = readTargets();
  const only = process.argv.slice(2);
  const all = [...listTemplates(readRegistry(), targets), ...listFixtures(targets).map((f) => ({ ...f, id: `fixture:${f.id}` }))];
  const unknown = only.filter((id) => !all.some((t) => t.id === id));
  if (unknown.length) throw new Error(`Unknown template(s): ${unknown.join(', ')}. Known: ${all.map((t) => t.id).join(', ')}`);
  const templates = all.filter((t) => only.length === 0 || only.includes(t.id));
  if (!templates.length) throw new Error('The registry lists no templates');

  const needed = [...new Set(templates.map((t) => t.target))];
  console.log(`${checkToolchain(targets.rust, needed)}, target ${needed.join(', ')}, warnings are errors`);
  const results = templates.map((template) => {
    console.log(`\n== ${template.id} (${template.package}, ${template.target})`);
    return { template, error: build(template) };
  });

  console.log('');
  for (const { template, error } of results) {
    const size = error ? '' : ` -> ${rel(template.wasm)} (${fs.statSync(template.wasm).size} bytes)`;
    console.log(`${error ? 'FAIL' : 'PASS'}  ${template.id}${size}${error ? `: ${error}` : ''}`);
  }
  if (results.some((r) => r.error)) process.exitCode = 1;
}

try {
  main();
} catch (error) {
  console.error(error.message);
  process.exit(1);
}
