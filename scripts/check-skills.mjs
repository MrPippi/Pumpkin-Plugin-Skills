#!/usr/bin/env node
/**
 * Static checks of the skills. No compiler, no network.
 *
 *   node scripts/check-skills.mjs
 *
 * 1. Registry and folders agree: every folder in skills/ is registered and the other way round.
 * 2. SKILL.md frontmatter: `name` equals the folder, `description` is bilingual; the body is English.
 * 3. Versions in templates, documents and workflows agree with targets.json.
 * 4. Every `rust` code block in a skill document is a contiguous excerpt of a file in that
 *    skill's assets/ (blocks tagged `rust,bad` show mistakes and are not compared).
 * 5. A skill is self-contained: it links and refers to nothing outside its own folder.
 * 6. Workflows pin actions to a full commit SHA.
 * 7. Numbers in the documents agree with the files: scenario counts and version in every README,
 *    the first entry of CHANGELOG.md, the task list in eval/README.md.
 *
 * Exits with 1 and lists every problem when a check fails.
 */
import fs from 'node:fs';
import path from 'node:path';
import { REGISTRY_PATH, REPO_ROOT, SKILLS_DIR, TARGETS_PATH, readTargets, readText, rel, targetsFor } from './lib/repo.mjs';
import { FIXTURES_DIR } from './lib/templates.mjs';
import { readRegistry } from './lib/registry.mjs';
import { CJK, fencedBlocks, headings, isContiguousExcerpt, linkTargets, sectionRange, splitFrontmatter, withoutCode } from './lib/markdown.mjs';
import { versionMismatches } from './lib/versions.mjs';
import { catalogProblems } from './lib/catalog.mjs';
import { changelogProblems, evaluationProblems, scenarioCountProblems, sectionProblems, versionNoteProblems } from './lib/docs.mjs';

