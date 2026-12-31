import assert from 'node:assert/strict';
import test from 'node:test';
import { changelogProblems, evaluationProblems, newestStable, scenarioCountProblems, sectionProblems, versionNoteProblems } from '../lib/docs.mjs';

const COUNTS = { server: 3, java: 20, bedrock: 7 };
const cell = (total, java) => `<td align="center"><h3>16</h3>skills</td>\n<td align="center"><h3>${total}</h3>scenarios<br>3 server · ${java} Java player · 7 Bedrock player</td>`;

test('scenario counts that agree with the scenario files are fine', () => {
  assert.deepEqual(scenarioCountProblems(cell(30, 20), COUNTS), []);
});

test('a wrong total or part is reported', () => {
  assert.deepEqual(scenarioCountProblems(cell(29, 19), COUNTS), ['line 2 says 29, 3, 19, 7 scenarios (total, server, Java, Bedrock); the scenario files have 30, 3, 20, 7']);
});

test('a README without the scenario counts is reported', () => {
  assert.deepEqual(scenarioCountProblems('nothing here', COUNTS), ['the scenario counts (<h3>total</h3> ... server · Java · Bedrock) are missing']);
});

test('the version beside the counts is the one of the registry', () => {
  assert.deepEqual(versionNoteProblems('Counts are those of v1.2.3.', '1.2.3'), []);
  assert.deepEqual(versionNoteProblems('a\nCounts are those of v1.2.2.', '1.2.3'), ['line 2 says v1.2.2, the registry is at 1.2.3']);
  assert.deepEqual(versionNoteProblems('no version', '1.2.3'), ['v1.2.3, the version the scenario counts belong to, is missing']);
});

test('the first changelog entry is the version and date of the registry', () => {
  const registry = { version: '1.2.3', updated: '2026-01-02' };
  assert.deepEqual(changelogProblems('# Changelog\n\n## 1.2.3 - 2026-01-02\n\n## 1.2.2 - 2026-01-01\n', registry), []);
  assert.deepEqual(changelogProblems('# Changelog\n\n## 1.2.2 - 2026-01-01\n', registry), ['the first entry is "1.2.2 - 2026-01-01", the registry is at "1.2.3 - 2026-01-02"']);
  assert.deepEqual(changelogProblems('# Changelog\n', registry), ['the first entry is "none", the registry is at "1.2.3 - 2026-01-02"']);
});

test('the evaluation documents list every task and count them right', () => {
  const table = '| `a` | x |\n| `b` | y |\n';
  assert.deepEqual(evaluationProblems(`${table}84 sessions for the default of 2 tasks`, ['a', 'b']), []);
  assert.deepEqual(evaluationProblems(`${table}the default of 3 tasks`, ['a', 'b', 'c']), ['task "c" is not in the task table']);
  assert.deepEqual(evaluationProblems(`${table}the default of 3 tasks`, ['a', 'b']), ['says 3 tasks, eval/tasks has 2']);
});

test('a skill has a checklist and a verification status', () => {
  assert.deepEqual(sectionProblems(['Purpose', 'Checklist for a new menu', 'Verification status']), []);
  assert.deepEqual(sectionProblems(['Purpose', 'Checklist']), ['section "## Verification status" is missing']);
});

test('the newest stable version ignores yanked ones, pre-releases and the order of the list', () => {
  const versions = [
    { num: '0.9.0' }, { num: '0.10.0+mc26.4' }, { num: '0.11.0', yanked: true }, { num: '0.12.0-beta.1+mc27' },
  ];
  assert.equal(newestStable(versions), '0.10.0+mc26.4');
  assert.equal(newestStable([]), null);
});
