// How Riptide's cards look: their colors, their cost and the words on them.
import { language, sentencesOf, t, translate } from "../text.js";
import { escapeHtml } from "../ui.js";
import { glyph } from "./art.js";

/** The five currents. A card with two of them wears the colors of both. */
const currents = {
  L: {
    name: t`Light`,
    mark: '<circle cx="8" cy="8" r="3.300"/><path d="M8 .8v2.600M8 12.600v2.600M.8 8h2.600M12.600 8h2.600M2.900 2.900l1.900 1.900M11.200 11.200l1.900 1.900M13.100 2.900l-1.900 1.900M4.800 11.200l-1.900 1.900" stroke="currentColor" stroke-width="1.700" stroke-linecap="round"/>',
  },
  D: { name: t`Deep`, mark: '<path d="M8 .8c3 4 5 6.300 5 9a5 5 0 0 1-10 0c0-2.700 2-5 5-9Z"/>' },
  W: {
    name: t`Wreck`,
    mark: '<path fill-rule="evenodd" d="M8 1.200c3.800 0 6.300 2.500 6.300 5.900 0 2-.9 3.300-2.300 4.100v3H4v-3C2.600 10.400 1.700 9.100 1.700 7.100c0-3.400 2.500-5.900 6.300-5.900ZM5.400 6a1.700 1.700 0 1 0 0 3.400 1.700 1.700 0 0 0 0-3.400Zm5.200 0a1.700 1.700 0 1 0 0 3.400 1.700 1.700 0 0 0 0-3.400Z"/>',
  },
  E: {
    name: t`Ember`,
    mark: '<path d="M8.600.6c.6 3 4.800 4.400 4.800 8.900a5.400 5.400 0 0 1-10.800.200C2.600 7 4 6 4.700 4.200c.9.800 1.200 1.600 1.200 2.500C7.900 5.200 9 3.200 8.600.6Z"/>',
  },
  K: {
    name: t`Kelp`,
    mark: '<path d="M2 13.500C1.500 6 6 1.800 14 1.500 14.300 9.500 10 14 4.600 12.600L9.500 7 3.300 14.800Z"/>',
  },
};
// The bright, middle and dark color of each, for sparks and splashes.
const sparks = {
  L: ["#ffd76a", "#fffbe0", "#d19a2a"],
  D: ["#6fb7ff", "#e3f4ff", "#2f6fd6"],
  W: ["#b08be8", "#f0e4ff", "#6f4fb0"],
  E: ["#ff6a3d", "#ffd0b0", "#d8402f"],
  K: ["#63cf7c", "#e0ffd9", "#2f8f4a"],
};
export const palette = {};
for (const a of Object.keys(sparks)) {
  palette[crew(a)] = sparks[a];
  for (const b of Object.keys(sparks))
    if (a !== b) palette[crew(a + b)] = [sparks[a][0], "#ffffff", sparks[b][0]];
}
/** The name that carries a card's colors in the style sheet and in `palette`. */
export function crew(colors) {
  return colors ? `rt-${colors.toLowerCase()}` : "neutral";
}

/** One current or a number, as it stands in a cost. */
export const pip = (c) =>
  currents[c]
    ? `<i class="rt-pip crew-${crew(c)}" role="img" aria-label="${currents[c].name}"><svg viewBox="0 0 16 16" fill="currentColor" aria-hidden="true">${currents[c].mark}</svg></i>`
    : `<i class="rt-pip rt-any">${c}</i>`;
const pips = (cost) => [...cost.matchAll(/\d+|[A-Z]/g)].map(([c]) => pip(c)).join("");
/** Escape a text of the engine and draw the costs in it. */
export const inked = (text) => escapeHtml(text).replace(/\{(\w+)\}/g, (_, c) => pip(c));

export const kinds = {
  land: t`Land`,
  creature: t`Creature`,
  instant: t`Instant`,
  sorcery: t`Sorcery`,
  enchantment: t`Enchantment`,
};
/** What each keyword is called, what it does, and the picture that stands for it. */
export const keywords = {
  flying: [t`Flying`, t`Can only be blocked by creatures with flying or reach.`, "gull"],
  first_strike: [t`First strike`, t`Deals its combat damage before others do.`, "harpoon"],
  vigilance: [t`Vigilance`, t`Attacks without turning sideways, so it can still block.`, "lantern"],
  lifelink: [t`Lifelink`, t`Damage it deals also heals its owner.`, "heart"],
  flash: [t`Flash`, t`Can be cast at any time, even in the middle of a fight.`, "flame"],
  deathtouch: [t`Deathtouch`, t`Any damage it deals to a creature is deadly.`, "skull"],
  haste: [t`Haste`, t`Can attack in the turn it arrives.`, "bolt"],
  menace: [t`Menace`, t`It takes two creatures or more to block it.`, "claws"],
  hexproof: [t`Hexproof`, t`The other player cannot aim at it.`, "shell"],
  reach: [t`Reach`, t`Can block creatures with flying.`, "net"],
  trample: [t`Trample`, t`Damage beyond what kills its blockers goes on to the player.`, "whale"],
};
/** Words that appear in texts and may need a reminder. */
export const terms = [
  [/\bcounter\b/i, t`Counter`, t`The spell is gone and does nothing.`],
  [
    /\btap(s|ped)?\b/i,
    t`Tap`,
    t`Turned sideways. It can’t attack, block or give mana until its owner’s next turn.`,
  ],
  [/\bfights\b/i, t`Fight`, t`Both deal damage equal to their attack to each other.`],
  [/\bfirst strike\b/i, ...keywords.first_strike],
  [/\bhexproof\b/i, ...keywords.hexproof],
  [/\bwith flying\b/i, ...keywords.flying],
];

