// The duel with real Hearthstone cards. They come from a file the player
// chooses, which stays in this browser. Nothing from Hearthstone ships with the
// page, so its cards wear our own small drawings.
import { icon } from "../art.js";
import { hasCode, readDeck } from "../deckcode.js";
import {
  cardSearch,
  classes,
  classKey,
  className,
  coverDot,
  createPool,
  describe,
  forget,
  heroName,
  keep,
  keywords,
  recall,
} from "../pool.js";
import { t } from "../text.js";
import { escapeHtml } from "../ui.js";
import { glyph } from "./art.js";
import { mount as table } from "./duel.js";

const FEWEST = 15;
const MOST = 40;
const lists = "https://api.hearthstonejson.com/v1/";
const title = t`Hearthstone against the crab`;

// What the cards call the keywords the engine knows by its own names.
const terms = {
  guard: "Taunt",
  shell: "Divine Shield",
  venom: "Poisonous",
  drain: "Lifesteal",
  rush: "Rush",
  charge: "Charge",
  stealth: "Stealth",
  flurry: "Windfury",
  regrow: "Reborn",
  rooted: "Can’t attack",
  elusive: "Elusive",
  immune: "Immune",
  chill: "Freeze",
  keen: "Keen",
};
const words = {
  guard: keywords.TAUNT,
  shell: keywords.DIVINE_SHIELD,
  venom: keywords.POISONOUS,
  drain: keywords.LIFESTEAL,
  rush: keywords.RUSH,
  charge: keywords.CHARGE,
  stealth: keywords.STEALTH,
  flurry: keywords.WINDFURY,
  regrow: keywords.REBORN,
  rooted: keywords.CANT_ATTACK,
  elusive: keywords.ELUSIVE,
  immune: t`Immune`,
  chill: t`Freezing`,
  keen: t`Keen`,
};
const leads = [
  ...Object.values(terms),
  ..."Battlecry,Deathrattle,Combo,Secret,Overload,Inspire,Discover,Choose One,Spell Damage,Silence".split(
    ",",
  ),
];

// ── Looks ─────────────────────────────────────────────────────
const creatures = {
  beast: ["rat", "gull", "turtle", "flea"],
  demon: ["squid", "manta"],
  dragon: ["serpent"],
  elemental: ["wave", "ice", "jelly"],
  mech: ["cannon", "keg"],
  murloc: ["fish", "puffer"],
  naga: ["siren", "serpent"],
  pirate: ["hat", "ship", "anchor"],
  totem: ["drum", "lantern"],
  undead: ["ghost"],
};
const people = ["captain", "helmet", "hermit", "hat", "shell", "crab", "siren", "coral"];
const deeds = [
  [/\bsecret\b/i, "lantern"],
  [/\bfreeze\b/i, "ice"],
  [/\bsummon\b/i, "eggs"],
  [/\brestore\b|\bheal/i, "heart"],
  [/\barmor\b/i, "helmet"],
  [/\bdraw\b|\bdiscover\b|\bhand\b/i, "map"],
  [/\bdamage\b/i, "bolt"],
  [/\bdestroy\b/i, "claw"],
  [/[+]\d/, "bottle"],
];
const emblems = {
  DEATHKNIGHT: "ice",
  DEMONHUNTER: "claw",
  DRUID: "coral",
  HUNTER: "gull",
  MAGE: "bolt",
  PALADIN: "helmet",
  PRIEST: "heart",
  ROGUE: "hat",
  SHAMAN: "cloud",
  WARLOCK: "squid",
  WARRIOR: "anchor",
};
const tally = (list) => {
  const n = new Map();
  for (const x of list) n.set(x, (n.get(x) ?? 0) + 1);
  return [...n];
};
const any = (from, name) => {
  let h = 0;
  for (const c of name) h = (h * 31 + c.charCodeAt(0)) >>> 0;
  return from[h % from.length];
};
function drawing({ kind, tribe, name, text }) {
  if (kind === "weapon") return any(["harpoon", "claw", "anchor"], name);
  if (kind === "unit") return any(creatures[tribe?.split(" ")[0]] ?? people, name);
  return deeds.find(([test]) => test.test(text))?.[1] ?? "spiral";
}
const crew = (list = []) => (list.length === 1 ? list[0].toLowerCase() : "neutral");

