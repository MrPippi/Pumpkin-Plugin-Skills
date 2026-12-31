#!/usr/bin/env node
/**
 * Lets an AI coding agent solve the evaluation tasks, with and without this repo's skills.
 *
 *   node scripts/eval-generate.mjs --dry-run                         lists the runs, starts nothing
 *   node scripts/eval-generate.mjs [--tasks a,b] [--conditions skills,none] [--repeat 3] [--model sonnet] [--out DIR] [--give-target]
 *
 * THIS SPENDS MONEY: every run is a Claude Code session (`claude -p`) billed to the plan or API
 * key `claude` is logged in to. Default: every task x 2 conditions x 3 repeats; --dry-run counts
 * the sessions.
 *
 * Each run gets a new folder outside this repository: the task's starting project when it has
 * one, and for the `skills` condition every skill copied to .claude/skills/<id>/ (the layout
 * `npx skills add` installs). The agent has the file tools, the Skill tool, web search and fetch,
 * and a shell that may only run `cargo`. User settings, hooks, plugins and MCP servers are left out
 * (--setting-sources project, --strict-mcp-config); what was actually loaded is read back from
 * the transcript: a run that saw an MCP server or the wrong set of this repo's skills is marked
 * as contaminated, and the scorer drops runs whose other loaded skills and plugins differ.
 */
