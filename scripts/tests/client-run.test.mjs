import assert from 'node:assert/strict';
import { test } from 'node:test';
import { partOf } from '../lib/client-run.mjs';

const items = Array.from({ length: 20 }, (_, i) => i);

test('the parts hold every scenario exactly once', () => {
  const parts = [1, 2, 3, 4, 5, 6].map((n) => partOf(items, `${n}/6`));
  assert.deepEqual(parts.flat().sort((a, b) => a - b), items);
  assert.deepEqual(parts.map((p) => p.length), [4, 4, 3, 3, 3, 3]);
});

test('a part that does not exist is refused', () => {
  for (const part of ['0/6', '7/6', '2', 'x/6', '', '1/0', '2/6/1']) assert.throws(() => partOf(items, part), /--part/);
  assert.throws(() => partOf([1], '2/2'), /holds none/);
});
