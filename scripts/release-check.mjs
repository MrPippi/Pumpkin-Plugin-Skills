#!/usr/bin/env node
/**
 * Run before a release. Checks what check-skills.mjs cannot, because it needs the network, and
 * prints what has to be read by hand. Changes nothing and publishes nothing.
 *
 *   node scripts/release-check.mjs
 *
 * 1. The working tree is clean, on main, and equal to origin/main.
 * 2. The version of the registry has no tag yet.
 * 3. The newest run of every workflow on main passed, and none is older than the commits that
 *    concern it (a workflow only runs when its files change).
 * 4. Links in the documents lead somewhere.
 * 5. Newer releases of what is pinned. These are notes, not failures: an upgrade is a decision.
 *
 * Exits with 1 when 1 to 4 find a problem. Run check-skills.mjs and the other checks as well.
 */
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { REPO_ROOT, readTargets, readText } from './lib/repo.mjs';
import { readRegistry } from './lib/registry.mjs';
import { linkTargets } from './lib/markdown.mjs';
import { newestStable } from './lib/docs.mjs';

const REPOSITORY = 'MrPippi/Pumpkin-Plugin-Skills';
const HEADERS = { 'User-Agent': 'release-check' };
const TIMEOUT_MS = 20_000;
const TRIES = 2;
const WORKFLOWS_DIR = path.join(REPO_ROOT, '.github', 'workflows');

/** What no script can judge. Every point comes from a mistake that was found in these documents. */
const READ_BY_HAND = [
  'README.md and its translations: is every claim about "every skill", "every project", "every change" still true?',
  'README.md: do the evaluation numbers and sentences still hold after the newest run in eval/RESULTS.md?',
  'CLAUDE.md, README.md: do the descriptions of folders, scripts and workflow triggers match the files?',
  'SKILL.md, "not run" and "source only" rows: is it still so, and is the reason given still the reason?',
  'SKILL.md: does a sentence such as "only these were run" contradict another row or a newer scenario?',
  'eval/README.md, comments at the top of scripts/*.mjs: can the test clients still not do what they are said not to do?',
  'CLAUDE.md, Cargo.toml comments: has a condition such as "until a version is published" been met? See the notes above.',
  'CHANGELOG.md: is every change since the last release in it?',
];

const git = (...args) => execFileSync('git', args, { cwd: REPO_ROOT, encoding: 'utf8' }).trim();

async function request(url) {
  for (let attempt = 1; ; attempt += 1) {
    try {
      return await fetch(url, { headers: HEADERS, signal: AbortSignal.timeout(TIMEOUT_MS) });
    } catch (error) {
      if (attempt === TRIES) throw new Error(`${url}: ${error.cause?.code ?? error.name}`);
    }
  }
}

async function json(url) {
  const response = await request(url);
  if (!response.ok) throw new Error(`${url}: HTTP ${response.status}`);
  return response.json();
}

function treeProblems() {
  git('fetch', '--quiet', 'origin', 'main');
  const problems = [];
  if (git('status', '--porcelain')) problems.push('the working tree has uncommitted changes');
  if (git('rev-parse', '--abbrev-ref', 'HEAD') !== 'main') problems.push('not on main');
  if (git('rev-parse', 'HEAD') !== git('rev-parse', 'origin/main')) problems.push('HEAD is not origin/main');
  return problems;
}

function tagProblems(version) {
  return git('ls-remote', '--tags', 'origin', `refs/tags/v${version}`) ? [`v${version} is already tagged: raise the version of the registry`] : [];
}

/** Paths in the `push` trigger of a workflow; empty when it runs on every push. */
function triggerPaths(text) {
  const push = text.match(/^ {2}push:\n((?: {4,}.*\n)*)/m)?.[1] ?? '';
  return [...push.matchAll(/^\s+- "([^"]+)"$/gm)].map((match) => match[1]);
}