// German keeps its capitals in the middle of a list.
const listed = (keys) =>
  keys
    .map((k) => keywords[k][0])
    .map((name, i) => (i && language === "en" ? name.toLowerCase() : name))
    .join(", ");
/** Dress what the engine knows about its cards for the table. */
export const dressed = (cards) =>
  cards.map((c) => ({
    ...c,
    crew: crew(c.kind === "land" ? c.gives : c.colors),
    unit: c.kind === "creature",
    name: translate(c.name),
    words: [
      c.keys.length && `<b>${listed(c.keys)}.</b>`,
      c.gives && t`Gives ${[...c.gives].map(pip).join(" ")}.`,
      c.text && inked(sentencesOf(c.text).map(translate).join(" ")),
    ]
      .filter(Boolean)
      .join(" "),
  }));

const stats = (c, u) =>
  c.unit
    ? `<span class="stat attack">${u?.attack ?? c.attack}</span><span class="stat health${u && u.health < u.max ? " hurt" : ""}">${u?.health ?? c.health}</span>`
    : "";
/** A whole card. `u` is the creature as it stands on the table. */
export const face = (c, u) =>
  `<span class="dcard crew-${c.crew} rt-${c.kind}${c.unit || c.kind === "land" ? "" : " kind-spell"}${c.cost >= 6 ? " grand" : ""}">
      <span class="art">${glyph(c.art)}</span>${c.kind === "land" ? "" : `<span class="rt-price">${pips(c.price)}</span>`}
      <b class="name">${escapeHtml(c.name)}</b><span class="text">${c.words}</span>
      <small class="tribe">${kinds[c.kind]}</small>${stats(c, u)}<i class="shine"></i></span>`;
export const hidden = '<span class="dcard crew-neutral hidden-card"><b>?</b></span>';

/** What a screen reader says about a card. */
export const spoken = (c) => {
  const words = c.words
    .replace(/<i class="rt-pip[^>]*aria-label="([^"]*)".*?<\/i>/g, "$1")
    .replace(/<[^>]+>/g, "");
  return `${
    c.unit
      ? t`${c.name}, costs ${c.cost}, ${c.attack} attack, ${c.health} health.`
      : c.kind === "land"
        ? `${c.name}.`
        : t`${c.name}, costs ${c.cost}.`
  } ${words}`;
};

/** A creature on the table. `tag` is the name the crab gave it. */
export function piece(u, c, { tag, cards }) {
  const states = {
    "rt-tapped": u.tapped,
    frozen: u.frozen || (u.held && u.tapped),
    asleep: u.asleep,
    attacking: u.attacking,
    "rt-flies": u.keys.includes("flying"),
    "rt-proof": u.keys.includes("hexproof"),
  };
  const classes = ["piece", `crew-${c.crew}`, ...Object.keys(states).filter((k) => states[k])];
  const said = [
    t`${c.name}, ${u.attack} attack, ${u.health} health`,
    ...u.keys.map((k) => keywords[k][0]),
    ...u.charms.map((id) => cards[id].name),
    u.tapped && t`Tapped`,
    u.attacking && t`Attacking`,
  ];
  const badges = [
    ...u.keys.map((k) => `<i>${glyph(keywords[k][2])}</i>`),
    ...u.charms.map((id) => `<i class="rt-worn crew-${cards[id].crew}">${glyph(cards[id].art)}</i>`),
  ];
  return `<button type="button" class="${classes.join(" ")}" data-id="${u.id}" data-card="${u.card}"
      aria-label="${escapeHtml(said.filter(Boolean).join(", "))}">
      <span class="body"><span class="art">${glyph(c.art)}</span></span><small class="name">${escapeHtml(c.name)}</small>
      ${badges.length ? `<span class="badges">${badges.join("")}</span>` : ""}${stats(c, u)}
      ${tag ? `<span class="tag">${escapeHtml(tag)}</span>` : ""}</button>`;
}
/** Something lasting that is no creature. */
export const charm = ({ id, card }, c) =>
  `<button type="button" class="rt-charm crew-${c.crew}" data-id="${id}" data-card="${card}" aria-label="${escapeHtml(spoken(c))}">${glyph(c.art)}<small class="name">${escapeHtml(c.name)}</small></button>`;
/** A spell or an ability that waits for both players to let it happen. */
export const waiting = ({ id, card, ability, seat }, c) =>
  `<button type="button" class="rt-waiting${ability ? " rt-ability" : ""}" data-id="${id}" data-card="${card}" data-seat="${seat}" aria-label="${escapeHtml(spoken(c))}">${face(c)}</button>`;
/** The lands of a player, one by one. What is spent lies sideways. */
export const lands = (list, cards) =>
  list
    .map(
      ({ card, n, open }) =>
        `<span class="rt-lands" data-card="${card}" role="img" aria-label="${escapeHtml(t`${cards[card].name}: ${open} of ${n} ready`)}">${Array.from({ length: n }, (_, i) => `<i class="crew-${cards[card].crew}${i < open ? "" : " rt-spent"}">${glyph(cards[card].art)}</i>`).join("")}</span>`,
    )
    .join("");
