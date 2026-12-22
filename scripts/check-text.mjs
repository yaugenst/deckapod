// Compare each language in docs/lang with every text the site can show: the t``
// texts in the scripts, index.html, and what the engine writes. Name languages
// to check only those. A draft lists what it lacks without failing the check.
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { parse } from "acorn";
import { chromium } from "playwright-core";
import {
  Cards,
  classic,
  dive_library,
  duel_library,
  initSync,
  riptide_library,
  tide_library,
} from "../docs/engine/deckapod.js";
import { sentencesOf } from "../docs/text.js";

const docs = new URL("../docs/", import.meta.url);
const read = (file) => readFileSync(new URL(file, docs), "utf8");
const holes = (parts) => parts.reduce((text, part, i) => `${text}{${i - 1}}${part}`);

// Texts in the scripts. Errors raised in the worker are translated on arrival.
const written = new Set();
const sent = new Set();
function visit(node, worker) {
  if (!node || typeof node !== "object") return;
  const cooked = (quasi) => holes(quasi.quasis.map((part) => part.value.cooked));
  if (node.type === "TaggedTemplateExpression" && node.tag.name === "t") written.add(cooked(node.quasi));
  if (worker && node.type === "CallExpression" && node.callee.name === "Error") {
    const [text] = node.arguments;
    if (text.type === "Literal") sent.add(text.value);
    if (text.type === "TemplateLiteral") sent.add(cooked(text));
  }
  for (const child of Object.values(node)) visit(child, worker);
}
for (const file of readdirSync(docs, { recursive: true })) {
  if (!file.endsWith(".js") || /^(engine|lang)\b/.test(file)) continue;
  const tree = parse(read(file), { ecmaVersion: "latest", sourceType: "module" });
  visit(
    tree,
    ["worker.js", "duel/engine.js", "riptide/engine.js", "tide/engine.js", "dive/engine.js"].includes(file),
  );
}

// What the engine says: the duel's cards, and a spread of classic hands.
initSync({ module: readFileSync(new URL("engine/deckapod_bg.wasm", docs)) });
const { cards, decks } = JSON.parse(duel_library());
// Beside the cards of a file stand hero powers, tokens and decks of ours. The
// repository has no real file, so its decks come from their source.
const file = readFileSync(new URL("../cards/test-file.json", import.meta.url), "utf8");
const beside = JSON.parse(new Cards(file).library()).cards.filter((c) => c.ours);
const source = JSON.parse(readFileSync(new URL("../cards/classic.json", import.meta.url), "utf8"));
const printed = new Set([
  ...[...cards, ...beside].flatMap((c) => [c.name, c.text]),
  ...[...decks, ...source.decks].flatMap((d) => [d.name, d.blurb]),
  ...cards.flatMap((c) => c.keys.map((key) => key[0].toUpperCase() + key.slice(1))),
  "Play",
  "Death",
]);
JSON.parse(readFileSync(new URL("../cards/low-tide.json", import.meta.url)), (key, value) => {
  if (key === "choose") for (const { name } of value) printed.add(name);
  return value;
});
// High Tide says its texts sentence by sentence. A shell that grows and a guest
// that takes a suit say more than the library shows.
const { kinds, shells, bottles, coats, guests } = JSON.parse(tide_library());
for (const { name, text = "" } of [...kinds, ...shells, ...bottles, ...coats, ...guests])
  for (const said of [name, ...sentencesOf(text)]) printed.add(said);
for (const said of ["+55 points.", "+7 mult.", "×2.35 mult."]) printed.add(said);
for (const ink of ["Clubs", "Spades", "Diamonds", "Hearts"]) printed.add(`${ink} score nothing.`);
// So does Riptide.
const riptide = JSON.parse(riptide_library());
for (const { name, blurb, text = blurb } of [...riptide.cards, ...riptide.decks])
  for (const said of [name, ...sentencesOf(text)]) printed.add(said);
// And Deep Dive, where creatures and deals have texts of their own.
const wreck = JSON.parse(dive_library());
for (const { name } of [...wreck.statuses, ...wreck.cards, ...wreck.finds, ...wreck.foes, ...wreck.deals])
  printed.add(name);
for (const { pitch, offers } of wreck.deals)
  for (const said of [pitch, ...offers.map((o) => o.say)]) printed.add(said);
for (const { name } of wreck.foes.flatMap((foe) => foe.moves)) printed.add(name);
for (const { text } of [
  ...wreck.cards.flatMap((card) => card.faces),
  ...wreck.finds,
  ...wreck.foes.flatMap((foe) => foe.moves),
  ...wreck.deals.flatMap((deal) => deal.offers),
])
  for (const said of sentencesOf(text)) printed.add(said);
