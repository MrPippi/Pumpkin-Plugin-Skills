/**
 * Reader for skills/skills-registry.yml without a YAML dependency.
 *
 * The registry has a fixed layout, which this parser relies on:
 *
 *   key: "scalar"                    top-level scalars
 *   skills:
 *     - id: some-skill               one item per skill (two spaces)
 *       key: "scalar"                fields (four spaces)
 *       key: [a, b]                  inline list
 *       key:                         block list of scalars or of one-level objects (six spaces)
 *         - "scalar"
 *         - name: x
 *           description: "y"
 *
 * Anything else is reported as an error instead of being skipped.
 */
import { REGISTRY_PATH, readText, rel } from './repo.mjs';

const unquote = (value) => {
  const trimmed = value.trim();
  const quoted = trimmed.match(/^"(.*)"$/) ?? trimmed.match(/^'(.*)'$/);
  return quoted ? quoted[1] : trimmed;
};

function parseValue(raw) {
  const value = raw.trim();
  if (value.startsWith('[')) {
    if (!value.endsWith(']')) throw new Error(`unterminated inline list: ${value}`);
    return value.slice(1, -1).split(',').map(unquote).filter((item) => item !== '');
  }
  if (value === 'true') return true;
  if (value === 'false') return false;
  return unquote(value);
}

/**
 * @typedef {{ id: string, version: string, status: string, category: string, description: string,
 *   skill_file: string, examples_file: string, templates: string[], tags: string[],
 *   trigger_keywords: string[], inputs: object[], outputs: object[] }} Skill
 * @returns {{ version: string, updated: string, description: string, skills: Skill[] }}
 */
export function parseRegistry(text) {
  const registry = { skills: [] };
  let section = '';
  let skill = null;
  let list = null; // the block list being filled
  let object = null; // the object item being filled

  text.replace(/\r\n/g, '\n').split('\n').forEach((line, index) => {
    const fail = (message) => {
      throw new Error(`line ${index + 1}: ${message}`);
    };
    if (line.trim() === '' || line.trim().startsWith('#')) return;

    const top = line.match(/^([a-z_]+):\s*(.*)$/);
    if (top) {
      section = top[1];
      skill = null;
      list = null;
      if (top[2] !== '') registry[section] = parseValue(top[2]);
      else if (section !== 'skills') fail(`unknown section "${section}"`);
      return;
    }
    if (section !== 'skills') fail(`unexpected line: ${line}`);

    const item = line.match(/^ {2}- id:\s*(.+)$/);
    if (item) {
      skill = { id: unquote(item[1]) };
      registry.skills.push(skill);
      list = null;
      return;
    }
    if (!skill) fail('expected "  - id: <skill id>"');

    const field = line.match(/^ {4}([a-z_]+):\s*(.*)$/);
    if (field) {
      if (field[1] in skill) fail(`duplicate field "${field[1]}"`);
      list = field[2] === '' ? [] : null;
      skill[field[1]] = list ?? parseValue(field[2]);
      object = null;
      return;
    }
    if (!list) fail(`unexpected line: ${line}`);

    const entry = line.match(/^ {6}- (.+)$/);
    if (entry) {
      const pair = entry[1].match(/^([a-z_]+):\s+(.+)$/);
      object = pair ? { [pair[1]]: parseValue(pair[2]) } : null;
      list.push(object ?? parseValue(entry[1]));
      return;
    }
    const more = line.match(/^ {8}([a-z_]+):\s+(.+)$/);
    if (more && object) {
      object[more[1]] = parseValue(more[2]);
      return;
    }
    fail(`unexpected line: ${line}`);
  });
  return registry;
}

/** Reads the registry; errors name the file. */
export function readRegistry(file = REGISTRY_PATH) {
  try {
    return parseRegistry(readText(file));
  } catch (error) {
    throw new Error(`${rel(file)}: ${error.message}`);
  }
}
