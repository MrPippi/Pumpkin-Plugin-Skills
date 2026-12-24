import assert from 'node:assert/strict';
import test from 'node:test';
import { parseRegistry } from '../lib/registry.mjs';
import { packageName } from '../lib/templates.mjs';

const YAML = `version: "0.1.0"
updated: "2026-01-02"

# comment
skills:
  - id: one
    version: "1.0.0"
    templates: [one/assets/template, one/assets/other]
    inputs:
      - name: plugin_name
        description: "the: name"
        required: true
    trigger_keywords:
      - "中文"
      - "english words"
  - id: two
    tags: []
`;

test('reads scalars, inline lists, block lists and object lists', () => {
  const registry = parseRegistry(YAML);
  assert.equal(registry.version, '0.1.0');
  assert.deepEqual(registry.skills.map((s) => s.id), ['one', 'two']);
  assert.deepEqual(registry.skills[0].templates, ['one/assets/template', 'one/assets/other']);
  assert.deepEqual(registry.skills[0].inputs, [{ name: 'plugin_name', description: 'the: name', required: true }]);
  assert.deepEqual(registry.skills[0].trigger_keywords, ['中文', 'english words']);
  assert.deepEqual(registry.skills[1].tags, []);
});

test('rejects what it does not understand instead of skipping it', () => {
  assert.throws(() => parseRegistry('skills:\n  - id: a\n   bad: indent\n'), /line 3/);
  assert.throws(() => parseRegistry('skills:\n  - id: a\n    version: "1"\n    version: "2"\n'), /duplicate field/);
  assert.throws(() => parseRegistry('platforms:\n  - id: a\n'), /unknown section/);
});

test('reads the package name of a Cargo.toml', () => {
  assert.equal(packageName('[package]\nname = "my-plugin"\nversion = "0.1.0"\n\n[lib]\nname = "other"\n'), 'my-plugin');
  assert.throws(() => packageName('[lib]\nname = "x"\n'), /no \[package\] name/);
});