const SKILL_ID = /^[a-z0-9]+(?:-[a-z0-9]+)*$/;
const SEMVER = /^\d+\.\d+\.\d+$/;
const MAX_DESCRIPTION = 1024;
const SKILL_LINES_TARGET = 300;
const SKILL_LINES_LIMIT = 500;
const MIN_EXAMPLES = 2;
/** Section of SKILL.md that lists trigger phrases in both languages. */
const TRIGGERS_SECTION = 'Triggers';
/** Info strings of Rust code blocks: compared with the template, or a deliberate mistake. */
const RUST_EXCERPT = 'rust';
const RUST_MISTAKE = 'rust,bad';
/** Repository paths a skill must not mention: they do not exist once the skill is installed alone. */
const REPO_ONLY = /(?:^|[\s`"'(])((?:scripts|verify|\.github|\.cache)\/[\w./-]*|targets\.json|skills-registry\.yml)/;
/** Files outside skills/ whose versions are checked against targets.json. */
/** Every README; README.md is the original, the others are translations of it. */
const READMES = ['README.md', 'README.zh-TW.md', 'README.zh-CN.md', 'README.ja.md', 'README.ko.md', 'README.es.md', 'README.pt-BR.md', 'README.ru.md'];
const VERSIONED_DOCS = [...READMES, 'CLAUDE.md', 'verify/runtime/scenarios.json'];
/** READMEs whose skill table and skill counts must agree with the registry. */
const CATALOG_DOCS = READMES;
/** Scenario files, by the name their count has in the READMEs. */
const SCENARIO_FILES = { server: 'verify/runtime/scenarios.json', java: 'verify/client/scenarios.json', bedrock: 'verify/bedrock-client/scenarios.json' };
const VERSIONED_EXTENSIONS = ['.md', '.toml', '.json', '.yml', '.yaml', '.rs'];

const problems = [];
const warnings = [];
const problem = (file, message) => problems.push(`${rel(file)}: ${message}`);

const isLatin = (text) => /[A-Za-z]{3}/.test(text);
const isBilingual = (text) => CJK.test(text) && isLatin(text);

function filesUnder(dir) {
  return fs.readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const file = path.join(dir, entry.name);
    if (entry.isSymbolicLink()) {
      problem(file, 'symbolic links are not allowed in a skill');
      return [];
    }
    return entry.isDirectory() ? filesUnder(file) : [file];
  });
}

function checkRegistryHeader(registry) {
  if (!SEMVER.test(registry.version ?? '')) problem(REGISTRY_PATH, 'top-level "version" must look like 1.2.3');
  if (!/^\d{4}-\d{2}-\d{2}$/.test(registry.updated ?? '')) problem(REGISTRY_PATH, 'top-level "updated" must be a date (YYYY-MM-DD)');
  if (!registry.skills.length) problem(REGISTRY_PATH, 'no skills are registered');
}

function checkRegistryAgainstFolders(registry) {
  const folders = fs.readdirSync(SKILLS_DIR, { withFileTypes: true }).filter((e) => e.isDirectory()).map((e) => e.name);
  const ids = registry.skills.map((skill) => skill.id);
  for (const id of ids.filter((id, i) => ids.indexOf(id) !== i)) problem(REGISTRY_PATH, `skill "${id}" is registered twice`);
  for (const folder of folders.filter((f) => !ids.includes(f))) problem(path.join(SKILLS_DIR, folder), 'folder is not in the registry');
  for (const id of ids.filter((id) => !folders.includes(id))) problem(REGISTRY_PATH, `skill "${id}" has no folder skills/${id}/`);

  const owners = new Map();
  for (const skill of registry.skills) {
    for (const keyword of skill.trigger_keywords ?? []) {
      const key = keyword.toLowerCase();
      if (owners.has(key)) problem(REGISTRY_PATH, `trigger keyword "${keyword}" is used by both ${owners.get(key)} and ${skill.id}`);
      owners.set(key, skill.id);
    }
  }
  return registry.skills.filter((skill) => folders.includes(skill.id));
}

function checkRegistryEntry(skill) {
  const at = (message) => problem(REGISTRY_PATH, `${skill.id}: ${message}`);
  if (!SKILL_ID.test(skill.id)) at('id must be lowercase words joined by hyphens');
  if (!SEMVER.test(skill.version ?? '')) at('"version" must look like 1.2.3');
  if (skill.status !== 'active') at('"status" must be "active" (unfinished skills are not registered)');
  if (!skill.category) at('"category" is missing');
  if (!isBilingual(skill.description ?? '')) at('"description" must be in both Chinese and English');
  if (skill.skill_file !== `${skill.id}/SKILL.md`) at(`"skill_file" must be ${skill.id}/SKILL.md`);
  if (skill.examples_file !== `${skill.id}/examples.md`) at(`"examples_file" must be ${skill.id}/examples.md`);
  const keywords = skill.trigger_keywords ?? [];
  if (!keywords.some((k) => CJK.test(k)) || !keywords.some((k) => !CJK.test(k))) at('"trigger_keywords" needs Chinese and English entries');
  if (!Array.isArray(skill.templates) || !skill.templates.length) at('"templates" must list at least one Cargo project');
  for (const template of skill.templates ?? []) {
    if (!template.startsWith(`${skill.id}/assets/`)) at(`template "${template}" must be under ${skill.id}/assets/`);
  }
}

function checkFrontmatter(skill, file, text) {
  let parsed;
  try {
    parsed = splitFrontmatter(text);
  } catch (error) {
    problem(file, error.message);
    return text;
  }
  if (!parsed.fields) {
    problem(file, 'no YAML frontmatter (the file must start with ---)');
    return text;
  }
  const { name, description = '' } = parsed.fields;
  if (name !== skill.id) problem(file, `frontmatter name "${name}" must equal the folder name "${skill.id}"`);
  if (!description) problem(file, 'frontmatter description is missing');
  else if (!isBilingual(description)) problem(file, 'frontmatter description must be in both Chinese and English');
  if (description.length > MAX_DESCRIPTION) problem(file, `frontmatter description has ${description.length} characters (limit ${MAX_DESCRIPTION})`);
  return parsed.body;
}

/** The body is English; only the Triggers section of SKILL.md lists phrases in Chinese too. */
function checkEnglish(file, text, allowedSection) {
  const lines = text.split('\n');
  const allowed = allowedSection ? sectionRange(withoutCode(text), allowedSection) : null;
  const { bodyLine } = splitFrontmatter(text);
  lines.forEach((line, index) => {
    if (index + 1 < bodyLine || !CJK.test(line)) return;
    if (allowed && index > allowed.start && index < allowed.end) return;
    problem(file, `line ${index + 1}: skill text is English${allowedSection ? ` outside "${allowedSection}"` : ''}`);
  });
}

function checkExcerpts(skill, file, text, sources) {
  let blocks;
  try {
    blocks = fencedBlocks(text);
  } catch (error) {
    problem(file, error.message);
    return;
  }
  for (const block of blocks) {
    const language = block.info.split(/[\s,]/)[0];
    if (language !== 'rust' || block.info === RUST_MISTAKE) continue;
    if (block.info !== RUST_EXCERPT) {
      problem(file, `line ${block.line}: unknown code block tag "${block.info}" (use "${RUST_EXCERPT}" or "${RUST_MISTAKE}")`);
    } else if (!sources.some((source) => isContiguousExcerpt(block.lines, source.text))) {
      problem(file, `line ${block.line}: rust block is not a contiguous excerpt of a .rs file in ${skill.id}/assets/ (tag it "${RUST_MISTAKE}" if it shows a mistake)`);
    }
  }
}

function checkSelfContained(skillDir, file, text) {
  for (const target of linkTargets(text)) {
    if (/^(?:[a-z][a-z0-9+.-]*:|#)/i.test(target)) continue;
    const resolved = path.resolve(path.dirname(file), decodeURIComponent(target.split('#')[0]));
    if (path.relative(skillDir, resolved).startsWith('..')) problem(file, `link "${target}" leaves the skill folder`);
    else if (!fs.existsSync(resolved)) problem(file, `link "${target}" points to a file that does not exist`);
  }
  text.split('\n').forEach((line, index) => {
    if (line.includes('../')) problem(file, `line ${index + 1}: "../" refers to something outside the skill folder`);
    const repoPath = line.match(REPO_ONLY);
    if (repoPath) problem(file, `line ${index + 1}: "${repoPath[1]}" exists only in this repository, not in an installed skill`);
  });
}

function checkTemplate(skill, template, targets) {
  checkCargoProject(path.join(SKILLS_DIR, ...template.split('/')), targets);
}

/** A template or fixture: an independent Cargo project pinned to the versions in `targets`. */
function checkCargoProject(dir, targets) {
  const manifestPath = path.join(dir, 'Cargo.toml');
  const required = ['Cargo.toml', 'Cargo.lock', '.cargo/config.toml', 'src/lib.rs'];
  const missing = required.filter((name) => !fs.existsSync(path.join(dir, ...name.split('/'))));
  for (const name of missing) problem(path.join(dir, name), 'template file is missing');
  if (missing.length) return;

  const manifest = readText(manifestPath);
  const escaped = targets.pluginApi.crate.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  const dependency = manifest.match(new RegExp(`^${escaped}\\s*=\\s*"([^"]+)"`, 'm'));
  if (!dependency) problem(manifestPath, `must depend on ${targets.pluginApi.crate} = "${targets.pluginApi.requirement}"`);
  else if (dependency[1] !== targets.pluginApi.requirement) problem(manifestPath, `${targets.pluginApi.crate} must be "${targets.pluginApi.requirement}", not "${dependency[1]}"`);
  if (dir.startsWith(SKILLS_DIR) && !/^rust-version\s*=/m.test(manifest)) problem(manifestPath, `must set rust-version = "${targets.rust.minimum}"`);
  if (!/^crate-type\s*=\s*\["cdylib"\]/m.test(manifest)) problem(manifestPath, 'must build a cdylib (crate-type = ["cdylib"])');
  if (/^\[workspace\b/m.test(manifest) || /\bworkspace\s*=\s*true\b/.test(manifest)) problem(manifestPath, 'a template is not part of a workspace');
  if (/\bpath\s*=/.test(manifest.replace(/^\[lib\][\s\S]*?(?=^\[|(?![\s\S]))/m, ''))) problem(manifestPath, 'path dependencies do not exist once the template is copied');

  const configPath = path.join(dir, '.cargo', 'config.toml');
  const target = readText(configPath).match(/^target\s*=\s*"([^"]+)"/m);
  if (target?.[1] !== targets.rust.target) problem(configPath, `[build] target must be "${targets.rust.target}"`);
}

