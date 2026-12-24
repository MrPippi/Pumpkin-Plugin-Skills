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
 * Reasons why a run does not count: something other than this repo's skills was loaded, or the
 * `none` condition saw a skill. An empty list means the two conditions differed only by the skills.
 */
export function contamination(condition, session, repoSkillIds) {
  const reasons = [];
  if (!session.loaded) return ['the transcript has no init event, so what was loaded is unknown'];
  const { skills, plugins, mcpServers } = session.loaded;
  if (plugins?.length) reasons.push(`plugins were loaded: ${plugins.join(', ')}`);
  if (mcpServers?.length) reasons.push(`MCP servers were loaded: ${mcpServers.join(', ')}`);
  const foreign = (skills ?? []).filter((id) => !repoSkillIds.includes(id));
  if (foreign.length) reasons.push(`skills from outside this repository were loaded: ${foreign.join(', ')}`);
  const ours = (skills ?? []).filter((id) => repoSkillIds.includes(id));
  if (condition === 'none' && ours.length) reasons.push(`the "none" condition saw skills: ${ours.join(', ')}`);
  if (condition === 'skills' && skills && ours.length !== repoSkillIds.length) reasons.push(`the "skills" condition saw ${ours.length} of ${repoSkillIds.length} skills`);
  return reasons;
}
