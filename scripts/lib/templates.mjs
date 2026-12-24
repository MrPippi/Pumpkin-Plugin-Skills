/**
 * The Cargo templates the registry lists, and where their build output goes.
 *
 * Templates are independent Cargo projects (no workspace). The scripts build them one by one
 * into one shared target directory, so dependencies are compiled only once.
 */
import fs from 'node:fs';
import path from 'node:path';
import { CACHE_DIR, REPO_ROOT, SKILLS_DIR, readText, rel, targetsFor } from './repo.mjs';

/** Shared CARGO_TARGET_DIR of scripts/compile-templates.mjs. */
export const TARGET_DIR = path.join(CACHE_DIR, 'cargo-target');

/** The `[package] name` of a Cargo.toml. */
export function packageName(cargoToml) {
  const section = cargoToml.replace(/\r\n/g, '\n').match(/^\[package\]\n([\s\S]*?)(?=^\[|(?![\s\S]))/m);
  const name = section?.[1].match(/^name\s*=\s*"([^"]+)"/m);
  if (!name) throw new Error('no [package] name');
  return name[1];
}

/** Test plugins that are not part of any skill (verify/fixtures/<name>/), for the runtime scenarios. */
export const FIXTURES_DIR = path.join(REPO_ROOT, 'verify', 'fixtures');

function project(id, dir, target, extra) {
  const manifest = path.join(dir, 'Cargo.toml');
  if (!fs.existsSync(manifest)) throw new Error(`${rel(manifest)} is missing`);
  const name = packageName(readText(manifest));
  const wasm = path.join(TARGET_DIR, target, 'release', `${name.replace(/-/g, '_')}.wasm`);
  return { id, dir, package: name, target, wasm, ...extra };
}

/**
 * @returns {{ id: string, skill: string, dir: string, package: string, target: string, wasm: string }[]}
 *   `id` is the registry path (for example pumpkin-project-setup/assets/template).
 */
export function listTemplates(registry, targets) {
  return registry.skills.flatMap((skill) =>
    (skill.templates ?? []).map((id) => project(id, path.join(SKILLS_DIR, ...id.split('/')), targets.rust.target, { skill: skill.id })),
  );
}

/**
 * @returns {{ id: string, dir: string, package: string, target: string, wasm: string }[]}
 *   `id` is the folder name under verify/fixtures/. A fixture is built for the current target,
 *   unless targets.json lists it under `legacy.usedBy`.
 */
export function listFixtures(targets) {
  if (!fs.existsSync(FIXTURES_DIR)) return [];
  return fs
    .readdirSync(FIXTURES_DIR, { withFileTypes: true })
    .filter((entry) => entry.isDirectory())
    .map((entry) => project(entry.name, path.join(FIXTURES_DIR, entry.name), targetsFor(targets, `verify/fixtures/${entry.name}`).rust.target));
}
