// Run with Node 22.7+ after building the release CLI and web package.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { readCard } from "../docs/cardtext.js";
import { readDeck } from "../docs/deckcode.js";
import {
  classic,
  Descent,
  initSync,
  Match,
  project,
  RiptideMatch,
  Rival,
  Simulator,
  Voyage,
} from "../docs/engine/deckapod.js";

const root = fileURLToPath(new URL("../", import.meta.url));
const { DECKAPOD_DATA: data, ...env } = process.env;
const binary = resolve(
  root,
  env.CARGO_TARGET_DIR || "target",
  "release",
  process.platform === "win32" ? "deckapod.exe" : "deckapod",
);
const cli = (args, input) =>
  execFileSync(binary, args, {
    input,
    env,
    encoding: "utf8",
    maxBuffer: 8 << 20,
  }).trimEnd();
const module = readFileSync(join(root, "docs/engine/deckapod_bg.wasm"));
for (const path of [root, homedir(), "/Users/", "/home/", "C:\\Users\\"]) {
  assert(!module.includes(path), "WASM contains a machine-specific path");
}
const { memory } = initSync({ module });
const repeats = 5;
const times = {},
  capacity = {};

// Compare the complete serialized reports, including traces and floating-point
// margins. A single native batch amortizes process startup and catalog loading.
function check(label, sim, request, flags = []) {
  if (sim.info) assert(sim.info() === cli(["info", ...flags]), `${label} metadata mismatch`);
  const input = JSON.stringify(request);
  const expected = sim.run(input);
  const batch = `[${Array(repeats).fill(input).join(",")}]`;
  const command = request.selfplay ? "selfplay" : "run";
  const start = performance.now();
  const native = cli([command, "-", ...flags], batch);
  const split = performance.now();
  const web = Array.from({ length: repeats }, () => sim.run(input));
  const end = performance.now();
  assert(
    web.every((result) => result === expected),
    `${label} WASM changed on repeat`,
  );
  assert(native === `[${web.join(",")}]`, `${label} native/WASM mismatch`);
  times[label] = { native: +(split - start).toFixed(2), wasm: +(end - split).toFixed(2) };
  capacity[label] = memory.buffer.byteLength / 2 ** 20;
  const report = JSON.parse(expected);
  assert.equal(report.seed, request.seed);
  if (request.trace) assert(report.rows.every((row) => row.trace.length > 0));
  return report;
}

const deal = { game: "draw", hand: ["9S", "TD", "JH", "QS", "QC"] };
assert.equal(cli(["demo"]), classic(JSON.stringify(deal)));
for (const [q, count] of [
  [deal, 26],
  [{ game: "blackjack", hand: ["9H", "7C"], dealer: "TD", hitSoft17: true }, 4],
  [{ game: "cribbage", own: true }, 15],
  [{ game: "cribbage", hand: ["5C", "5D", "6H", "7S", "8D", "JC"], exact: true }, 15],
]) {
  const result = check(
    q.game + (q.exact ? " exact" : ""),
    { run: classic },
    {
      ...q,
      seed: 1967,
      trials: 512,
      trace: true,
    },
  );
  assert.equal(result.rows.length, count);
  if (q.exact) {
    assert.equal(result.trials, 45540);
    assert.equal(result.rows[0].line, "discard 8D JC");
  }
}

// Play a whole Mau-Mau round. The crab searches with floating-point math, so
// one different rounding would send the two builds down different rounds.
const round = { game: "maumau", seed: 1967, first: "crab", moves: [], rank: 500 };
for (let over = false; !over; ) {
  const { turn, reply, legal } = check("maumau", { run: classic }, round);
  over = !turn;
  if (turn) round.moves.push(reply ?? legal[0]);
}

// The computer plays both seats of one duel. Every search has to agree.
{
  const setup = { decks: [1, 2], seed: 1967, moves: [] };
  const start = performance.now();
  const native = cli(["duel", "match", ...setup.decks, setup.seed, 100].map(String));
  const split = performance.now();
  const match = new Match(JSON.stringify(setup));
  const moves = [...match.finish(100)];
  const ranking = match.rank(match.decisions().at(-1));
  ranking.run(200);
  const web = { moves, view: JSON.parse(match.view()), ranking: JSON.parse(ranking.view()) };
  ranking.free();
  times.duel = { native: +(split - start).toFixed(2), wasm: +(performance.now() - split).toFixed(2) };
  capacity.duel = memory.buffer.byteLength / 2 ** 20;
  assert.equal(web.view.phase, "over");
  assert.deepEqual(web, JSON.parse(native), "duel native/WASM mismatch");
  match.free();
}

