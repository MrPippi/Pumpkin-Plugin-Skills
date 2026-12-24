/**
 * The Cargo templates the registry lists, and where their build output goes.
 *
 * Templates are independent Cargo projects (no workspace). The scripts build them one by one
 * into one shared target directory, so dependencies are compiled only once.
 */
import fs from 'node:fs';
import path from 'node:path';
import { CACHE_DIR, SKILLS_DIR, readText, rel } from './repo.mjs';

/** Shared CARGO_TARGET_DIR of scripts/compile-templates.mjs. */
export const TARGET_DIR = path.join(CACHE_DIR, 'cargo-target');

/** The `[package] name` of a Cargo.toml. */
export function packageName(cargoToml) {
  const section = cargoToml.replace(/\r\n/g, '\n').match(/^\[package\]\n([\s\S]*?)(?=^\[|(?![\s\S]))/m);
  const name = section?.[1].match(/^name\s*=\s*"([^"]+)"/m);
  if (!name) throw new Error('no [package] name');
  return name[1];
}

/**
 * @returns {{ id: string, skill: string, dir: string, package: string, wasm: string }[]}
 *   `id` is the registry path (for example pumpkin-project-setup/assets/template).
 */
export function listTemplates(registry, target) {
  return registry.skills.flatMap((skill) =>
    (skill.templates ?? []).map((id) => {
      const dir = path.join(SKILLS_DIR, ...id.split('/'));
      const manifest = path.join(dir, 'Cargo.toml');
      if (!fs.existsSync(manifest)) throw new Error(`${rel(manifest)} is missing (template of ${skill.id})`);
      const name = packageName(readText(manifest));
      const wasm = path.join(TARGET_DIR, target, 'release', `${name.replace(/-/g, '_')}.wasm`);
      return { id, skill: skill.id, dir, package: name, wasm };
    }),
  );
}