async function workflowProblems(file) {
  const paths = triggerPaths(readText(path.join(WORKFLOWS_DIR, file)));
  const { workflow_runs: runs } = await json(`https://api.github.com/repos/${REPOSITORY}/actions/workflows/${file}/runs?branch=main&per_page=1`);
  if (!runs.length) return [`${file} has never run on main`];
  const [{ head_sha: sha, status, conclusion }] = runs;
  const short = sha.slice(0, 7);
  if (status !== 'completed') return [`${file} is still running on ${short}`];
  if (conclusion !== 'success') return [`${file} ended with "${conclusion}" on ${short}`];
  const changed = git('log', '--oneline', `${sha}..origin/main`, '--', ...paths.map((p) => `:(glob)${p}`));
  return changed ? [`${file} last passed on ${short}, but its files changed after that`] : [];
}

async function linkProblems() {
  const documents = git('ls-files', '*.md').split('\n');
  const external = new Map();
  const problems = [];
  for (const document of documents) {
    for (const target of linkTargets(readText(path.join(REPO_ROOT, document)))) {
      if (/^https?:/.test(target)) external.set(target.split('#')[0], document);
      else if (!/^(?:#|[a-z][a-z0-9+.-]*:)/i.test(target)) {
        const file = path.resolve(REPO_ROOT, path.dirname(document), decodeURIComponent(target.split('#')[0]));
        if (!fs.existsSync(file)) problems.push(`${document}: "${target}" does not exist`);
      }
    }
  }
  const results = await Promise.all([...external].map(async ([url, document]) => {
    try {
      const response = await request(url);
      return response.status < 400 ? [] : [`${document}: ${url} answers HTTP ${response.status}`];
    } catch (error) {
      return [`${document}: ${error.message}`];
    }
  }));
  return [...problems, ...results.flat()];
}

async function pinnedNotes(targets) {
  const crate = async (name) => newestStable((await json(`https://crates.io/api/v1/crates/${name}`)).versions);
  const client = readText(path.join(REPO_ROOT, 'verify', 'client', 'Cargo.toml')).match(/^azalea = .*$/m)?.[0];
  const bedrock = JSON.parse(readText(path.join(REPO_ROOT, 'verify', 'bedrock-client', 'package.json'))).dependencies;
  const [server, api, azalea, bedrockProtocol] = await Promise.all([
    json(`https://api.github.com/repos/${targets.pumpkin.repository}/releases/latest`).then((release) => release.tag_name),
    crate(targets.pluginApi.crate),
    crate('azalea'),
    json('https://registry.npmjs.org/bedrock-protocol/latest').then((pkg) => pkg.version),
  ]);
  return [
    `Pumpkin: pinned ${targets.pumpkin.release}, newest ${server}`,
    `${targets.pluginApi.crate}: pinned ${targets.pluginApi.requirement}, newest ${api}`,
    `azalea: ${client ?? 'not found in verify/client/Cargo.toml'}; newest on crates.io ${azalea}`,
    `bedrock-protocol: pinned ${bedrock['bedrock-protocol']}, newest ${bedrockProtocol}`,
  ];
}

async function main() {
  const targets = readTargets();
  const { version } = readRegistry();
  const workflows = fs.readdirSync(WORKFLOWS_DIR);
  const [notes, links, ...runs] = await Promise.all([pinnedNotes(targets), linkProblems(), ...workflows.map(workflowProblems)]);
  const problems = [...treeProblems(), ...tagProblems(version), ...runs.flat(), ...links];

  console.log(`Release check of v${version}\n\nPinned versions:\n${notes.map((note) => `  - ${note}`).join('\n')}`);
  console.log(`\nTo be read by hand:\n${READ_BY_HAND.map((point) => `  [ ] ${point}`).join('\n')}\n`);
  if (problems.length) {
    console.error(problems.map((p) => `FAIL  ${p}`).join('\n'));
    process.exitCode = 1;
    return;
  }
  console.log('OK  tree, tag, workflow runs and links. The list above is still to be read.');
}

try {
  await main();
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
