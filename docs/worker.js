// Local files and the engine live inside this worker. Only static application
// assets are fetched. Nothing from a user's study is sent over the network.
import { readCard } from "./cardtext.js";
import { dive } from "./dive/engine.js";
import { duel } from "./duel/engine.js";
import init, { classic, project, Simulator, scripted } from "./engine/deckapod.js";
import { riptide } from "./riptide/engine.js";
import { tide } from "./tide/engine.js";

const ready = init();
let active, staged;

const labels = new Set([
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
const words = (text = "") =>
  text
    .replace(/^\[x\]/, "")
    // Keywords on their own lines run together once the line breaks are gone.
    .replace(/^((?:<b>[^<:\n]+[^<:\n-]<\/b>[, ]*)+)\n(?=<b>|[A-Z])/gm, "$1. ")
    .replace(/<[^>]+>/g, "")
    .replace(/[$#](\d+)/g, "$1")
    .replace(/[\s\u00a0]+/g, " ")
    .trim();

// Read a card file. The engine gets a pool of numbers. The page gets the names
// and texts to show, with a note on how much of each text the engine plays.
async function stage({ file, build }) {
  const raw = await file.text();
  let parsed;
  try {
    parsed = JSON.parse(raw);
  } catch {
    throw Error("This file is not JSON. Choose cards.collectible.json from HearthstoneJSON.");
  }
  const own = new Set(JSON.parse(scripted()));
  const source = new Map();
  const heroes = [];
  let archive = raw;
  if (Array.isArray(parsed)) {
    for (const c of parsed) {
      if (!c?.collectible) continue;
      source.set(c.id, c);
      if (c.type === "HERO" && c.dbfId) heroes.push([c.dbfId, c.cardClass]);
    }
    archive = project(build || 1, raw);
  } else if (parsed?.schema !== 1 || !Array.isArray(parsed.cards)) {
    throw Error("Choose a HearthstoneJSON card file or a Deckapod archive.");
  }
  const pool = JSON.parse(archive);
  const profiles = {};
  const names = new Map();
  const cards = pool.cards.map((c) => {
    const printed = source.get(c.id);
    // An archive has no text, so only a scripted card is known to be complete.
    const read = own.has(c.id) ? { cover: "full" } : printed ? readCard(printed) : { cover: "none" };
    if (read.profile) profiles[c.id] = read.profile;
    const card = {
      id: c.id,
      name: printed?.name || c.id,
      text: words(printed?.text),
      type: c.type,
      cost: c.cost,
      attack: c.attack || 0,
      health: c.durability || c.health || 0,
      classes: c.classes || [],
      tags: (c.mechanics || []).filter((k) => labels.has(k)),
      set: printed?.set,
      number: printed?.dbfId,
      cover: read.cover,
    };
    // Reprints share a name. The current core set speaks for all of them.
    const rival = names.get(card.name);
    if (!rival || (card.set === "CORE" && rival.set !== "CORE")) names.set(card.name, card);
    return card;
  });
  for (const card of names.values()) card.main = true;
  staged = { archive, profiles };
  return { cards, heroes, build: source.size && !build ? undefined : pool.build };
}

function activate({ lists }) {
  if (!staged) throw Error("Choose a card file first.");
  // Supplied profiles win over the ones read from card text.
  const known = new Set(lists.include || Object.keys(staged.profiles));
  const read = Object.entries(staged.profiles).filter(([id]) => known.has(id));
  const spec = { ...lists, profiles: { ...Object.fromEntries(read), ...lists.profiles } };
  const study = new Simulator(staged.archive, JSON.stringify(spec));
  active?.free();
  active = study;
  return { info: JSON.parse(study.info()) };
}

async function handle(request) {
  const wasm = await ready;
  if (request.type.startsWith("duel.")) return duel(request);
  if (request.type.startsWith("riptide.")) return riptide(request);
  if (request.type.startsWith("tide.")) return tide(request);
  if (request.type.startsWith("dive.")) return dive(request);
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
