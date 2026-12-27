/**
 * Finds version strings in a text that disagree with targets.json.
 *
 * A line that deliberately names another version (for example the upgrade notes) carries the
 * marker `<!-- not-current -->` and is skipped.
 */
export const NOT_CURRENT = '<!-- not-current -->';

/**
 * Each rule finds candidates with `pattern` (capture group 1, or the whole match) and compares
 * them with `expected(targets)`; a list means any of its entries is fine.
 */
const RULES = [
  {
    what: 'Pumpkin release',
    pattern: /\b\d+\.\d+\.\d+\+\d+(?:\.\d+)*-\d+(?:\.\d+)*/g,
    expected: (t) => t.pumpkin.release,
  },
  {
    what: 'Pumpkin release (URL-encoded)',
    pattern: /\b\d+\.\d+\.\d+%2B\d+(?:\.\d+)*-\d+(?:\.\d+)*/gi,
    expected: (t) => t.pumpkin.release.replace('+', '%2B'),
  },
  {
    what: 'Pumpkin version',
    pattern: /\bPumpkin\s+(?:server\s+)?v?(\d+\.\d+\.\d+)(?![\d.]*[+%])/gi,
    expected: (t) => t.pumpkin.version,
  },
  {
    what: 'plugin API requirement',
    pattern: /\bpumpkin-plugin-api["']?\s*=\s*(?:\{[^}\n]*?\bversion\s*=\s*)?["']([^"']+)["']/g,
    expected: (t) => t.pluginApi.requirement,
  },
  {
    what: 'plugin API version',
    pattern: /\bpumpkin-plugin-api[`"']?\s+v?(\d+\.\d+\.\d+)\b/g,
    expected: (t) => t.pluginApi.requirement.replace(/^=/, ''),
  },
  {
    what: 'compilation target',
    pattern: /\bwasm32-[a-z0-9-]+/g,
    expected: (t) => t.rust.target,
  },
  {
    what: 'minimum Rust version',
    pattern: /\bRust\s+(?:stable\s+)?v?(\d+\.\d+)(?:\.\d+)?\b/gi,
    expected: (t) => t.rust.minimum,
  },
  {
    what: 'minimum Rust version',
    pattern: /\brust-version\s*=\s*"([^"]+)"/g,
    expected: (t) => t.rust.minimum,
  },
  {
    what: 'Bedrock version',
    pattern: /\bBedrock\s+(\d+\.\d+\.\d+)\b/g,
    expected: (t) => t.bedrock?.version ?? [],
  },
  {
    what: 'server SHA-256',
    pattern: /\b[0-9a-f]{64}\b/g,
    expected: (t) => Object.values(t.server).map((server) => server.sha256),
  },
];

/**
 * @returns {{ line: number, what: string, found: string, expected: string }[]}
 */
export function versionMismatches(text, targets) {
  const mismatches = [];
  text.replace(/\r\n/g, '\n').split('\n').forEach((line, index) => {
    if (line.includes(NOT_CURRENT)) return;
    for (const rule of RULES) {
      const expected = [rule.expected(targets)].flat();
      // A rule about something targets.json does not name has nothing to compare with
      if (!expected.length) continue;
      for (const match of line.matchAll(rule.pattern)) {
        const found = match[1] ?? match[0];
        if (!expected.includes(found)) mismatches.push({ line: index + 1, what: rule.what, found, expected: expected.join(' or ') });
      }
    }
  });
  return mismatches;
}
