// The card file in use, for every Hearthstone screen: looking up cards by name,
// sample decks, and keeping the file on this device between visits.
import { t } from "./text.js";
import { escapeHtml } from "./ui.js";

// The engine knows the classes by their English names.
const heroes = {
  "Death Knight": t`Death Knight`,
  "Demon Hunter": t`Demon Hunter`,
  Druid: t`Druid`,
  Hunter: t`Hunter`,
  Mage: t`Mage`,
  Paladin: t`Paladin`,
  Priest: t`Priest`,
  Rogue: t`Rogue`,
  Shaman: t`Shaman`,
  Warlock: t`Warlock`,
  Warrior: t`Warrior`,
};
export const classes = Object.keys(heroes);
/** What to call a class on the page. Decks without a name of their own use it too. */
export const heroName = (hero) => heroes[hero] || hero;
export const classKey = (hero) => hero.toUpperCase().replaceAll(" ", "");
export const className = (key) => classes.find((c) => classKey(c) === key);

const fold = (text) =>
  text
    .normalize("NFD")
    .replace(/[\u0300-\u036f'’.,!]/g, "")
    .replace(/[^\p{L}\p{N}]+/gu, " ")
    .trim()
    .toLowerCase();

const extra = [
  { id: "_token", name: t`Token`, type: "MINION" },
  { id: "_coin", name: t`The Coin`, type: "SPELL", cost: 0, text: t`One more mana this turn.` },
];

export function createPool({ cards, heroes, build }) {
  const ids = new Map();
  const names = new Map();
  const numbers = new Map();
  for (const card of [...cards, ...extra]) {
    card.fold = fold(card.name);
    ids.set(card.id, card);
    if (card.number) numbers.set(card.number, card.id);
    if (card.main) names.set(card.fold, card.id);
  }
  return {
    build,
    count: cards.length,
    heroes: new Map(heroes),
    get: (id) => ids.get(id) || { id, name: id, type: "MINION", tags: [], text: "", cover: "none" },
    has: (id) => ids.has(id),
    find: (text) => (ids.has(text) ? text : names.get(fold(text))),
    number: (n) => numbers.get(n),
    /** The best matches for what someone has typed so far. */
    search(text, { hero, kinds, limit = 8 } = {}) {
      const query = fold(text);
      if (!query) return [];
      const parts = query.split(" ");
      const own = hero && classKey(hero);
      const found = [];
      for (const card of cards) {
        if (!card.main || (kinds && !kinds.includes(card.type))) continue;
        if (!parts.every((part) => card.fold.includes(part))) continue;
        const fits = !own || card.classes.some((c) => c === own || c === "NEUTRAL") || !card.classes.length;
        const start = card.fold.startsWith(query) ? 0 : ` ${card.fold}`.includes(` ${query}`) ? 1 : 2;
        found.push([start + (fits ? 0 : 3), card]);
      }
      found.sort(([a, x], [b, y]) => a - b || x.fold.length - y.fold.length || x.cost - y.cost);
      return found.slice(0, limit).map(([, card]) => card);
    },
    // Thirty familiar cards on a curve, chosen among those the engine can play.
    sample(hero) {
      const own = classKey(hero);
      const usable = (core) =>
        cards.filter(
          (c) =>
            c.main &&
            c.cover !== "none" &&
            (!core || c.set === "CORE") &&
            ["MINION", "SPELL", "WEAPON"].includes(c.type) &&
            (!c.classes.length || c.classes.includes("NEUTRAL") || c.classes.includes(own)) &&
            (c.type !== "MINION" || (c.attack > 0 && c.health > 0)),
        );
      const from = usable(true).length >= 30 ? usable(true) : usable(false);
      const taken = new Set();
      const take = (cost, body) => {
        const rank = (c) =>
          (c.classes.includes(own) ? 0 : 2) + (c.cover === "full" ? 0 : 1) + (c.type === "MINION" && !c.text);
        const [card] = from
          .filter((c) => c.cost === cost && !taken.has(c.id) && (!body || c.type === "MINION"))
          .sort((a, b) => rank(a) - rank(b) || a.fold.localeCompare(b.fold));
        if (card) taken.add(card.id);
      };
      for (const cost of [1, 2, 2, 3, 3, 4, 4, 5, 6, 7]) take(cost, true);
      for (const cost of [1, 2, 3, 4, 5, 1, 2, 3, 6, 4]) if (taken.size < 15) take(cost, false);
      return [...taken].flatMap((id) => [id, id]);
    },
  };
}

export const covers = {
  full: t`Plays as printed`,
  rough: t`Plays roughly: part of the text is simplified`,
  none: t`Only its cost, stats and keywords count`,
};
export const coverDot = ({ cover }) =>
  cover
    ? `<i class="cover ${cover}" role="img" aria-label="${covers[cover]}" title="${covers[cover]}"></i>`
    : "";
export const keywords = {
  TAUNT: t`Taunt`,
  DIVINE_SHIELD: t`Divine Shield`,
  STEALTH: t`Stealth`,
  POISONOUS: t`Poisonous`,
  LIFESTEAL: t`Lifesteal`,
  WINDFURY: t`Windfury`,
  REBORN: t`Reborn`,
  RUSH: t`Rush`,
  CHARGE: t`Charge`,
  ELUSIVE: t`Elusive`,
  CANT_ATTACK: t`Can’t attack`,
};
export const describe = (card) =>
  [
    card.type === "MINION" || card.type === "WEAPON" ? `${card.attack}/${card.health}` : "",
    card.text || card.tags?.map((tag) => keywords[tag] || tag).join(", "),
  ]
    .filter(Boolean)
    .join(" · ");

/**
 * Type a few letters and pick a card. The matches open below the field, on the
 * page. `paste` may claim longer text, such as a deck code.
 */
export function cardSearch(pool, { label, placeholder, options, pick, paste }) {
  const el = document.createElement("div");
  el.className = "search";
  el.innerHTML = `<input type="text" role="combobox" autocomplete="off" spellcheck="false" aria-expanded="false"
    aria-autocomplete="list" aria-label="${escapeHtml(label)}" placeholder="${escapeHtml(placeholder)}">
    <ul role="listbox" aria-label="${t`Matching cards`}" hidden></ul>`;
  const [input, list] = el.children;
  let found = [];
  let at = 0;
  const mark = () => {
    for (const [i, li] of [...list.children].entries()) li.ariaSelected = String(i === at);
    list.children[at]?.scrollIntoView({ block: "nearest" });
  };
  const show = () => {
    found = pool.search(input.value, options());
    at = 0;
    list.innerHTML = found
      .map(
        (card) => `<li role="option"><span class="cost">${card.cost}</span>
        <span><b>${escapeHtml(card.name)}</b><small>${escapeHtml(describe(card))}</small></span>${coverDot(card)}</li>`,
      )
      .join("");
    if (!found.length && input.value.trim())
      list.innerHTML = `<li class=none>${t`No card with that name.`}</li>`;
    list.hidden = !list.children.length;
    input.ariaExpanded = String(!list.hidden);
    mark();
  };
  const choose = (card) => {
    if (!card) return;
    pick(card);
    input.value = "";
    show();
    input.focus();
  };
  input.oninput = () => {
    if (paste?.(input.value)) input.value = "";
    show();
  };
  input.onpaste = (event) => {
    if (!paste?.(event.clipboardData.getData("text"))) return;
    event.preventDefault();
    input.value = "";
    show();
  };
  input.onkeydown = (event) => {
    if (event.key === "ArrowDown") at = Math.min(at + 1, found.length - 1);
    else if (event.key === "ArrowUp") at = Math.max(at - 1, 0);
    else if (event.key === "Enter") choose(found[at]);
    else if (event.key === "Escape" && input.value) {
      input.value = "";
      show();
      event.stopPropagation();
    } else return;
    event.preventDefault();
    mark();
  };
  list.onclick = (event) => {
    const li = event.target.closest("[role=option]");
    if (li) choose(found[[...list.children].indexOf(li)]);
  };
  return el;
}

// The file and decks stay in this browser's own storage. A browser that refuses
// storage, as in some private windows, just asks for the file again.
const store = (mode, run) =>
  new Promise((resolve) => {
    let request;
    try {
      request = indexedDB.open("deckapod", 1);
    } catch {
      return resolve();
    }
    request.onupgradeneeded = () => request.result.createObjectStore("kept");
    request.onerror = () => resolve();
    request.onsuccess = () => {
      const db = request.result;
      const change = db.transaction("kept", mode);
      const asked = run(change.objectStore("kept"));
      change.oncomplete = () => {
        db.close();
        resolve(asked?.result);
      };
      change.onabort = change.onerror = () => {
        db.close();
        resolve();
      };
    };
  });
export const recall = (key) => store("readonly", (kept) => kept.get(key));
export const keep = (key, value) => store("readwrite", (kept) => kept.put(value, key));
export const forget = () => store("readwrite", (kept) => kept.clear());
