/**
 * Turns the packets a Bedrock client receives into `CLIENT ...` lines, in the shapes of the Java
 * test client (verify/client/src/main.rs) where the information is the same. Pure functions with
 * no imports, so scripts/tests can test them without the npm packages of this folder.
 */

/** What has to be remembered between packets: names the server sends once and refers to by number. */
export const initialScreen = Object.freeze({ holders: {}, items: {}, containers: [] });

/** Formatting codes (`§c`) are not text: the Java client prints messages without them. */
const plain = (text) => String(text).replace(/§./g, '');

function chatLine(p) {
  if (p.type === 'translation' || p.type === 'popup' || p.type === 'jukebox_popup') {
    const parameters = p.parameters?.length ? ` [${p.parameters.map(plain).join(', ')}]` : '';
    return `${plain(p.message)}${parameters}`;
  }
  return p.source_name ? `<${plain(p.source_name)}> ${plain(p.message)}` : plain(p.message);
}

const TITLE_KINDS = {
  set_title: 'title',
  set_subtitle: 'subtitle',
  action_bar_message: 'actionbar',
  set_title_json: 'title',
  set_subtitle_json: 'subtitle',
  action_bar_message_json: 'actionbar',
};

function titleLines(p) {
  if (p.type === 'clear' || p.type === 'reset') return [`CLIENT SHOW title ${p.type}`];
  const kind = TITLE_KINDS[p.type];
  return kind ? [`CLIENT SHOW ${kind} ${plain(p.text)}`] : [];
}

/** A removed score names only the number of its line: the name is the one that line was sent with. */
function scoreLines(entries, screen) {
  let holders = screen.holders;
  const lines = entries.map((entry) => {
    const id = String(entry.scoreboard_id);
    if (entry.entry_type === 'remove') return `CLIENT SHOW score ${entry.objective_name ?? '?'} ${holders[id] ?? '?'} reset`;
    const holder = plain(entry.custom_name ?? `entity ${entry.entity_unique_id}`);
    holders = { ...holders, [id]: holder };
    return `CLIENT SHOW score ${entry.objective_name} ${holder} = ${entry.score}`;
  });
  return { lines, screen: { ...screen, holders } };
}

function bossLines(p) {
  const progress = Math.round(p.progress * 1000) / 1000;
  if (p.type === 'show_bar') return [`CLIENT SHOW bossbar added ${plain(p.title)} at ${progress}`];
  if (p.type === 'hide_bar') return ['CLIENT SHOW bossbar removed'];
  if (p.type === 'set_bar_progress') return [`CLIENT SHOW bossbar at ${progress}`];
  if (p.type === 'set_bar_title') return [`CLIENT SHOW bossbar named ${plain(p.title)}`];
  return [];
}

/** The items of a window the server opened; the player's own inventory is not printed. */
function contentLines(p, screen) {
  if (!screen.containers.includes(p.window_id)) return [];
  return p.input.flatMap((item, slot) =>
    item.network_id ? [`CLIENT SHOW container slot ${slot} ${screen.items[item.network_id] ?? item.network_id} x${item.count}`] : [],
  );
}

const only = (screen, lines) => ({ lines, screen });

/**
 * @param {string} name packet name
 * @param {object} p packet fields, as bedrock-protocol parsed them
 * @param {typeof initialScreen} screen
 * @returns {{ lines: string[], screen: typeof initialScreen }} never changes `screen` itself
 */
export function readPacket(name, p, screen) {
  switch (name) {
    case 'item_registry': {
      const items = Object.fromEntries(p.itemstates.map((item) => [item.runtime_id, item.name.replace(/^minecraft:/, '')]));
      return only({ ...screen, items }, []);
    }
    case 'text':
      return only(screen, [`CLIENT CHAT ${chatLine(p)}`]);
    case 'set_display_objective':
      return only(screen, [`CLIENT SHOW slot ${p.display_slot} shows ${JSON.stringify(p.objective_name)} titled ${plain(p.display_name)}`]);
    case 'remove_objective':
      return only(screen, [`CLIENT SHOW objective ${p.objective_name} removed`]);
    case 'set_score':
      return scoreLines(p.entries, screen);
    case 'set_title':
      return only(screen, titleLines(p));
    case 'boss_event':
      return only(screen, bossLines(p));
    case 'container_open':
      return only({ ...screen, containers: [...screen.containers, p.window_id] }, [`CLIENT SHOW container opened ${p.window_type}`]);
    case 'container_close':
      return only({ ...screen, containers: screen.containers.filter((id) => id !== p.window_id) }, ['CLIENT SHOW container closed']);
    case 'inventory_content':
      return only(screen, contentLines(p, screen));
    // None of these was ever received from the pinned server; the field names are bedrock-protocol's.
    case 'play_sound':
      return only(screen, [`CLIENT SHOW sound ${p.name} volume ${p.volume} pitch ${p.pitch}`]);
    case 'level_sound_event':
      return only(screen, [`CLIENT SHOW sound ${p.sound_id}`]);
    case 'stop_sound':
      return only(screen, [`CLIENT SHOW sound stopped ${p.stop_all ? 'all' : p.name}`]);
    case 'spawn_particle_effect':
      return only(screen, [`CLIENT SHOW particles ${p.particle_name}`]);
    default:
      return only(screen, []);
  }
}
