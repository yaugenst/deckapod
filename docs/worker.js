// Local files and the engine live inside this worker. Only static application
// assets are fetched. Nothing from a user's study is sent over the network.
import { duel } from "./duel/engine.js";
import init, { classic, project, Simulator } from "./engine/deckapod.js";

const ready = init();
let active, staged;
const norm = (text) => text.trim().toLocaleLowerCase("en-US");

function readList(text, database) {
  const ids = [];
  for (const raw of text.split(/\r?\n/)) {
    const line = raw.trim();
    if (!line || line.startsWith("#")) continue;
    const [, count, key] = /^(?:(\d+)\s*[x×]?\s+)?(.+)$/i.exec(line);
    const id = database.cards.has(key) ? key : database.keys.get(norm(key));
    if (!id) throw Error(`Unknown or ambiguous card “${key}”. Try its exact ID.`);
    const n = Number(count || 1);
    if (n < 1 || n > 100) throw Error(`Check the number of copies of ${key}.`);
    ids.push(...Array(n).fill(id));
  }
  if (ids.length < 8) throw Error("Use at least eight cards per deck for the opening draw and replacements.");
  return ids;
}

const keywords = new Set([
  "TAUNT",
  "STEALTH",
  "WINDFURY",
  "REBORN",
  "DIVINE_SHIELD",
  "RUSH",
  "CHARGE",
  "LIFESTEAL",
  "ELUSIVE",
  "POISONOUS",
]);

// A reproducible toy field for trying an upload immediately. It is not a
// recommendation, constructed-format validator, or a built-in list.
function sampleDeck(cards, hero, offset) {
  const eligible = [...cards.values()].filter(
    (c) =>
      c.type === "MINION" &&
      c.health > 0 &&
      c.attack > 0 &&
      c.cost >= 1 &&
      c.cost <= 7 &&
      (!c.classes?.length ||
        c.classes.includes("NEUTRAL") ||
        c.classes.includes(hero.toUpperCase().replaceAll(" ", ""))) &&
      (c.mechanics || []).every((k) => keywords.has(k)),
  );
  const list = [];
  for (const cost of [1, 2, 3, 4, 2, 3, 5, 1, 2, 4, 3, 6, 5, 4, 7]) {
    const bucket = eligible.filter((c) => c.cost === cost && !list.includes(c.id));
    if (bucket.length) list.push(bucket[offset % bucket.length].id);
  }
  return list.map((id) => `2x ${id}`).join("\n");
}

async function stage({ file, build }) {
  const raw = await file.text();
  let parsed = JSON.parse(raw);
  const names = new Map();
  let archive;
  if (Array.isArray(parsed)) {
    if (!Number.isInteger(build) || build < 1 || build > 4294967295) {
      throw Error("Enter the numeric build from the download URL.");
    }
    for (const c of parsed) if (c?.collectible && typeof c.name === "string") names.set(c.id, c.name);
    parsed = null;
    archive = project(build, raw);
  } else {
    if (parsed?.schema !== 1 || !Array.isArray(parsed.cards)) {
      throw Error("Select a HearthstoneJSON array or a Deckapod archive.");
    }
    archive = raw;
  }
  const pool = parsed || JSON.parse(archive);
  const cards = new Map(),
    keys = new Map();
  for (const c of pool.cards) {
    cards.set(c.id, c);
    for (const label of [c.id, names.get(c.id)]) {
      if (!label) continue;
      const key = norm(label);
      keys.set(key, keys.has(key) && keys.get(key) !== c.id ? null : c.id);
    }
  }
  staged = { names, archive, cards, keys, build: pool.build };
  return {
    count: cards.size,
    build: pool.build,
    us: sampleDeck(cards, "Hunter", 1),
    them: sampleDeck(cards, "Warrior", 7),
  };
}

function activate({ lists, us, them }) {
  if (!staged) throw Error("Choose a card file first.");
  const spec = lists || {
    us: { hero: us.hero, cards: readList(us.text, staged) },
    opponents: [{ name: "Opponent", hero: them.hero, cards: readList(them.text, staged) }],
  };
  const study = new Simulator(staged.archive, JSON.stringify(spec));
  const cards = JSON.parse(study.cards());
  for (const c of cards) c.name = staged.names.get(c.id) || c.name;
  const foe = spec.opponents[0];
  const body = (k) =>
    staged.cards.get(k)?.type === "MINION" && staged.cards.get(k).health > 0 && staged.cards.get(k).cost <= 3;
  const mine = spec.us.cards.slice(4).filter(body).slice(0, 1);
  const theirs = foe.cards.filter(body).slice(0, 1);
  const position = {
    vs: foe.hero,
    turn: 4,
    mana: 4,
    next: 4,
    n: Math.min(4, foe.cards.length - theirs.length),
    self: 24,
    life: 23,
    hand: spec.us.cards.slice(0, 4),
    mine,
    theirs,
    used: [],
    seen: theirs,
  };
  active?.free();
  active = study;
  return { info: JSON.parse(study.info()), cards, position, lists: spec };
}

async function handle(request) {
  const wasm = await ready;
  if (request.type.startsWith("duel.")) return duel(request);
  switch (request.type) {
    case "stage":
      return stage(request);
    case "activate":
      return activate(request);
    case "run": {
      const t = performance.now();
      const input = JSON.stringify(request.q);
      const report = JSON.parse(request.q.game ? classic(input) : active.run(input));
      return { report, ms: performance.now() - t, memory: wasm.memory.buffer.byteLength };
    }
    default:
      throw Error("Unknown experiment.");
  }
}

self.onmessage = async ({ data }) => {
  try {
    const result = await handle(data);
    self.postMessage({ id: data.id, result });
  } catch (e) {
    self.postMessage({ id: data.id, error: e.message || String(e) });
  }
};