function checkVersions(file, targets) {
  for (const m of versionMismatches(readText(file), targets)) {
    problem(file, `line ${m.line}: ${m.what} "${m.found}" differs from targets.json ("${m.expected}")`);
  }
}

function checkSkill(skill, targets) {
  checkRegistryEntry(skill);
  const skillDir = path.join(SKILLS_DIR, skill.id);
  const files = filesUnder(skillDir);
  const sources = files
    .filter((file) => file.endsWith('.rs') && rel(file).startsWith(`skills/${skill.id}/assets/`))
    .map((file) => ({ file, text: readText(file) }));

  const skillFile = path.join(skillDir, 'SKILL.md');
  const examplesFile = path.join(skillDir, 'examples.md');
  for (const file of [skillFile, examplesFile]) {
    if (!fs.existsSync(file)) problem(file, 'file is missing');
  }

  if (fs.existsSync(skillFile)) {
    const text = readText(skillFile);
    checkFrontmatter(skill, skillFile, text);
    checkEnglish(skillFile, text, TRIGGERS_SECTION);
    if (!headings(text).some((h) => h.title === TRIGGERS_SECTION)) problem(skillFile, `section "## ${TRIGGERS_SECTION}" is missing`);
    for (const message of sectionProblems(headings(text).filter((h) => h.level === 2).map((h) => h.title))) problem(skillFile, message);
    const lineCount = text.trimEnd().split('\n').length;
    if (lineCount > SKILL_LINES_LIMIT) problem(skillFile, `${lineCount} lines (limit ${SKILL_LINES_LIMIT}); move detail to another file of the skill`);
    else if (lineCount > SKILL_LINES_TARGET) warnings.push(`${rel(skillFile)}: ${lineCount} lines (target ${SKILL_LINES_TARGET})`);
  }
  if (fs.existsSync(examplesFile)) {
    const text = readText(examplesFile);
    checkEnglish(examplesFile, text, null);
    const examples = headings(text).filter((h) => h.level === 2).length;
    if (examples < MIN_EXAMPLES) problem(examplesFile, `${examples} example(s) (## headings); at least ${MIN_EXAMPLES} are required`);
  }

  for (const file of files.filter((f) => f.endsWith('.md'))) {
    const text = readText(file);
    checkExcerpts(skill, file, text, sources);
    checkSelfContained(skillDir, file, text);
  }
  for (const template of skill.templates ?? []) checkTemplate(skill, template, targets);
  for (const file of files) {
    const versioned = VERSIONED_EXTENSIONS.includes(path.extname(file)) && path.basename(file) !== 'Cargo.lock';
    if (versioned) checkVersions(file, targets);
  }
}

