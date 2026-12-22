// Every game in the app. A study shares the comparison screen. A playable game
// brings its own screen instead: give the entry a `load` function that imports a
// module exporting `mount(root, { ask })`, which draws inside `root` and returns
// `{ unmount() }`. `cards` is the hand shown on the front page. `raised` lifts
// some of them.
import { back, face } from "./art.js";
import { games } from "./classic.js";
import { $, escapeHtml } from "./ui.js";

export const catalog = {
  duel: {
    title: "Duel",
    description: "Pick one of four decks and fight the crab, unit by unit, from 30 health to zero.",
    load: () => import("./duel/duel.js"),
  },
  maumau: {
    title: "Mau-Mau",
    description: "A full game against the crab. Shed your cards, and mind the sevens.",
    cards: ["7S", "8H", "QC", "JD"],
    raised: [3],
    load: () => import("./maumau.js"),
  },
  ...games,
  hearthstone: {
    title: "Hearthstone",
    description: "Bring your own card file, play a turn on a real board and run deck matchups.",
    cards: ["", "", ""],
  },
};

const groups = [
  ["Play against the crab", (game) => game.load],
  ["Study a decision", (game) => !game.load],
];

function tile([id, { title, description, cards = ["", "", ""], raised = [], load }]) {
  const fan = cards
    .map((card, i) => {
      const d = i - (cards.length - 1) / 2;
      const lift = raised.includes(i) ? 16 : 0;
      return `<span class="card" style="--angle:${d * 5}deg;--drop:${d * d * 2 - lift}px">${card ? face(card) : back}</span>`;
    })
    .join("");
  return `<a class="tile${load ? " playable" : ""}" href="#${id}">
    <span class="fan" aria-hidden="true" style="--cards:${cards.length}">${fan}</span>
    <b>${escapeHtml(title)}</b><span>${escapeHtml(description)}</span></a>`;
}

export function renderCatalog() {
  $("tabs").innerHTML = Object.entries(catalog)
    .map(([id, { title }]) => `<a href="#${id}">${escapeHtml(title)}</a>`)
    .join("");
  $("lobby").innerHTML = groups
    .map(([name, belongs]) => {
      const tiles = Object.entries(catalog).filter(([, game]) => belongs(game));
      return tiles.length && `<h2>${name}</h2><div class="tiles">${tiles.map(tile).join("")}</div>`;
    })
    .filter(Boolean)
    .join("");
}

export function markTab(active) {
  for (const tab of $("tabs").children) {
    const current = tab.hash === `#${active}`;
    if (current) tab.setAttribute("aria-current", "page");
    else tab.removeAttribute("aria-current");
    // Keep the open game in sight when the tabs scroll sideways.
    if (current) $("tabs").scrollLeft = tab.offsetLeft - ($("tabs").clientWidth - tab.offsetWidth) / 2;
  }
}
