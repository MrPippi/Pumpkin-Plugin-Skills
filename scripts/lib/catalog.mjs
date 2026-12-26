/**
 * Checks that a README's skill catalog agrees with the registry: one table row per registered
 * skill, no row for anything else, and every skill count written in the text.
 */
const ROW_LINK = /\]\(skills\/([a-z0-9-]+)\/SKILL\.md\)\s*\|/g;
const BADGE = /badge\/skills-(\d+)-/;
/** Counts in prose: "10 skills", "all 10 skills", "共 10 個技能", "全部 10 個技能". */
const PROSE_COUNTS = [/\b(\d+) skills\b/g, /(\d+) 個技能/g];

/**
 * @param {string} text the README
 * @param {string[]} skillIds ids of the registered skills
 * @returns {string[]} problems, empty when the catalog agrees with the registry
 */
export function catalogProblems(text, skillIds) {
  const problems = [];
  const rows = text.replace(/\r\n/g, '\n').split('\n').flatMap((line) => [...line.matchAll(ROW_LINK)].map((match) => match[1]));
  for (const id of skillIds) {
    const times = rows.filter((row) => row === id).length;
    if (times === 0) problems.push(`skill "${id}" is not in the skill table`);
    if (times > 1) problems.push(`skill "${id}" is in the skill table ${times} times`);
  }
  for (const id of [...new Set(rows)].filter((row) => !skillIds.includes(row))) problems.push(`the skill table links to "${id}", which is not registered`);

  const badge = text.match(BADGE);
  if (!badge) problems.push('the skills badge (badge/skills-<count>-) is missing');
  else if (Number(badge[1]) !== skillIds.length) problems.push(`the skills badge says ${badge[1]}, the registry has ${skillIds.length}`);

  text.replace(/\r\n/g, '\n').split('\n').forEach((line, index) => {
    for (const pattern of PROSE_COUNTS) {
      for (const match of line.matchAll(pattern)) {
        if (Number(match[1]) !== skillIds.length) problems.push(`line ${index + 1} says ${match[1]} skills, the registry has ${skillIds.length}`);
      }
    }
  });
  return problems;
}
