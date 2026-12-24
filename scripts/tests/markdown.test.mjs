import assert from 'node:assert/strict';
import test from 'node:test';
import { fencedBlocks, headings, isContiguousExcerpt, linkTargets, sectionRange, splitFrontmatter } from '../lib/markdown.mjs';

const SOURCE = 'fn a() {\n    one();\n    two();\n}\n\nfn b() {}\n';

test('an excerpt is consecutive whole lines of the file', () => {
  assert.ok(isContiguousExcerpt(['    one();', '    two();'], SOURCE));
  assert.ok(isContiguousExcerpt(['', 'fn a() {', '    one();   ', ''], SOURCE), 'blank edges and trailing spaces are ignored');
  assert.ok(isContiguousExcerpt(['fn a() {', '    one();'], SOURCE.replace(/\n/g, '\r\n')), 'CRLF files match');
});

test('changed, reordered, partial or empty blocks are not excerpts', () => {
  assert.equal(isContiguousExcerpt(['    one();', '    three();'], SOURCE), false);
  assert.equal(isContiguousExcerpt(['    two();', '    one();'], SOURCE), false);
  assert.equal(isContiguousExcerpt(['    one();', '}'], SOURCE), false, 'a skipped line breaks the excerpt');
  assert.equal(isContiguousExcerpt(['one();'], SOURCE), false, 'indentation is part of the line');
  assert.equal(isContiguousExcerpt(['    one()'], SOURCE), false, 'a line must match completely');
  assert.equal(isContiguousExcerpt(['', ''], SOURCE), false);
});

test('fenced blocks keep their info string and line', () => {
  const blocks = fencedBlocks('text\n```rust\nlet a = 1;\n```\n\n```rust,bad\nold();\n```\n~~~\nplain\n~~~\n');
  assert.deepEqual(blocks.map((b) => [b.info, b.line, b.lines]), [
    ['rust', 2, ['let a = 1;']],
    ['rust,bad', 6, ['old();']],
    ['', 9, ['plain']],
  ]);
  assert.throws(() => fencedBlocks('```rust\nnever closed\n'), /never closed/);
});

test('frontmatter, links, headings and sections', () => {
  const doc = '---\nname: x\ndescription: "a: b"\n---\n# T\n\n## Triggers\n- 中文\n\n## Next\n[a](b.md) [c](https://e.org) [d](../out.md "t")\n```sh\n# not a heading [x](y.md)\n```\n';
  const { fields, bodyLine } = splitFrontmatter(doc);
  assert.deepEqual(fields, { name: 'x', description: 'a: b' });
  assert.equal(bodyLine, 5);
  assert.equal(splitFrontmatter('# no frontmatter').fields, null);
  assert.deepEqual(linkTargets(doc), ['b.md', 'https://e.org', '../out.md']);
  assert.deepEqual(headings(doc).map((h) => h.title), ['T', 'Triggers', 'Next']);
  assert.deepEqual(sectionRange(doc, 'Triggers'), { start: 6, end: 9 });
  assert.equal(sectionRange(doc, 'Missing'), null);
});
