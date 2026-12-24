/**
 * Fills the plugins/ folder of a test server from a scenario's `plugins` list
 * (scripts/runtime-check.mjs and scripts/client-check.mjs).
 */
import fs from 'node:fs';
import path from 'node:path';
import { rel } from './repo.mjs';

const PLUGIN_FILE = /^[\w.-]+\.wasm$/;

/**
 * A plugin is a compiled template or fixture, or a file with the given text.
 * @param {{ id: string, plugins: object[] }} scenario
 * @param {{ templates: object[], fixtures: object[] }} projects from lib/templates.mjs
 */
export function installPlugins(scenario, projects, pluginsDir) {
  fs.mkdirSync(pluginsDir, { recursive: true });
  for (const plugin of scenario.plugins) {
    if (plugin.template || plugin.fixture) {
      const [kind, id] = plugin.template ? ['templates', plugin.template] : ['fixtures', plugin.fixture];
      const built = projects[kind].find((p) => p.id === id);
      if (!built) throw new Error(`${scenario.id}: "${id}" is not one of the ${kind} (${projects[kind].map((p) => p.id).join(', ')})`);
      if (!fs.existsSync(built.wasm)) throw new Error(`${rel(built.wasm)} is missing. Run: node scripts/compile-templates.mjs`);
      fs.copyFileSync(built.wasm, path.join(pluginsDir, path.basename(built.wasm)));
    } else if (PLUGIN_FILE.test(plugin.file ?? '') && typeof plugin.text === 'string') {
      fs.writeFileSync(path.join(pluginsDir, plugin.file), plugin.text);
    } else {
      throw new Error(`${scenario.id}: a plugin is {"template": "<registry path>"}, {"fixture": "<folder in verify/fixtures>"} or {"file": "<name>.wasm", "text": "<content>"}`);
    }
  }
}
