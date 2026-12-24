/**
 * The little Markdown that scripts/check-skills.mjs needs: frontmatter, fenced code blocks,
 * links and headings.
 */

/** Chinese, Japanese and Korean characters, including full-width punctuation. */
export const CJK = /[\u3000-\u303f\u3400-\u4dbf\u4e00-\u9fff\uff00-\uffef]/;

/**
 * Splits a document into its YAML frontmatter fields and body. Only `key: value` lines with
 * plain or quoted scalars are supported, which is all a SKILL.md needs.
 * @returns {{ fields: Record<string, string> | null, body: string, bodyLine: number }}
 */
export function splitFrontmatter(text) {
  const match = text.match(/^---\n([\s\S]*?)\n---\n/);
  if (!match) return { fields: null, body: text, bodyLine: 1 };
  const fields = {};
  for (const line of match[1].split('\n')) {
    const pair = line.match(/^([A-Za-z_-]+):\s*(.*)$/);
    if (!pair) throw new Error(`unsupported frontmatter line: ${line}`);
    const value = pair[2].trim();
    const quoted = value.match(/^"(.*)"$/) ?? value.match(/^'(.*)'$/);
    fields[pair[1]] = quoted ? quoted[1] : value;
  }
  return { fields, body: text.slice(match[0].length), bodyLine: match[0].split('\n').length };
}

/**
 * Fenced code blocks of a document.
 * @returns {{ info: string, lines: string[], line: number }[]} `line` is the 1-based line of the opening fence
 */
export function fencedBlocks(text) {
  const blocks = [];
  let open = null;
  text.split('\n').forEach((line, index) => {
    const fence = line.match(/^ {0,3}(`{3,}|~{3,})\s*(.*)$/);
    if (!open) {
      if (fence) open = { marker: fence[1], info: fence[2].trim(), lines: [], line: index + 1 };
      return;
    }
    const closes = fence && fence[1][0] === open.marker[0] && fence[1].length >= open.marker.length && fence[2].trim() === '';
    if (closes) {
      blocks.push({ info: open.info, lines: open.lines, line: open.line });
      open = null;
    } else {
      open.lines.push(line);
    }
  });
  if (open) throw new Error(`code block opened on line ${open.line} is never closed`);
  return blocks;
}

/** The text of a document with the contents of its fenced code blocks blanked out (line numbers kept). */
export function withoutCode(text) {
  let marker = null;
  return text
    .split('\n')
    .map((line) => {
      const fence = line.match(/^ {0,3}(`{3,}|~{3,})\s*(.*)$/);
      if (!marker) {
        if (fence) marker = fence[1];
        return fence ? '' : line;
      }
      if (fence && fence[1][0] === marker[0] && fence[1].length >= marker.length && fence[2].trim() === '') marker = null;
      return '';
    })
    .join('\n');
}

const trimBlankEdges = (lines) => {
  const kept = lines.map((line) => line.trimEnd());
  while (kept.length && kept[0] === '') kept.shift();
  while (kept.length && kept[kept.length - 1] === '') kept.pop();
  return kept;
};

/**
 * Whether `blockLines` appear in `fileText` as consecutive whole lines. Trailing whitespace and
 * blank lines around the block are ignored; indentation and everything else must be identical.
 */
export function isContiguousExcerpt(blockLines, fileText) {
  const block = trimBlankEdges(blockLines);
  if (!block.length) return false;
  const file = fileText.replace(/\r\n/g, '\n').split('\n').map((line) => line.trimEnd());
  for (let start = 0; start + block.length <= file.length; start++) {
    if (block.every((line, offset) => file[start + offset] === line)) return true;
  }
  return false;
}

/** Targets of the inline links and images in a document: `[text](target)`. */
export function linkTargets(text) {
  return [...withoutCode(text).matchAll(/\]\(\s*<?([^)\s>]+)>?(?:\s+"[^"]*")?\s*\)/g)].map((m) => m[1]);
}

/** Headings of a document outside code blocks. */
export function headings(text) {
  return withoutCode(text)
    .split('\n')
    .map((line) => line.match(/^(#{1,6})\s+(.*?)\s*$/))
    .filter(Boolean)
    .map((m) => ({ level: m[1].length, title: m[2] }));
}

/** The body of the section that starts with the heading `title` (any level), without its subsections' headings removed. */
export function sectionRange(text, title) {
  const lines = text.split('\n');
  const start = lines.findIndex((line) => new RegExp(`^#{1,6}\\s+${title.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}\\s*$`).test(line));
  if (start < 0) return null;
  const level = lines[start].match(/^#+/)[0].length;
  let end = lines.length;
  for (let i = start + 1; i < lines.length; i++) {
    const heading = lines[i].match(/^(#{1,6})\s/);
    if (heading && heading[1].length <= level) {
      end = i;
      break;
    }
  }
  return { start, end };
}
