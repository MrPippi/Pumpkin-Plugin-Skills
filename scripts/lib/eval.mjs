/**
 * Shared parts of the skill evaluation (scripts/eval-generate.mjs, scripts/eval-score.mjs).
 */
import fs from 'node:fs';
import path from 'node:path';
import { REPO_ROOT, readText, rel } from './repo.mjs';

export const EVAL_DIR = path.join(REPO_ROOT, 'eval');
export const TASKS_DIR = path.join(EVAL_DIR, 'tasks');
/** `skills`: every skill of this repo installed in the project. `none`: no skills. Nothing else differs. */
export const CONDITIONS = ['skills', 'none'];
/**
 * Claude Code refuses to write into `.cargo/` in headless mode (a "sensitive file"; an allow rule
 * does not lift it). The agent writes that folder under this name instead and the grader renames
 * it before building. Said to both conditions, in front of every task.
 */
export const CARGO_DIR_STAND_IN = 'dot-cargo';
export const ENVIRONMENT_NOTE = `About this environment: you cannot create or change files in a folder named \`.cargo\` here. If the project needs files in \`.cargo/\`, write them into a folder named \`${CARGO_DIR_STAND_IN}/\` instead; it is renamed to \`.cargo/\` before the project is built and judged. The only shell command you can run is \`cargo\`.\n\n`;

/**
 * Optional second note (`--give-target`): the two facts most runs without skills got wrong in the
 * first evaluation. Given to both conditions, it takes them out of the comparison.
 */
export const targetNote = (targets) =>
  `The plugin must be compiled for the Rust target \`${targets.rust.target}\` and depend on the crate \`pumpkin-plugin-api\` with the requirement \`${targets.pluginApi.requirement}\` from crates.io.\n\n`;

/** Every task asks for a plugin with this name, so the graders can find it. */
export const PLUGIN_NAME = 'eval-plugin';

export function loadTasks(only, skillIds) {
  const ids = fs.readdirSync(TASKS_DIR, { withFileTypes: true }).filter((e) => e.isDirectory()).map((e) => e.name).sort();
  const unknown = only.filter((id) => !ids.includes(id));
  if (unknown.length) throw new Error(`Unknown task(s): ${unknown.join(', ')}. Known: ${ids.join(', ')}`);
  return ids.filter((id) => only.length === 0 || only.includes(id)).map((id) => {
    const file = path.join(TASKS_DIR, id, 'task.json');
    const task = JSON.parse(readText(file));
    const at = (message) => new Error(`${rel(file)}: ${message}`);
    if (task.id !== id) throw at(`"id" must be "${id}"`);
    if (!skillIds.includes(task.skill)) throw at(`"skill" must be a registered skill (got ${JSON.stringify(task.skill)})`);
    if (typeof task.prompt !== 'string' || task.prompt.length < 40) throw at('"prompt" is missing');
    if (!task.runtime?.expect || !Array.isArray(task.client) || !Array.isArray(task.static)) throw at('"runtime", "client" and "static" are required');
    for (const key of ['workspace', 'reference']) {
      if (task[key] && !fs.existsSync(path.join(TASKS_DIR, id, task[key], 'Cargo.toml'))) throw at(`"${key}" must be a folder with a Cargo.toml`);
    }
    return { ...task, dir: path.join(TASKS_DIR, id) };
  });
}

const parseLine = (line) => {
  try {
    return JSON.parse(line);
  } catch {
    return null;
  }
};

/**
 * What a `claude -p --output-format stream-json` transcript says about the session: what was
 * loaded at the start, and which skills the agent invoked. Field names that a Claude Code
 * version does not send are reported as null, never guessed.
 */
export function readTranscript(lines) {
  const events = lines.map(parseLine).filter(Boolean);
  const init = events.find((e) => e.type === 'system' && e.subtype === 'init') ?? null;
  const result = events.find((e) => e.type === 'result') ?? null;
  const toolUses = events
    .filter((e) => e.type === 'assistant')
    .flatMap((e) => e.message?.content ?? [])
    .filter((block) => block.type === 'tool_use');
  const skillsUsed = [...new Set(toolUses.filter((t) => t.name === 'Skill').map((t) => t.input?.skill ?? t.input?.command).filter(Boolean))];
  const names = (list) => (Array.isArray(list) ? list.map((item) => (typeof item === 'string' ? item : item?.name)).filter(Boolean) : null);
  return {
    loaded: init && {
      tools: names(init.tools),
      skills: names(init.skills),
      plugins: names(init.plugins),
      mcpServers: names(init.mcp_servers),
      slashCommands: names(init.slash_commands),
    },
    skillsUsed,
    commands: toolUses.filter((t) => t.name === 'Bash').map((t) => String(t.input?.command ?? '')),
    turns: result?.num_turns ?? null,
    costUsd: result?.total_cost_usd ?? null,
    finished: Boolean(result) && result.is_error !== true,
  };
}

/**
 * Reasons why a run does not count: an MCP server was loaded, the `none` condition saw one of
 * this repo's skills, or the `skills` condition did not see all of them.
 *
 * Claude Code always loads skills and plugins of its own (`deep-research`, `cc-plugin-...`);
 * they cannot be switched off and are the same in both conditions, so their presence is not a
 * reason. They are returned by `environment` and compared across runs by `environmentDrift`.
 */
export function contamination(condition, session, repoSkillIds) {
  if (!session.loaded) return ['the transcript has no init event, so what was loaded is unknown'];
  const reasons = [];
  const { skills, mcpServers } = session.loaded;
  if (mcpServers?.length) reasons.push(`MCP servers were loaded: ${mcpServers.join(', ')}`);
  const ours = (skills ?? []).filter((id) => repoSkillIds.includes(id));
  if (condition === 'none' && ours.length) reasons.push(`the "none" condition saw skills: ${ours.join(', ')}`);
  if (condition === 'skills' && ours.length !== repoSkillIds.length) reasons.push(`the "skills" condition saw ${ours.length} of ${repoSkillIds.length} skills`);
  return reasons;
}

/** Everything loaded besides this repo's skills, as one comparable string. */
export function environment(session, repoSkillIds) {
  if (!session.loaded) return null;
  const sorted = (list) => [...(list ?? [])].sort();
  return JSON.stringify({
    tools: sorted(session.loaded.tools),
    skills: sorted((session.loaded.skills ?? []).filter((id) => !repoSkillIds.includes(id))),
    plugins: sorted(session.loaded.plugins),
  });
}

/**
 * Names of the runs whose environment differs from the most common one. The conditions may
 * differ only by this repo's skills, so such a run is not counted.
 * @param runs `{ name, environment }[]`
 */
export function environmentDrift(runs) {
  const counts = new Map();
  for (const run of runs) counts.set(run.environment, (counts.get(run.environment) ?? 0) + 1);
  const usual = [...counts.entries()].sort((x, y) => y[1] - x[1])[0]?.[0];
  return runs.filter((run) => run.environment !== usual).map((run) => run.name);
}
