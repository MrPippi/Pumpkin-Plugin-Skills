import assert from 'node:assert/strict';
import test from 'node:test';
import { catalogProblems } from '../lib/catalog.mjs';

const IDS = ['pumpkin-a', 'pumpkin-b'];
const readme = (count, ids) =>
  [`[![Skills](https://img.shields.io/badge/skills-${count}-blue)](#skill-catalog)`, ...ids.map((id) => `| X | [\`${id}\`](skills/${id}/SKILL.md) | does things |`)].join('\n');

test('a README that lists every registered skill once has no problem', () => {
  assert.deepEqual(catalogProblems(readme(2, IDS), IDS), []);
});

test('a registered skill without a row is reported', () => {
  assert.deepEqual(catalogProblems(readme(2, ['pumpkin-a']), IDS), ['skill "pumpkin-b" is not in the skill table']);
});

test('a row for a skill that is not registered is reported', () => {
  assert.deepEqual(catalogProblems(readme(2, [...IDS, 'pumpkin-gone']), IDS), ['the skill table links to "pumpkin-gone", which is not registered']);
});

test('a skill listed twice is reported', () => {
  assert.deepEqual(catalogProblems(readme(2, [...IDS, 'pumpkin-a']), IDS), ['skill "pumpkin-a" is in the skill table 2 times']);
});

test('a count that differs from the registry is reported, in the badge and in prose', () => {
  assert.deepEqual(catalogProblems(readme(3, IDS), IDS), ['the skills badge says 3, the registry has 2']);
  assert.deepEqual(catalogProblems(`${readme(2, IDS)}\nIndex of all 9 skills\n共 9 個技能`, IDS), [
    'line 4 says 9 skills, the registry has 2',
    'line 5 says 9 skills, the registry has 2',
  ]);
});

test('a README without the badge is reported', () => {
  assert.deepEqual(catalogProblems(readme(2, IDS).split('\n').slice(1).join('\n'), IDS), ['the skills badge (badge/skills-<count>-) is missing']);
});