import { spawn, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { CACHE_DIR, SKILLS_DIR, readTargets } from './lib/repo.mjs';
import { readRegistry } from './lib/registry.mjs';
import { CONDITIONS, ENVIRONMENT_NOTE, targetNote, contamination, environment, loadTasks, readTranscript } from './lib/eval.mjs';

const RUN_TIMEOUT_MS = 40 * 60 * 1000;
const TOOLS = 'Read,Write,Edit,Glob,Grep,Skill,Bash,WebSearch,WebFetch';
/**
 * Allowed without asking, in both conditions: `cargo` as the only shell command and reading the web.
 */
const ALLOWED = ['Bash(cargo:*)', 'WebSearch', 'WebFetch'];
/** Not copied back from the agent's folder: build output and the installed skills. */
const LEFT_BEHIND = new Set(['target', '.claude', '.git']);

/** Flags that take a value, and flags that do not. Anything else is refused: a mistyped flag must not start paid sessions. */
const VALUE_FLAGS = ['tasks', 'conditions', 'repeat', 'model', 'out'];
const PLAIN_FLAGS = ['dry-run', 'give-target'];

function unknownArgs(argv) {
  const unknown = [];
  for (let i = 0; i < argv.length; i += 1) {
    const name = argv[i].startsWith('--') ? argv[i].slice(2) : null;
    if (name && VALUE_FLAGS.includes(name)) i += 1;
    else if (!name || !PLAIN_FLAGS.includes(name)) unknown.push(argv[i]);
  }
  return unknown;
}

function parseArgs(argv) {
  const unknown = unknownArgs(argv);
  if (unknown.length) throw new Error(`Unknown argument(s): ${unknown.join(', ')} (see the top of this file; nothing was started)`);
  const value = (name, fallback) => {
    const i = argv.indexOf(`--${name}`);
    return i >= 0 && argv[i + 1] ? argv[i + 1] : fallback;
  };
  const list = (name, fallback) => value(name, fallback).split(',').map((s) => s.trim()).filter(Boolean);
  const conditions = list('conditions', CONDITIONS.join(','));
  const bad = conditions.filter((c) => !CONDITIONS.includes(c));
  if (bad.length) throw new Error(`Unknown condition(s): ${bad.join(', ')} (expected ${CONDITIONS.join(', ')})`);
  const repeat = Number(value('repeat', '3'));
  if (!Number.isInteger(repeat) || repeat < 1) throw new Error('--repeat must be a positive integer');
  const stamp = new Date().toISOString().replace(/[:.]/g, '-').slice(0, 19);
  return {
    tasks: list('tasks', ''),
    conditions,
    repeat,
    model: value('model', 'sonnet'),
    out: path.resolve(value('out', path.join(CACHE_DIR, 'eval', stamp))),
    dryRun: argv.includes('--dry-run'),
    giveTarget: argv.includes('--give-target'),
  };
}

function prepareWorkspace(task, condition, name, skillIds) {
  const workspace = fs.mkdtempSync(path.join(os.tmpdir(), `pumpkin-eval-${name}-`));
  if (task.workspace) fs.cpSync(path.join(task.dir, task.workspace), workspace, { recursive: true, filter: (from) => path.basename(from) !== 'target' });
  // Project settings, the same in both conditions; user settings are not loaded at all
  fs.mkdirSync(path.join(workspace, '.claude'), { recursive: true });
  fs.writeFileSync(path.join(workspace, '.claude', 'settings.json'), `${JSON.stringify({ permissions: { allow: ALLOWED } }, null, 2)}\n`);
  if (condition === 'skills') {
    for (const id of skillIds) fs.cpSync(path.join(SKILLS_DIR, id), path.join(workspace, '.claude', 'skills', id), { recursive: true });
  }
  return workspace;
}

/** Runs `claude -p` in the workspace; resolves with the transcript lines. */
function runAgent(workspace, prompt, model, transcriptFile) {
  const args = [
    '-p', prompt,
    '--model', model,
    '--tools', TOOLS,
    '--allowedTools', ALLOWED.join(','),
    '--permission-mode', 'acceptEdits',
    '--setting-sources', 'project',
    '--strict-mcp-config',
    '--no-session-persistence',
    '--output-format', 'stream-json',
    '--verbose',
  ];
  return new Promise((resolve, reject) => {
    const child = spawn('claude', args, { cwd: workspace, stdio: ['ignore', 'pipe', 'pipe'] });
    const out = fs.createWriteStream(transcriptFile);
    let text = '';
    let stderr = '';
    child.stdout.on('data', (chunk) => {
      text += chunk.toString('utf8');
      out.write(chunk);
    });
    child.stderr.on('data', (chunk) => (stderr += chunk.toString('utf8')));
    const timer = setTimeout(() => child.kill('SIGKILL'), RUN_TIMEOUT_MS);
    child.on('error', (error) => {
      clearTimeout(timer);
      out.end();
      reject(new Error(`could not start claude: ${error.message}`));
    });
    child.on('close', (code) => {
      clearTimeout(timer);
      out.end(() => {
        if (code !== 0 && !text.includes('"type":"result"')) reject(new Error(`claude exited with code ${code}: ${stderr.trim().slice(0, 500)}`));
        else resolve(text.split(/\r?\n/));
      });
    });
  });
}

async function main() {
  const options = parseArgs(process.argv.slice(2));
  const skillIds = readRegistry().skills.map((skill) => skill.id);
  const tasks = loadTasks(options.tasks, skillIds);
  const runs = tasks.flatMap((task) =>
    Array.from({ length: options.repeat }, (_, i) => options.conditions.map((condition) => ({ task, condition, n: i + 1 }))).flat(),
  );
  // With --give-target both conditions are told the build facts, so that what remains is how the plugin is written
  const note = ENVIRONMENT_NOTE + (options.giveTarget ? targetNote(readTargets()) : '');
  console.log(`${runs.length} agent session(s): ${tasks.length} task(s) x ${options.conditions.length} condition(s) x ${options.repeat}, model ${options.model}`);
  if (options.dryRun) {
    for (const run of runs) console.log(`  ${run.task.id}-${run.condition}-${run.n}`);
    console.log('dry run: nothing was started');
    return;
  }

  // The agents inherit this PATH. Without cargo on it every session writes code it cannot compile,
  // which is a different experiment from the one the results are compared with.
  const cargo = spawnSync('cargo', ['--version'], { encoding: 'utf8' });
  if (cargo.error || cargo.status !== 0) throw new Error('cargo is not on PATH: the agents could not build anything (nothing was started)');

  fs.mkdirSync(options.out, { recursive: true });
  console.log(`writing to ${options.out}`);
  let failures = 0;
  for (const { task, condition, n } of runs) {
    const name = `${task.id}-${condition}-${n}`;
    const dir = path.join(options.out, task.id, `${condition}-${n}`);
    fs.rmSync(dir, { recursive: true, force: true });
    fs.mkdirSync(dir, { recursive: true });
    const workspace = prepareWorkspace(task, condition, name, skillIds);
    const started = Date.now();
    let session = null;
    let error = null;
    try {
      session = readTranscript(await runAgent(workspace, note + task.prompt, options.model, path.join(dir, 'transcript.jsonl')));
      fs.cpSync(workspace, path.join(dir, 'project'), { recursive: true, filter: (from) => !LEFT_BEHIND.has(path.basename(from)) });
    } catch (e) {
      error = e.message;
      failures += 1;
    } finally {
      // A build the agent left running can still hold files; that must not end the whole run
      try {
        fs.rmSync(workspace, { recursive: true, force: true, maxRetries: 5, retryDelay: 500 });
      } catch (e) {
        console.error(`could not remove ${workspace}: ${e.message}`);
      }
    }
    const contaminated = session ? contamination(condition, session, skillIds) : [];
    const meta = { task: task.id, condition, repeat: n, model: options.model, skill: task.skill, session, contaminated, environment: session ? environment(session, skillIds) : null, givenTarget: options.giveTarget, error, seconds: Math.round((Date.now() - started) / 1000) };
    fs.writeFileSync(path.join(dir, 'meta.json'), `${JSON.stringify(meta, null, 2)}\n`);
    const used = session?.skillsUsed?.length ? ` skills=${session.skillsUsed.join('+')}` : '';
    const flag = contaminated.length ? ` CONTAMINATED: ${contaminated.join('; ')}` : '';
    console.log(`${error ? 'ERROR' : 'done '} ${name} (${meta.seconds} s${used})${error ? `: ${error}` : ''}${flag}`);
  }
  if (failures) process.exit(1);
}

main().catch((error) => {
  console.error(error.message);
  process.exit(1);
});