function dress(lib) {
  for (const c of lib.cards) {
    c.crew = crew(c.classes);
    c.art ||= drawing(c);
  }
  for (const [hero, power] of Object.entries(lib.powers)) {
    lib.cards[power].crew = hero.toLowerCase();
    lib.cards[power].art = emblems[hero];
  }
  for (const d of lib.decks) Object.assign(d, { crew: d.hero.toLowerCase(), art: emblems[d.hero] });
  return lib;
}

// ── Decks of your own ─────────────────────────────────────────
const notes = {
  rough: t`Plays only part of its text`,
  none: t`Can’t be played yet`,
};
const types = { unit: "MINION", spell: "SPELL", weapon: "WEAPON" };
// Reprints share a name. The one that plays best stands for all of them.
function shelf(lib) {
  const names = new Map();
  const rank = (c) => ({ full: 0, rough: 2, none: 4 })[c.cover] + (c.set !== "CORE");
  const cards = lib.cards.flatMap((c, index) => {
    if (!c.id) return [];
    const cover = c.cover === "part" ? "rough" : c.cover;
    const card = { ...c, index, cover, note: notes[cover], type: types[c.kind], tags: [] };
    const rival = names.get(c.name);
    if (!rival || rank(card) < rank(rival)) names.set(c.name, card);
    return card;
  });
  for (const card of names.values()) card.main = true;
  return createPool({ cards, heroes: lib.heroes });
}
function own(lib, pool, { name, hero, cards }) {
  const list = tally(cards).map(([id, n]) => [pool.get(id).index, n]);
  list.sort(([a], [b]) => lib.cards[a].cost - lib.cards[b].cost || a - b);
  return {
    id: "own",
    name,
    hero,
    blurb: t`Your own ${heroName(className(hero))} deck.`,
    crew: hero.toLowerCase(),
    art: emblems[hero],
    power: lib.powers[hero],
    cards: list,
    own: { name, hero, cards },
  };
}

/**
 * Paste a deck code or pick cards by name, and keep, change or remove decks of
 * your own.
 */
