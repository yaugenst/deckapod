// Every game in the app. A study shares the comparison screen. A playable game
// brings its own screen instead: give the entry a `load` function that imports a
// module exporting `mount(root, { ask })`, which draws inside `root` and returns
// `{ unmount() }`. `cards` is the hand shown on the front page. `raised` lifts
// some of them.
import { back, face } from "./art.js";
import { games } from "./classic.js";
import { glyph } from "./duel/art.js";
import { t } from "./text.js";
import { $, escapeHtml } from "./ui.js";

export const catalog = {
  duel: {
    title: t`Duel`,
    description: t`Pick one of four decks and fight the crab, unit by unit, from 30 health to zero.`,
    load: () => import("./duel/duel.js"),
  },
  maumau: {
    title: t`Mau-Mau`,
    description: t`A full game against the crab. Shed your cards, and mind the sevens.`,
    cards: ["7S", "8H", "QC", "JD"],
    raised: [3],
    load: () => import("./maumau.js"),
  },
  ...games,
  hearthstone: {
    title: "Hearthstone",
    description: t`Bring your own card file and fight the crab with a deck you know.`,
    cards: ["", "", ""],
    load: () => import("./duel/hearthstone.js"),
  },
  // Single boards and matchups in the older simulator. The Hearthstone table
  // links here.
  simulator: { title: "Hearthstone", within: "hearthstone" },
};
const listed = Object.entries(catalog).filter(([, { within }]) => !within);

// The crews of the duel, dealt as a hand.
const emblem = (crew, art) => `<span class="emblem crew-${crew}">${glyph(art)}</span>`;
const emblems = [
  emblem("storm", "bolt"),
  emblem("claw", "crab"),
  emblem("ghost", "ship"),
  emblem("deep", "turtle"),
];

function tile([id, { title, description, cards = ["", "", ""], raised = [] }]) {
  const fan = (id === "duel" ? emblems : cards.map((card) => (card ? face(card) : back)))
    .map((card, i, { length }) => {
      const d = i - (length - 1) / 2;
      const lift = raised.includes(i) ? 16 : 0;
      return `<span class="card" style="--d:${d};--angle:${d * 5}deg;--drop:${d * d * 2 - lift}px">${card}</span>`;
    })
    .join("");
  return `<a class="tile table-${id}" href="#${id}">
    <span class="fan" aria-hidden="true" style="--cards:${id === "duel" ? emblems.length : cards.length}">${fan}</span>
    <b>${escapeHtml(title)}</b><span>${escapeHtml(description)}</span></a>`;
}

export function renderCatalog() {
  $("tabs").innerHTML = listed.map(([id, { title }]) => `<a href="#${id}">${escapeHtml(title)}</a>`).join("");
  $("lobby").innerHTML = listed.map(tile).join("");
}

export function markTab(active) {
  for (const tab of $("tabs").children) {
    const current = tab.hash === `#${catalog[active]?.within ?? active}`;
    if (current) tab.setAttribute("aria-current", "page");
    else tab.removeAttribute("aria-current");
    // Keep the open game in sight when the tabs scroll sideways.
    if (current) $("tabs").scrollLeft = tab.offsetLeft - ($("tabs").clientWidth - tab.offsetWidth) / 2;
  }
}
