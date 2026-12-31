/**
 * Checks that numbers and versions written in the documents agree with the files they describe.
 * Pure functions: they take text and return the problems, an empty list when there are none.
 */
const REQUIRED_SECTIONS = ['Checklist', 'Verification status'];

const linesOf = (text) => text.replace(/\r\n/g, '\n').split('\n');

/**
 * The cell at the top of a README: "<h3>223</h3>... 30 server · 174 Java player · 19 Bedrock player".
 * The order of the numbers is the same in every language.
 * @param {{server: number, java: number, bedrock: number}} counts
 */
export function scenarioCountProblems(text, counts) {
  const expected = [counts.server + counts.java + counts.bedrock, counts.server, counts.java, counts.bedrock];
  const lines = linesOf(text);
  const index = lines.findIndex((line) => /<h3>\d+<\/h3>.*\bJava\b.*\bBedrock\b/.test(line));
  if (index < 0) return ['the scenario counts (<h3>total</h3> ... server · Java · Bedrock) are missing'];
  const found = (lines[index].replace(/<\/?[a-z][^>]*>/g, ' ').match(/\d+/g) ?? []).map(Number);
  if (found.join() === expected.join()) return [];
  return [`line ${index + 1} says ${found.join(', ')} scenarios (total, server, Java, Bedrock); the scenario files have ${expected.join(', ')}`];
}

/** A README names one version of the collection, "v1.2.3": the one its scenario counts belong to. */
export function versionNoteProblems(text, version) {
  const found = linesOf(text).flatMap((line, index) => [...line.matchAll(/(?<![\w.])v(\d+\.\d+\.\d+)/g)].map((match) => ({ line: index + 1, version: match[1] })));
  if (!found.length) return [`v${version}, the version the scenario counts belong to, is missing`];
  return found.filter((note) => note.version !== version).map((note) => `line ${note.line} says v${note.version}, the registry is at ${version}`);
}

/** The newest entry, "## 1.2.3 - 2026-01-02", describes the version in the registry. */
export function changelogProblems(text, { version, updated }) {
  const first = text.match(/^## (.+?)\s*$/m)?.[1] ?? 'none';
  const expected = `${version} - ${updated}`;
  return first === expected ? [] : [`the first entry is "${first}", the registry is at "${expected}"`];
}

/** eval/README.md: a table row for each task, and the number of tasks in the cost of a run. */
export function evaluationProblems(text, taskIds) {
  const missing = taskIds.filter((id) => !text.includes(`| \`${id}\` |`)).map((id) => `task "${id}" is not in the task table`);
  if (missing.length) return missing;
  const count = text.match(/default of (\d+) tasks/)?.[1];
  return Number(count) === taskIds.length ? [] : [`says ${count ?? 'no number of'} tasks, eval/tasks has ${taskIds.length}`];
}

/** The README promises a checklist and a record of what was verified for every skill. */
export function sectionProblems(titles) {
  return REQUIRED_SECTIONS.filter((section) => !titles.some((title) => title.startsWith(section))).map((section) => `section "## ${section}" is missing`);
}

const numbers = (version) => version.split('+')[0].split('.').map(Number);
const compare = (a, b) => {
  const [left, right] = [numbers(a), numbers(b)];
  return left[0] - right[0] || left[1] - right[1] || left[2] - right[2];
};

/** Newest version that is neither yanked nor a pre-release, from the `versions` of crates.io. */
export function newestStable(versions) {
  const stable = versions.filter((v) => !v.yanked && !v.num.split('+')[0].includes('-')).map((v) => v.num);
  return stable.sort(compare).at(-1) ?? null;
}