printed.delete("");
const rare = ["TS JS QS KS AS", "5H 6H 7H 8H 9H", "9C 9D 9H 9S 2D", "9C 9D 9H 2S 2D", "2H 6H 7H 8H 9H"];
const hands = rare.map((hand) => ({ game: "draw", hand: hand.split(" ") }));
for (let seed = 0; seed < 120; seed++)
  hands.push({ game: "draw", seed }, { game: "blackjack", seed }, { game: "cribbage", seed });
for (const hand of hands) {
  const { rows, category } = JSON.parse(classic(JSON.stringify({ ...hand, trials: 8, trace: true })));
  if (category) sent.add(category);
  for (const { label, trace, deal } of rows)
    for (const text of [label, deal.result, ...trace, ...deal.piles.map(({ note }) => note)]) sent.add(text);
}

// Notes on a Hearthstone position need a card file, so they come from the source.
const belief = readFileSync(new URL("../src/belief.rs", import.meta.url), "utf8");
for (const [, text] of belief.matchAll(/warnings\.push\((?:format!\()?"(.+?)"/g))
  sent.add(holes(text.split(/\{\w+\}/)));

// The crab's lines. A language brings jokes of its own, as many as it likes, but
// it needs some for every occasion and can only use the words given there.
const blanks = (lines) => new Set(lines.join().match(/\{\w+\}/g));
const script = (await import("../docs/voice/en.js")).lines;
async function speechless(code) {
  if (!existsSync(new URL(`voice/${code}.js`, docs))) return [`docs/voice/${code}.js is missing`];
  const { lines } = await import(`../docs/voice/${code}.js`);
  const unknown = Object.keys(lines).filter((occasion) => !script[occasion]);
  return Object.entries(script)
    .flatMap(([occasion, english]) => {
      const own = lines[occasion] || [];
      const extra = blanks(own).difference(blanks(english));
      const plain = (all) => all.some((line) => !line.includes("{"));
      if (!own.length) return [`${occasion}: no lines`];
      if (extra.size) return [`${occasion}: ${[...extra].join(", ")} is not known here`];
      if (plain(english) && !plain(own)) return [`${occasion}: needs a line without a {word}`];
      return [];
    })
    .concat(unknown.map((occasion) => `${occasion}: never comes up`));
}

// Card texts have to fit between the name and the numbers in the corners.
function tight(list) {
  const range = document.createRange();
  const boxes = (el) => {
    range.selectNodeContents(el);
    return [...range.getClientRects()];
  };
  const meet = (a, b) =>
    a.left < b.right - 3 && b.left < a.right - 3 && a.top < b.bottom - 3 && b.top < a.bottom - 3;
  const fits = (card) => {
    const [text, name] = [".text", ".name"].map((part) => boxes(card.querySelector(part)));
    const others = [...name, ...boxes(card.querySelector(".tribe"))];
    for (const stat of card.querySelectorAll(".stat")) others.push(stat.getBoundingClientRect());
    const edge = card.getBoundingClientRect();
    return (
      !text.some((line) => line.bottom > edge.bottom || others.some((other) => meet(line, other))) &&
      !name.some((line) => line.left < edge.left || line.right > edge.right)
    );
  };
  return [...list.querySelectorAll(".dcard")]
    .filter((card) => !fits(card))
    .map((card) => card.querySelector(".name").textContent);
}
async function crowded(page, game, table) {
  await page.evaluate((hash) => {
    location.hash = hash;
  }, game);
  const found = new Set();
  const decks = page.locator(`${table} [name=mine]`);
  await decks.first().waitFor({ state: "attached" });
  for (const deck of await decks.all()) {
    await deck.check({ force: true });
    const cards = page.locator(".deck-cards");
    await cards.locator("details").evaluate((details) => {
      details.open = true;
    });
    for (const name of await cards.evaluate(tight)) found.add(name);
  }
  return [...found];
}
// Deep Dive has no decks to look at before a run, so its cards are laid out here.
async function crowdedDive(page, library) {
  await page.evaluate(async (raw) => {
    location.hash = "dive";
    const { dress, face } = await import("./dive/cards.js");
    const lib = dress(raw);
    const all = lib.cards.flatMap((_, def) => [false, true].map((sharp) => face(lib, { def, sharp })));
    const list = Object.assign(document.createElement("div"), { id: "laid-out", className: "dd-spread" });
    list.innerHTML = all.join("");
    document.body.append(list);
  }, library);
  await page.locator(".dive .lounge").waitFor();
  return page.locator("#laid-out").evaluate(tight);
}

const base = "https://example.test/";
const browser = await chromium.launch({ channel: "chrome" });
let failed = false;
try {
  const page = await browser.newPage();
  await page.route(`${base}**`, (route) =>
    route.fulfill({ path: fileURLToPath(new URL(`.${new URL(route.request().url()).pathname}`, docs)) }),
  );
  await page.goto(`${base}index.html`);
  const known = await page.evaluate(async () => {
    const { languages } = await import("./text.js");
    return Object.entries(languages).map(([code, { name, draft, load }]) => ({
      code,
      name,
      draft,
      translated: Boolean(load),
    }));
  });
  const asked = process.argv.slice(2);
  for (const { code, name, draft, translated } of known) {
    if (!translated || (asked.length && !asked.includes(code))) continue;
    await page.goto(`${base}index.html?lang=${code}`);
    await page.locator("#home").waitFor();
    const { missing, words, entries, pieces } = await page.evaluate(
      async ([code, engine]) => {
        const { languages, missing, pattern, translate } = await import("./text.js");
        const { words, engine: sentences, cards } = await languages[code].load();
        for (const text of engine) translate(text);
        const squeeze = (text) => text.replace(/\s+/g, " ").trim();
        const texts = (root) => {
          const walk = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
          const found = [];
          while (walk.nextNode()) found.push(squeeze(walk.currentNode.data));
          return found;
        };
        // Every piece of the page a translation can stand for.
        const html = await (await fetch("./index.html")).text();
        const raw = new DOMParser().parseFromString(html, "text/html");
        const pieces = new Set(texts(raw));
        for (const el of raw.querySelectorAll("*"))
          for (const text of [el.innerHTML, ...[...el.attributes].map((a) => a.value)])
            pieces.add(squeeze(text));
        // What other languages translate as one piece is listed as one piece: an
        // engine sentence by its pattern, a paragraph with its markup.
        const lacks = new Set(missing);
        for (const { load } of Object.values(languages)) {
          if (!load) continue;
          const other = await load();
          for (const text of Object.keys({ ...other.engine, ...other.cards })) {
            if (text in sentences || text in cards) continue;
            const shape = pattern(text);
            for (const said of lacks) if (shape.test(said)) lacks.delete(said);
            lacks.add(text);
          }
          for (const text of Object.keys(other.words)) {
            if (text in words || !/<\w/.test(text) || !pieces.has(text)) continue;
            for (const part of texts(new DOMParser().parseFromString(text, "text/html"))) lacks.delete(part);
            lacks.add(text);
          }
        }
        return {
          missing: [...lacks],
          words: Object.keys(words),
          // Plural forms count together. A function is free to use what it needs.
          entries: Object.entries({ ...sentences, ...cards, ...words })
            .filter(([, value]) => typeof value !== "function")
            .map(([key, value]) => [key, typeof value === "string" ? value : Object.values(value).join(" ")]),
          pieces: [...pieces],
        };
      },
      [code, [...sent, ...printed]],
    );
    const have = new Set(words);
    const lacks = new Set([...missing, ...[...written].filter((text) => !have.has(text))]);
    const shown = new Set(pieces);
    const stale = words.filter((text) => !written.has(text) && !shown.has(text));
    const slots = (text) => [...new Set(text.match(/\{\d+\}/g))].sort().join();
    const uneven = entries.filter(([key, value]) => slots(key) !== slots(value));
    const silent = await speechless(code);
    const full = [
      ...(await crowded(page, "duel", ".duel:not(.riptide)")),
      ...(await crowded(page, "riptide", ".riptide")),
      ...(await crowdedDive(page, wreck)),
    ];
    const problems = lacks.size + stale.length + uneven.length + silent.length + full.length;
    console.log(`${name}${draft ? " (draft)" : ""}: ${problems ? `${problems} to fix` : "complete"}`);
    const list = (title, texts) => {
      if (texts.length) console.log(`\n${title}\n${texts.map((text) => `  ${text}`).join("\n")}`);
    };
    list(
      `Without a translation in docs/lang/${code}.js`,
      [...lacks].map((text) => `${JSON.stringify(text)}: "",`),
    );
    list(
      "No longer on the site",
      stale.map((text) => JSON.stringify(text)),
    );
    list(
      "Other values than the English",
      uneven.map(([key, value]) => `${JSON.stringify(key)}: ${JSON.stringify(value)}`),
    );
    list("The crab’s lines", silent);
    list("Too much text on the card", full);
    failed ||= problems && !draft;
  }
} finally {
  await browser.close();
}
process.exitCode = failed ? 1 : 0;