/** Third-party code in CI is pinned to a commit, with the version it stands for in a comment. */
function checkPinnedActions(file) {
  readText(file).split('\n').forEach((line, index) => {
    const uses = line.match(/^\s*(?:-\s*)?uses:\s*(\S+)(.*)$/);
    if (!uses || uses[1].startsWith('./')) return;
    if (!/@[0-9a-f]{40}$/.test(uses[1]) || !/#\s*v\d+\.\d+\.\d+/.test(uses[2])) {
      problem(file, `line ${index + 1}: "${uses[1]}" must be pinned to a full commit SHA followed by "# v1.2.3"`);
    }
  });
}

/**
 * Test plugins in verify/fixtures/ follow the current versions too. The only exception is a
 * fixture that targets.json names in `legacy.usedBy`: it must use exactly the legacy versions.
 */
function checkFixtures(targets) {
  const names = fs.existsSync(FIXTURES_DIR)
    ? fs.readdirSync(FIXTURES_DIR, { withFileTypes: true }).filter((e) => e.isDirectory()).map((e) => e.name)
    : [];
  for (const used of targets.legacy?.usedBy ?? []) {
    const match = used.match(/^verify\/fixtures\/([\w-]+)$/);
    if (!match || !names.includes(match[1])) problem(TARGETS_PATH, `legacy.usedBy "${used}" is not a folder in verify/fixtures/`);
  }
  for (const name of names) {
    const dir = path.join(FIXTURES_DIR, name);
    const held = targetsFor(targets, `verify/fixtures/${name}`);
    checkCargoProject(dir, held);
    for (const file of filesUnder(dir)) {
      const versioned = VERSIONED_EXTENSIONS.includes(path.extname(file)) && path.basename(file) !== 'Cargo.lock';
      if (versioned) checkVersions(file, held);
    }
  }
}

