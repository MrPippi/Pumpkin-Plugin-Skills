/**
 * Reads the console output of a Pumpkin server run (scripts/runtime-check.mjs).
 *
 * The exit code says nothing about plugins: a server whose plugin failed to load starts
 * normally and stops with code 0. So the verdict comes from the log.
 */

/** Logged once the server accepts connections. */
export const STARTED = /Server is now running/;
/** Answer of the `plugins` console command. */
export const PLUGIN_LIST = /Plugins \((\d+)\):\s*(.*)$/;
export const NO_PLUGINS = /No plugins are loaded on the server/;

/** Lines the server logs when a plugin is not running afterwards. */
const PLUGIN_FAILURES = [
  /Failed to load plugin/,
  // A reserved plugin name: no "Failed to load plugin" is logged for it
  /ERROR\s+Loader error/,
  /Failed to initialize plugin/,
  /Skipping plugin/,
  /Permission denied for plugin/,
  /is unsigned or invalid/,
  /Plugin initialization task panicked/,
];

// CSI sequences (colours, cursor movement) and OSC sequences (hyperlinks, titles)
const ANSI = /\u001b\[[0-?]*[ -/]*[@-~]|\u001b\][^\u0007\u001b]*(?:\u0007|\u001b\\)|\u001b[@-Z\\-_]/g;

export const stripAnsi = (text) => text.replace(ANSI, '');

/** Console output as lines without colour codes or carriage returns. */
export const toLines = (output) => stripAnsi(output).split('\n').map((line) => line.replace(/\r/g, '').trimEnd());

/** Names in the last answer to `plugins`, or null when the command was never answered. */
export function listedPlugins(lines) {
  let listed = null;
  for (const line of lines) {
    const list = line.match(PLUGIN_LIST);
    if (list) listed = list[2].split(',').map((name) => name.trim()).filter(Boolean);
    else if (NO_PLUGINS.test(line)) listed = [];
  }
  return listed;
}

/**
 * What is wrong with a run. `kind` separates a broken test setup (`startup`, `timeout`, `exit`)
 * from a plugin that did not load (`plugin-failure`) and from unmet expectations (`plugin-list`, `log`).
 *
 * @param {{ lines: string[], exitCode: number | null, timedOut: string | null }} run
 * @param {{ plugins?: string[], log?: string[] }} expect  plugin names `plugins` must list (exactly), and regular expressions the log must match
 * @returns {{ kind: string, message: string }[]}
 */
export function runProblems(run, expect = {}) {
  const problems = [];
  if (run.timedOut) problems.push({ kind: 'timeout', message: `timed out waiting for ${run.timedOut}; the server was killed` });
  if (!run.lines.some((line) => STARTED.test(line))) {
    problems.push({ kind: 'startup', message: 'the server never logged "Server is now running"' });
  }
  if (!run.timedOut && run.exitCode !== 0) problems.push({ kind: 'exit', message: `the server exited with code ${run.exitCode}` });

  for (const line of run.lines) {
    if (PLUGIN_FAILURES.some((pattern) => pattern.test(line))) problems.push({ kind: 'plugin-failure', message: line.trim() });
  }

  if (expect.plugins) {
    const listed = listedPlugins(run.lines);
    const wanted = [...expect.plugins].sort();
    if (!listed) problems.push({ kind: 'plugin-list', message: 'the "plugins" command was not answered' });
    else if (JSON.stringify([...listed].sort()) !== JSON.stringify(wanted)) {
      problems.push({ kind: 'plugin-list', message: `"plugins" lists [${listed.join(', ')}], expected [${wanted.join(', ')}]` });
    }
  }
  for (const pattern of expect.log ?? []) {
    const regex = new RegExp(pattern);
    if (!run.lines.some((line) => regex.test(line))) problems.push({ kind: 'log', message: `no log line matches /${pattern}/` });
  }
  return problems;
}

/**
 * Whether a scenario got the verdict it expects.
 *
 * - verdict "pass": the run has no problems.
 * - verdict "fail": a negative control. The checker must find a plugin failure matching every
 *   pattern in `expect.problems`, and nothing else may be wrong (a server that did not start
 *   proves nothing about the plugin).
 *
 * @returns {{ ok: boolean, problems: { kind: string, message: string }[], notes: string[] }}
 */
export function judge(run, expect) {
  const problems = runProblems(run, expect);
  if (expect.verdict === 'pass') return { ok: problems.length === 0, problems, notes: [] };
  if (expect.verdict !== 'fail') throw new Error(`expect.verdict must be "pass" or "fail", not ${JSON.stringify(expect.verdict)}`);

  const failures = problems.filter((p) => p.kind === 'plugin-failure');
  const others = problems.filter((p) => p.kind !== 'plugin-failure');
  const notes = [];
  if (!failures.length) notes.push('expected the checker to report a plugin failure, but it found none');
  for (const pattern of expect.problems ?? []) {
    if (!failures.some((p) => new RegExp(pattern).test(p.message))) notes.push(`no reported plugin failure matches /${pattern}/`);
  }
  return { ok: notes.length === 0 && others.length === 0, problems: others, notes, detected: failures };
}