// The same for Riptide, where a move can be an answer to the other side.
{
  const setup = { decks: [0, 2], seed: 1967, moves: [] };
  const start = performance.now();
  const native = cli(["riptide", "match", ...setup.decks, setup.seed, 60].map(String));
  const split = performance.now();
  const match = new RiptideMatch(JSON.stringify(setup));
  const moves = JSON.parse(match.finish(60));
  const ranking = match.rank(match.decisions().at(-1));
  ranking.run(200);
  const web = { moves, view: JSON.parse(match.view()), ranking: JSON.parse(ranking.view()) };
  times.riptide = { native: +(split - start).toFixed(2), wasm: +(performance.now() - split).toFixed(2) };
  capacity.riptide = memory.buffer.byteLength / 2 ** 20;
  assert.equal(web.view.phase, "over");
  assert.deepEqual(web, JSON.parse(native), "Riptide native/WASM mismatch");
  const again = new RiptideMatch(JSON.stringify({ ...setup, moves }));
  assert.deepEqual(JSON.parse(again.view()), web.view, "A saved match resumes differently");
  for (const it of [again, ranking, match]) it.free();
}

// The crab plays a run of High Tide, and its last decision is compared.
{
  const setup = { seed: 1967, moves: [] };
  const start = performance.now();
  const native = cli(["tide", "watch", 10, setup.seed].map(String));
  const split = performance.now();
  const rival = new Rival(JSON.stringify(setup), 10);
  while (rival.step());
  const run = JSON.parse(rival.view());
  const voyage = new Voyage(JSON.stringify({ ...setup, moves: run.moves }));
  const comparison = voyage.weigh(run.moves.length - 1);
  comparison.run(40);
  const web = { run, ranking: JSON.parse(comparison.view()) };
  times.tide = { native: +(split - start).toFixed(2), wasm: +(performance.now() - split).toFixed(2) };
  capacity.tide = memory.buffer.byteLength / 2 ** 20;
  assert(run.results.length > 0);
  assert.deepEqual(web, JSON.parse(native), "High Tide native/WASM mismatch");
  for (const it of [comparison, voyage, rival]) it.free();
}

// A run of Deep Dive with the moves the analysis likes, against a crab that thinks.
{
  const setup = { seed: 1967, moves: [] };
  const start = performance.now();
  const native = cli(["dive", "replay", 25, 20, setup.seed].map(String));
  const split = performance.now();
  const descent = new Descent(JSON.stringify(setup));
  let ranking;
  for (;;) {
    const { phase } = JSON.parse(descent.plan(25)).view;
    if (phase === "won" || phase === "lost") break;
    const comparison = descent.weigh();
    comparison.run(20);
    ranking = JSON.parse(comparison.view());
    comparison.free();
    descent.act(JSON.stringify(ranking.moves[0].action));
  }
  const web = { moves: JSON.parse(descent.moves()), view: JSON.parse(descent.view()), ranking };
  times.dive = { native: +(split - start).toFixed(2), wasm: +(performance.now() - split).toFixed(2) };
  capacity.dive = memory.buffer.byteLength / 2 ** 20;
  assert(web.view.rooms > 3);
  assert.deepEqual(web, JSON.parse(native), "Deep Dive native/WASM mismatch");
  const again = new Descent(JSON.stringify({ ...setup, moves: web.moves }));
  assert.deepEqual(JSON.parse(again.view()), web.view, "A saved dive resumes differently");
  for (const it of [again, descent]) it.free();
}

// Invented wordings. Whatever the reader does not know must stay marked, and one
// unknown sentence must not turn the rest into a different card.
for (const [text, cover, profile, type = "SPELL"] of [
  ["Deal $3 damage.", "rough", { grade: "estimate", damage: 3, aim: "any" }],
  ["Draw 2 cards.", "full", { grade: "direct", draw: 2 }],
  [
    "<b>Taunt</b>\n<b>Deathrattle:</b> Gain 4 Armor.",
    "full",
    { grade: "direct", death: { armor: 4 } },
    "MINION",
  ],
  ["Teach the crab to dance.", "none"],
  ["Deal 2 damage for every crab in the sea.", "none"],
  ["<b>Combo:</b> Deal 2 damage.", "none"],
]) {
  const read = readCard({ type, text, attack: 1, health: 1 });
  assert.deepEqual([read.cover, read.profile], [cover, profile], text);
}
const shelf = new Map([
  ["Sea Star", "A"],
  ["Old Boot", "B"],
]);
const lookup = {
  find: (name) => shelf.get(name),
  number: (n) => ({ 5: "A", 300: "B" })[n],
  heroes: new Map([[7, "WARRIOR"]]),
};
// One copy of card 5 and two of card 300 for hero 7, as the game writes it.
const code = Buffer.from([0, 1, 2, 1, 7, 1, 5, 1, 172, 2, 0, 0, 0, 0, 0, 0, 0, 0]).toString("base64");
assert.deepEqual(readDeck(`### Boots\n# 1x (1) Sea Star\n${code}\n`, lookup), {
  cards: ["A", "B", "B"],
  missing: [],
  title: "Boots",
  hero: "WARRIOR",
});
assert.deepEqual(readDeck("2x (3) Sea Star\nOld Boot\nKraken", lookup).cards, ["A", "A", "B"]);
assert.deepEqual(readDeck("Kraken", lookup).missing, ["Kraken"]);