function checkRepositoryVersions(targets) {
  const workflows = path.join(REPO_ROOT, '.github', 'workflows');
  const files = [
    ...VERSIONED_DOCS.map((name) => path.join(REPO_ROOT, ...name.split('/'))),
    ...(fs.existsSync(workflows) ? fs.readdirSync(workflows).map((name) => path.join(workflows, name)) : []),
  ];
  for (const file of files) {
    if (fs.existsSync(file)) checkVersions(file, targets);
    else problem(file, 'file is missing');
    if (path.dirname(file) === workflows) checkPinnedActions(file);
  }
}

function checkCatalogs(registry) {
  const ids = registry.skills.map((skill) => skill.id);
  const counts = Object.fromEntries(Object.entries(SCENARIO_FILES).map(([name, file]) => [name, JSON.parse(readText(path.join(REPO_ROOT, file))).scenarios.length]));
  for (const name of CATALOG_DOCS) {
    const file = path.join(REPO_ROOT, name);
    const text = readText(file);
    const found = [...catalogProblems(text, ids), ...scenarioCountProblems(text, counts), ...versionNoteProblems(text, registry.version)];
    for (const message of found) problem(file, message);
  }
}

function checkChangelogAndEvaluation(registry) {
  const changelog = path.join(REPO_ROOT, 'CHANGELOG.md');
  for (const message of changelogProblems(readText(changelog), registry)) problem(changelog, message);
  const evaluation = path.join(REPO_ROOT, 'eval', 'README.md');
  const tasks = fs.readdirSync(path.join(REPO_ROOT, 'eval', 'tasks'), { withFileTypes: true }).filter((e) => e.isDirectory()).map((e) => e.name);
  for (const message of evaluationProblems(readText(evaluation), tasks)) problem(evaluation, message);
}

function main() {
  const targets = readTargets();
  const registry = readRegistry();
  checkRegistryHeader(registry);
  const skills = checkRegistryAgainstFolders(registry);
  for (const skill of skills) checkSkill(skill, targets);
  checkFixtures(targets);
  checkRepositoryVersions(targets);
  checkCatalogs(registry);
  checkChangelogAndEvaluation(registry);

  for (const warning of warnings) console.log(`warning: ${warning}`);
  if (problems.length) {
    console.error(problems.map((p) => `FAIL  ${p}`).join('\n'));
    console.error(`\n${problems.length} problem(s). Versions come from ${rel(TARGETS_PATH)}.`);
    process.exit(1);
  }
  console.log(`OK  ${skills.length} skill(s): ${skills.map((s) => s.id).join(', ')}`);
}

try {
  main();
} catch (error) {
  console.error(error.message);
  process.exit(1);
}