function bench(form, lib, pool, { change, store }) {
  const tile = document.createElement("button");
  tile.type = "button";
  tile.className = "deck crew-neutral";
  tile.innerHTML = `<span class="deck-art">${glyph("map")}</span><b>${t`Add your own`}</b><small>${t`Paste a deck code or pick the cards.`}</small>`;
  form.querySelector(".decks").append(tile);

  const el = document.createElement("div");
  el.innerHTML = `<p class="own-deck" hidden><button type="button" class="link" data-edit>${t`Change this deck`}</button><button type="button" class="link" data-remove>${t`Remove it`}</button></p>
    <section class="bench" aria-label="${t`Your own deck`}" hidden>
      <div class="bench-head"><label>${t`Class`}<select>${classes.map((c) => `<option value="${classKey(c)}">${heroName(c)}</option>`).join("")}</select></label>
        <label>${t`Name`}<input type="text" maxlength="40" data-name></label></div>
      <p class="note" role="status"></p><ul class="bench-list"></ul>
      <div class="buttons"><button type="button" class="btn" data-keep>${t`Keep this deck`}</button><button type="button" class="link" data-close>${t`Cancel`}</button></div></section>
    <p class="source"><span>${t`${pool.count} cards from ${escapeHtml(change.file)}.`}</span>
      <button type="button" class="link" data-change>${t`Change file`}</button><button type="button" class="link" data-forget>${t`Forget it`}</button>
      <a class="link" href="#simulator">${t`Study a single board or a matchup`}</a></p>`;
  form.querySelector("fieldset").append(el);
  const $ = (selector) => el.querySelector(selector);
  const [panel, hero, named] = [$(".bench"), $("select"), $("[data-name]")];
  const chosen = () => lib.decks[form.elements.mine?.value];
  let cards = [];
  let editing;

  const show = (said) => {
    const copies = tally(cards);
    const rows = copies.map(([id, n]) => [pool.get(id), n]);
    rows.sort(([a], [b]) => a.cost - b.cost || a.name.localeCompare(b.name));
    const partly = rows.reduce((sum, [c, n]) => sum + (c.cover === "rough" ? n : 0), 0);
    $(".note").textContent = [
      t`${cards.length} cards`,
      partly && t`${partly} play only part of their text`,
      cards.length < FEWEST && t`a deck needs at least ${FEWEST}`,
      cards.length > MOST && t`a deck holds at most ${MOST}`,
      said,
    ]
      .filter(Boolean)
      .join(" · ");
    $("ul.bench-list").innerHTML = rows
      .map(
        ([
          c,
          n,
        ]) => `<li title="${escapeHtml(describe(c))}"><span class="cost">${c.cost}</span><span>${escapeHtml(c.name)}</span>${coverDot(c)}
        <button type="button" data-less="${c.id}" aria-label="${escapeHtml(t`One ${c.name} fewer`)}">−</button><b>${n}</b>
        <button type="button" data-more="${c.id}" aria-label="${escapeHtml(t`One more ${c.name}`)}">+</button></li>`,
      )
      .join("");
    $("[data-keep]").disabled = cards.length < FEWEST || cards.length > MOST;
  };
  const open = (deck) => {
    editing = deck;
    cards = [...(deck?.own.cards ?? [])];
    if (deck) hero.value = deck.own.hero;
    named.value = deck?.own.name ?? "";
    panel.hidden = false;
    show();
    $(".search input").focus();
  };
  // Leaves out what cannot be played at all, and says so.
  const add = (ids) => {
    const lost = ids.filter((id) => pool.get(id).cover === "none");
    cards.push(...ids.filter((id) => !lost.includes(id)));
    return [...new Set(lost.map((id) => pool.get(id).name))];
  };
  const paste = (text) => {
    if (!hasCode(text) && !/\n\s*\S/.test(text)) return false;
    try {
      const found = readDeck(text, pool);
      if (!found.cards.length) throw Error(t`None of the cards in that list are in your card file.`);
      cards = [];
      const out = [...add(found.cards), ...found.missing];
      // A plain list names no class, but its cards do.
      const [most] = tally(found.cards.flatMap((id) => pool.get(id).classes))
        .filter(([key]) => key !== "NEUTRAL")
        .sort(([, a], [, b]) => b - a);
      hero.value = (found.hero ? classKey(found.hero) : most?.[0]) ?? hero.value;
      named.value = found.title ?? "";
      show(out.length ? t`left out: ${out.join(", ")}` : "");
    } catch (e) {
      show(e.message);
    }
    return true;
  };
  $(".bench-head").after(
    cardSearch(pool, {
      label: t`Add a card`,
      placeholder: t`Add a card by name, or paste a deck code`,
      options: () => ({ hero: className(hero.value) }),
      pick: (c) => show(add([c.id]).length ? t`${c.name} can’t be played yet` : t`${c.name} added`),
      paste,
    }),
  );
  const pick = () => {
    $(".own-deck").hidden = !chosen()?.own;
  };
  form.addEventListener("change", (e) => {
    if (e.target.name === "mine") pick();
  });
  tile.onclick = () => open();
  el.onclick = (e) => {
    const { dataset } = e.target.closest("button") ?? {};
    if (!dataset) return;
    const id = dataset.less ?? dataset.more;
    if (dataset.less) cards.splice(cards.indexOf(id), 1);
    if (dataset.more) cards.push(id);
    if (id) {
      show();
      const [same] = [...el.querySelectorAll(`[data-${dataset.less ? "less" : "more"}]`)].filter(
        (b) => (b.dataset.less ?? b.dataset.more) === id,
      );
      (same ?? $(".search input")).focus();
    } else if ("edit" in dataset) open(chosen());
    else if ("close" in dataset) {
      panel.hidden = true;
      tile.focus();
    } else if ("change" in dataset) change.open();
    else if ("forget" in dataset) change.forget();
    else if ("remove" in dataset) store(undefined, chosen());
    else if ("keep" in dataset) {
      const name = named.value.trim() || heroName(className(hero.value));
      store({ name, hero: hero.value, cards }, editing);
    }
  };
  pick();
  // A file without the classic cards brings no decks.
  if (!lib.decks.some((d) => !d.past)) open();
}

