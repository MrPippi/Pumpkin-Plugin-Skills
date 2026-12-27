/**
 * Repository paths and targets.json, shared by the scripts in scripts/.
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

export const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');
export const SKILLS_DIR = path.join(REPO_ROOT, 'skills');
export const REGISTRY_PATH = path.join(SKILLS_DIR, 'skills-registry.yml');
export const TARGETS_PATH = path.join(REPO_ROOT, 'targets.json');
/** Downloads and build output of the scripts; not under version control. */
export const CACHE_DIR = path.join(REPO_ROOT, '.cache');

/** Path relative to the repository root, with forward slashes (for messages). */
export const rel = (file) => path.relative(REPO_ROOT, file).split(path.sep).join('/');

/** Reads a text file with LF line endings. */
export const readText = (file) => fs.readFileSync(file, 'utf8').replace(/\r\n/g, '\n');

const REQUIRED_STRINGS = [
  ['pumpkin', 'release'],
  ['pumpkin', 'version'],
  ['pumpkin', 'repository'],
  ['pluginApi', 'crate'],
  ['pluginApi', 'requirement'],
  ['rust', 'channel'],
  ['rust', 'minimum'],
  ['rust', 'target'],
];

/** Returns what is wrong with a parsed targets.json (an empty list when it is fine). */
export function targetsProblems(targets) {
  const problems = [];
  for (const [section, key] of REQUIRED_STRINGS) {
    const value = targets?.[section]?.[key];
    if (typeof value !== 'string' || value === '') problems.push(`${section}.${key} must be a non-empty string`);
  }
  if (problems.length) return problems;
  if (!targets.pumpkin.release.startsWith(`${targets.pumpkin.version}+`)) {
    problems.push(`pumpkin.release "${targets.pumpkin.release}" does not start with pumpkin.version "${targets.pumpkin.version}+"`);
  }
  if (!/^=\d+\.\d+\.\d+$/.test(targets.pluginApi.requirement)) {
    problems.push(`pluginApi.requirement "${targets.pluginApi.requirement}" must pin one version, like "=1.2.3"`);
  }
  if (!/^\d+\.\d+$/.test(targets.rust.minimum)) problems.push(`rust.minimum "${targets.rust.minimum}" must look like "1.97"`);
  if (targets.bedrock && !/^\d+\.\d+\.\d+$/.test(targets.bedrock.version ?? '')) problems.push('bedrock.version must look like "1.2.3"');
  const legacy = targets.legacy;
  if (legacy) {
    if (!/^=\d+\.\d+\.\d+$/.test(legacy.pluginApi?.requirement ?? '')) problems.push('legacy.pluginApi.requirement must pin one version');
    if (legacy.pluginApi?.requirement === targets.pluginApi.requirement) problems.push('legacy.pluginApi.requirement equals the current requirement');
    if (typeof legacy.rust?.target !== 'string' || !legacy.rust.target) problems.push('legacy.rust.target must be a non-empty string');
    if (!Array.isArray(legacy.usedBy) || !legacy.usedBy.length) problems.push('legacy.usedBy must list the fixtures that use it');
  }
  const servers = Object.entries(targets.server ?? {});
  if (!servers.length) problems.push('server must list at least one platform');
  for (const [platform, server] of servers) {
    if (typeof server?.asset !== 'string' || !/^[\w.-]+$/.test(server.asset)) problems.push(`server.${platform}.asset is not a file name`);
    if (!/^[0-9a-f]{64}$/.test(server?.sha256 ?? '')) problems.push(`server.${platform}.sha256 is not a lowercase SHA-256`);
  }
  return problems;
}

/**
 * The targets a folder is held to: the legacy versions for the folders targets.json lists in
 * `legacy.usedBy`, the current ones for everything else.
 */
export function targetsFor(targets, repoPath) {
  if (!targets.legacy?.usedBy?.includes(repoPath)) return targets;
  return {
    ...targets,
    pluginApi: { ...targets.pluginApi, requirement: targets.legacy.pluginApi.requirement },
    rust: { ...targets.rust, target: targets.legacy.rust.target },
  };
}

/** Reads and validates targets.json; throws when it is malformed. */
export function readTargets(file = TARGETS_PATH) {
  const targets = JSON.parse(readText(file));
  const problems = targetsProblems(targets);
  if (problems.length) throw new Error(`${rel(file)}: ${problems.join('; ')}`);
  return targets;
}