// Only temporary mechanical projections and list IDs are needed by the CLI.
const dir = mkdtempSync(join(tmpdir(), "deckapod-"));
function file(name, content) {
  const path = join(dir, name);
  writeFileSync(path, content);
  return path;
}
function imported(label, build, source, listsFor, request) {
  const archive = project(build, readFileSync(source, "utf8"));
  assert(archive === cli(["import", String(build), source]), `${label} projection mismatch`);
  const { cards } = JSON.parse(archive);
  assert(cards.every((card) => !("name" in card || "text" in card || "art" in card)));
  const lists = JSON.stringify(listsFor(cards));
  const flags = ["--pool", file("pool.json", archive), "--decks", file("lists.json", lists)];
  const sim = new Simulator(archive, lists);
  try {
    return check(label, sim, request, flags);
  } finally {
    sim.free();
  }
}

try {
  const fixture = file(
    "synthetic.json",
    JSON.stringify([
      { id: "SPRAY", type: "SPELL", cost: 1, collectible: true, name: "private", text: "private" },
      { id: "BUOY", type: "MINION", cost: 1, attack: 1, health: 2, collectible: true },
      { id: "SKIP", type: "SPELL", collectible: false },
    ]),
  );
  const result = imported(
    "synthetic",
    42,
    fixture,
    (cards) => {
      assert.deepEqual(
        cards.map((c) => c.id),
        ["SPRAY", "BUOY"],
      );
      return {
        us: { hero: "Druid", cards: ["SPRAY", "BUOY"] },
        opponents: [{ name: "Drift", hero: "Warrior", cards: ["BUOY", "BUOY"] }],
        profiles: { SPRAY: { grade: "direct", face: 4 }, BUOY: { grade: "base" } },
      };
    },
    {
      vs: "Warrior",
      turn: 1,
      mana: 1,
      next: 1,
      n: 1,
      self: 30,
      life: 4,
      hand: ["SPRAY"],
      lines: ["1 end", "end"],
      seed: 61,
      trials: 8,
      horizon: 0,
      trace: true,
    },
  );
  assert.deepEqual(
    result.rows.map((row) => row.first.win_now),
    [8, 0],
  );
  imported(
    "selfplay",
    42,
    fixture,
    () => {
      const us = { hero: "Hunter", cards: Array(16).fill("BUOY") };
      return { us, opponents: [{ ...us, hero: "Warrior", name: "Mirror" }] };
    },
    { selfplay: true, seed: 33, trials: 32, horizon: 8, trace: true },
  );

  if (data) {
    const raw = join(data, "pool/cards.260263.json");
    const opening = imported(
      "local 260263",
      260263,
      raw,
      (cards) => {
        // The short Druid mirror exercises the opening without generated cards.
        const costs = new Map(cards.map((c) => [c.id, c.cost]));
        const decks = JSON.parse(readFileSync(join(data, "meta/opponents.json"), "utf8"));
        const deck = decks.find(
          (d) => d.hero === "Druid" && d.cards.length === 30 && d.cards.every((id) => costs.get(id) <= 3),
        );
        assert(deck, "Expected a complete low-cost Druid list");
        const us = { hero: deck.hero, cards: deck.cards };
        return { us, opponents: [{ ...us, name: "Mirror" }] };
      },
      { selfplay: true, seed: 42, trials: 48, horizon: 1, trace: true },
    );
    assert(opening.rows.every((row) => row.omitted === 0 && row.estimated === 0));
  }
} finally {
  rmSync(dir, { recursive: true, force: true });
}

console.log(
  "Exact JSON parity over %d repeats. Wall time in ms includes one native CLI launch and load. WASM is warm.",
  repeats,
);
console.table(times);
console.log("WASM linear memory capacity in MiB after each case");
console.table(capacity);