// ── The file ──────────────────────────────────────────────────
function welcome(root, load, { cancel, problem } = {}) {
  root.innerHTML = `<div class="felt bring"><h1 tabindex="-1">${title}</h1>
    <p>${t`Bring your own card file and play the crab with real Hearthstone cards. Nine classic decks are ready, and you can paste the code of your own.`}</p>
    <label class="drop"><span>${icon("upload")}</span><strong>${t`Drop your card file here, or choose it`}</strong>
      <span>${t`cards.collectible.json from HearthstoneJSON`}</span>
      <input type="file" accept=".json,application/json" aria-label="${t`Card file`}"></label>
    <p class="error" role="alert"${problem ? "" : " hidden"}>${escapeHtml(problem ?? "")}</p>
    <h2>${t`Where to get the file`}</h2>
    <p>${t`Open ${`<a href="${lists}latest/enUS/cards.collectible.json" target="_blank" rel="noopener noreferrer">${t`the latest card list`}</a>`} and save it. The duel reads English card texts only.`}</p>
    <p class="note">${t`The file is read on this device and never sent anywhere. This browser keeps a copy so you don’t have to choose it again.`}</p>
    ${cancel ? `<button type="button" class="link" data-cancel>${t`Cancel`}</button>` : ""}</div>`;
  const [drop, strong, error] = [".drop", ".drop strong", ".error"].map((s) => root.querySelector(s));
  const open = async (file) => {
    if (!file) return;
    error.hidden = true;
    drop.classList.add("busy");
    strong.textContent = t`Reading ${file.name}…`;
    try {
      await load(file);
    } catch (e) {
      error.textContent = e.message;
      error.hidden = false;
      drop.classList.remove("busy");
      strong.textContent = t`Drop your card file here, or choose it`;
    }
  };
  root.querySelector("input").onchange = (e) => open(e.target.files[0]);
  drop.ondragover = (e) => {
    e.preventDefault();
    drop.classList.add("over");
  };
  drop.ondragleave = () => drop.classList.remove("over");
  drop.ondrop = (e) => {
    e.preventDefault();
    drop.classList.remove("over");
    open(e.dataTransfer.files[0]);
  };
  if (cancel) root.querySelector("[data-cancel]").onclick = cancel;
}

export function mount(root, { ask }) {
  let game;
  let gone = false;
  const clear = () => {
    game?.unmount();
    game = undefined;
    const el = document.createElement("div");
    root.replaceChildren(el);
    return el;
  };

  async function read(file) {
    const lib = await ask("duel.cards", { file });
    if (!lib.decks.length && !lib.cards.some((c) => c.id))
      throw Error(t`There are no cards in this file. Choose cards.collectible.json from HearthstoneJSON.`);
    return dress(lib);
  }
  async function sit(lib, name) {
    const pool = shelf(lib);
    const kept = (await recall("duel-decks")) ?? [];
    if (gone) return;
    for (const deck of kept) if (deck.cards.every((id) => pool.has(id))) lib.decks.push(own(lib, pool, deck));
    const change = {
      file: name,
      open: () => welcome(clear(), choose, { cancel: () => sit(plain(lib), name) }),
      async forget() {
        await forget();
        location.reload();
      },
    };
    game = table(clear(), {
      ask,
      house: {
        title,
        lead: t`Take the crab from 30 health to zero, with weapons, secrets and everything.`,
        store: "deckapod.hearthstone",
        real: true,
        words,
        terms,
        leads,
        second: t`You go second, with an extra card and a Coin.`,
        load: async () => lib,
        bench: (form, _, again) =>
          bench(form, lib, pool, {
            change,
            // A match in progress may still need the old one, so it only hides.
            async store(deck, old) {
              if (old) old.past = true;
              if (deck) lib.decks.push(own(lib, pool, deck));
              const mine = lib.decks.filter((d) => d.own && !d.past).map((d) => d.own);
              await keep("duel-decks", mine);
              again(deck ? lib.decks.length - 1 : lib.decks.findIndex((d) => !d.past));
            },
          }),
      },
    });
  }
  const plain = (lib) => ({ ...lib, decks: lib.decks.filter((d) => !d.own) });
  async function choose(file) {
    const lib = await read(file);
    if (gone) return;
    await keep("cards", { name: file.name, file: new Blob([file]) });
    await sit(lib, file.name);
  }

  const wait = clear();
  wait.innerHTML = `<h1 tabindex="-1">${title}</h1><p>${t`Shuffling…`}</p>`;
  recall("cards")
    .then(async (saved) => {
      if (gone) return;
      if (!saved) return welcome(clear(), choose);
      await sit(await read(new File([saved.file], saved.name)), saved.name);
    })
    .catch((e) => gone || welcome(clear(), choose, { problem: e.message }));

  return {
    unmount() {
      gone = true;
      game?.unmount();
    },
  };
}
