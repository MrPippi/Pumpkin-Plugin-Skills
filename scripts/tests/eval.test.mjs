import assert from 'node:assert/strict';
import { test } from 'node:test';
import { contamination, environment, environmentDrift, loadTasks, readTranscript, targetNote } from '../lib/eval.mjs';
import { readRegistry } from '../lib/registry.mjs';

const line = (value) => JSON.stringify(value);
const init = (extra) => line({ type: 'system', subtype: 'init', tools: ['Read', 'Bash'], skills: [], plugins: [], mcp_servers: [], ...extra });
const SKILLS = ['pumpkin-project-setup', 'pumpkin-menu-gui'];

test('every task is valid and names a registered skill', () => {
  const tasks = loadTasks([], readRegistry().skills.map((s) => s.id));
  assert.deepEqual(tasks.map((t) => t.id), ['block-marker', 'bread-shop', 'chat-and-blocks', 'coins-sidebar', 'countdown', 'event-world', 'fair-fights', 'floating-text', 'home-and-heal', 'item-trade', 'minimal-plugin', 'points-command', 'saved-data', 'shop-menu', 'upgrade-from-0-2']);
  for (const task of tasks) assert.ok(!/skill|SKILL\.md|wasm32|pumpkin-plugin-api = /.test(task.prompt.replace('pumpkin-plugin-api 0.2.1', '')), `${task.id}: the prompt must not hint at the solution`);
});

test('an unknown task is refused', () => {
  assert.throws(() => loadTasks(['nope'], SKILLS), /Unknown task/);
});

test('the transcript reports invoked skills, commands and the result', () => {
  const session = readTranscript([
    init({ skills: SKILLS }),
    'not json',
    line({ type: 'assistant', message: { content: [{ type: 'tool_use', name: 'Skill', input: { skill: 'pumpkin-menu-gui' } }, { type: 'tool_use', name: 'Bash', input: { command: 'cargo build --release' } }] } }),
    line({ type: 'result', num_turns: 7, total_cost_usd: 0.5, is_error: false }),
  ]);
  assert.deepEqual(session.skillsUsed, ['pumpkin-menu-gui']);
  assert.deepEqual(session.commands, ['cargo build --release']);
  assert.equal(session.turns, 7);
  assert.equal(session.finished, true);
});

test('a clean run of each condition is not contaminated', () => {
  assert.deepEqual(contamination('skills', readTranscript([init({ skills: SKILLS })]), SKILLS), []);
  assert.deepEqual(contamination('none', readTranscript([init({})]), SKILLS), []);
});

test('contamination is reported', () => {
  assert.match(contamination('none', readTranscript([init({ skills: ['pumpkin-menu-gui'] })]), SKILLS)[0], /"none" condition saw skills/);
  assert.match(contamination('none', readTranscript([init({ mcp_servers: [{ name: 'github' }] })]), SKILLS)[0], /MCP servers were loaded/);
  assert.match(contamination('skills', readTranscript([init({ skills: ['pumpkin-menu-gui'] })]), SKILLS)[0], /1 of 2 skills/);
  assert.match(contamination('none', readTranscript([]), SKILLS)[0], /no init event/);
});

test('what Claude Code loads by itself is not contamination, but must be the same in every run', () => {
  const builtIn = { skills: ['deep-research'], plugins: [{ name: 'cc-plugin-privacy' }] };
  const withSkills = readTranscript([init({ ...builtIn, skills: [...SKILLS, 'deep-research'] })]);
  const without = readTranscript([init(builtIn)]);
  const extra = readTranscript([init({ ...builtIn, plugins: [{ name: 'cc-plugin-privacy' }, { name: 'superpowers' }] })]);
  assert.deepEqual(contamination('skills', withSkills, SKILLS), []);
  assert.deepEqual(contamination('none', without, SKILLS), []);
  assert.equal(environment(withSkills, SKILLS), environment(without, SKILLS));
  const runs = [['a', withSkills], ['b', without], ['c', extra]].map(([name, session]) => ({ name, environment: environment(session, SKILLS) }));
  assert.deepEqual(environmentDrift(runs), ['c']);
});

test('the optional note names the target and the crate requirement of targets.json', () => {
  const note = targetNote({ rust: { target: 'wasm32-wasip3' }, pluginApi: { requirement: '=0.3.0' } });
  assert.match(note, /`wasm32-wasip3`/);
  assert.match(note, /`=0\.3\.0`/);
});
