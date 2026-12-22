// How the cards, finds and statuses of Deep Dive look, and the words for them.
import { sentencesOf, t, translate } from "../text.js";
import { escapeHtml } from "../ui.js";
import { glyph, signs } from "./art.js";

export const kinds = { attack: t`Attack`, skill: t`Skill`, power: t`Power`, junk: t`Junk` };
export const rarities = { basic: t`Basic`, common: t`Common`, uncommon: t`Uncommon`, rare: t`Rare` };
/** For sparks and splashes. */
export const palette = {
  attack: ["#ff6a3d", "#ffd0b0", "#d8402f"],
  skill: ["#5cc8e8", "#e3faff", "#2f8fb8"],
  power: ["#ffd35a", "#fffbe0", "#d19a2a"],
  junk: ["#8d968f", "#d9ded8", "#5c645f"],
};

/** What a status means for whoever has it. */
export const statusText = {
  might: (n) => (n < 0 ? t`Hits deal ${-n} less damage.` : t`Hits deal ${n} more damage.`),
  rush: (n) => t`Hits deal ${n} more damage until the end of this turn.`,
  grip: (n) => (n < 0 ? t`Gains ${-n} less guard each time.` : t`Gains ${n} more guard each time.`),
  exposed: (n) => t`Takes half as much damage again from hits. Turns left: ${n}.`,
  weary: (n) => t`Hits deal a quarter less. Turns left: ${n}.`,
  leaky: (n) => t`Gains a quarter less guard. Turns left: ${n}.`,
  venom: (n) => t`Loses ${n} health at the start of its turn. Then it is one less.`,
  spines: (n) => t`Whoever hits it takes ${n} damage.`,
  crust: (n) => t`Gains ${n} guard at the end of its turn. A hit that hurts takes one off.`,
  slips: (n) => t`Hits that do nothing: ${n}.`,
  anchored: () => t`Guard stays from turn to turn.`,
  echo: (n) => t`Attacks that count twice: ${n}.`,
};
/** What a word on a card means, without a number. */
const glossary = {
  might: t`Hits deal that much more damage.`,
  rush: t`Hits deal that much more damage until the end of this turn.`,
  grip: t`Guard from cards counts that much more.`,
  exposed: t`Takes half as much damage again from hits. Lasts that many turns.`,
  weary: t`Hits deal a quarter less. Lasts that many turns.`,
  leaky: t`Gains a quarter less guard. Lasts that many turns.`,
  venom: t`Loses that much health at the start of its turn, then one less each turn. Guard does not help.`,
  spines: t`Whoever hits it takes that much damage.`,
  crust: t`Gains that much guard at the end of its turn. A hit that hurts takes one off.`,
};
const marks = {
  sinks: [t`Sinks`, t`Gone for the rest of the fight once you play it.`],
  drifts: [t`Drifts off`, t`Sinks if it is still in your hand at the end of your turn.`],
  stays: [t`Stays in your hand`, t`You don’t discard it at the end of your turn.`],
  deep: [t`X`, t`Costs all the air you have left.`],
  stuck: [t`Junk`, t`You can’t play it. It is only in your way, and gone after the fight.`],
};

const letterless = (word) => `(?<![\\p{L}])${word}(?![\\p{L}])`;
/** Dress what the engine knows for the table: names and texts in your language. */
export function dress(lib) {
  const names = Object.fromEntries(lib.statuses.map((s) => [s.id, translate(s.name)]));
  const known = new RegExp(letterless(`(${Object.values(names).join("|")})`), "gu");
  /** A text of the engine as markup. `usual` is what it says without your statuses. */
  const words = (text, usual) => {
    const say = (raw) => sentencesOf(raw).map(translate).join(" ");
    const [now, then] = [say(text), usual === undefined ? undefined : say(usual)];
    // Color the numbers that differ, where the words around them agree.
    const [a, b] = [now, then ?? now].map((s) => s.split(/(\d+)/));
    const same = a.length === b.length && a.every((part, i) => i % 2 || part === b[i]);
    return a
      .map((part, i) => {
        if (!(i % 2)) return escapeHtml(part).replace(known, '<b class="dd-term">$1</b>');
        if (!same || part === b[i]) return part;
        return `<b class="dd-${Number(part) > Number(b[i]) ? "more" : "less"}">${part}</b>`;
      })
      .join("");
  };
  const cards = lib.cards.map((c) => ({
    ...c,
    name: translate(c.name),
    faces: c.faces.map((f) => ({ ...f, words: words(f.text) })),
  }));
  const finds = lib.finds.map((f) => ({ ...f, name: translate(f.name), words: words(f.text) }));
  const foes = lib.foes.map((f) => ({
    ...f,
    name: translate(f.name),
    moves: f.moves.map((m) => ({ name: translate(m.name), words: words(m.text) })),
  }));
  const deals = lib.deals.map((d) => ({
    ...d,
    name: translate(d.name),
    pitch: translate(d.pitch),
    offers: d.offers.map((o) => ({ say: translate(o.say), words: words(o.text) })),
  }));
  /** The words on a card that may need explaining, as terms with their meaning. */
  const explain = (c, sharp) => {
    const { text, marks: has } = c.faces[Number(sharp)];
    const plain = sentencesOf(text).map(translate).join(" ");
    const said = Object.keys(glossary).filter((id) => new RegExp(letterless(names[id]), "u").test(plain));
    return [
      ...has.filter((m) => marks[m]).map((m) => marks[m]),
      ...said.map((id) => [names[id], glossary[id]]),
    ];
  };
  return { ...lib, cards, finds, foes, deals, names, words, explain };
}

const title = (c, sharp) => `${escapeHtml(c.name)}${sharp ? '<i class="dd-plus">+</i>' : ""}`;
/** The name of a card within a sentence, as markup. */
export const called = (c, sharp) => `<b class="dd-called dd-is-${c.kind}">${title(c, sharp)}</b>`;
/**
 * A whole card. `held` is the card as you hold it: what it costs now, what it
 * says with your statuses, and what it adds up to where that is not written.
 */
export function face(lib, { def, sharp }, held) {
  const c = lib.cards[def];
  const f = c.faces[Number(sharp)];
  const cost = held?.cost ?? f.cost;
  const change = held && cost !== f.cost ? (cost < f.cost ? " less" : " more") : "";
  const price = f.marks.includes("stuck")
    ? ""
    : `<span class="cost${change}">${f.marks.includes("deep") && !held?.free ? "X" : cost}</span>`;
  const [n, times] = held?.now ?? [];
  const sum = held?.now ? `<em class="dd-sum">${times > 1 ? t`Now ${n} × ${times}` : t`Now ${n}`}</em>` : "";
  return `<span class="dcard crew-dd-${c.kind} dd-rank-${c.rarity}${c.kind === "attack" ? "" : " kind-spell"}${c.rarity === "rare" ? " grand" : ""}${sharp ? " dd-sharp" : ""}">
      <span class="art">${glyph(c.art)}</span>${price}
      <b class="name">${title(c, sharp)}</b><span class="text"><span>${held ? lib.words(held.text, f.text) : f.words}${sum}</span></span>
      <small class="tribe">${kinds[c.kind]}</small><i class="shine"></i></span>`;
}

/** The round picture of something you found. */
export const trinket = (find, count) =>
  `<span class="dd-trinket dd-rank-${find.grand ? "grand" : find.rarity}">${glyph(find.art)}${find.every && count !== undefined ? `<b>${count}</b>` : ""}</span>`;

/** The statuses of a body, each as its sign and how much of it there is. */
export const statuses = (status) =>
  Object.entries(status)
    .map(([id, n]) => {
      const [art, color] = signs[id];
      return `<span class="dd-sign${id === "anchored" ? " alone" : ""}" style="--c:${color}" data-status="${id}">${glyph(art)}<b>${id === "anchored" ? "" : n}</b></span>`;
    })
    .join("");

const mark = (kind, art, text = "") =>
  `<span class="dd-mark dd-${kind}">${glyph(art)}${text ? `<b>${text}</b>` : ""}</span>`;
/** What a creature is about to do, at a glance. */
export function intent({ hit, guard, good, bad, junk, call }) {
  const marks = [
    hit && mark("hit", "sword", hit[1] > 1 ? `${hit[0]}×${hit[1]}` : hit[0]),
    guard && mark("guard", "shield"),
    good && mark("good", "up"),
    bad && mark("bad", "down"),
    junk && mark("junk", "blot"),
    call && mark("call", "echo"),
  ].filter(Boolean);
  return marks.join("") || mark("good", "bubbles");
}
/** Health as a bar. `loss` is what a move you are aiming would take. */
export function life({ health, limit, guard }, { loss = 0, falls = false, spent = 0 } = {}) {
  const share = (n) => `${(100 * Math.max(0, n)) / limit}%`;
  const left = falls ? 0 : Math.max(0, health - loss);
  return `${guard ? `<span class="dd-guard${spent ? " spent" : ""}">${glyph("shield")}<b>${Math.max(0, guard - spent)}</b></span>` : ""}
    <span class="dd-bar"><i class="late" style="width:${share(health)}"></i><i style="width:${share(left)}"></i>
      <b>${loss ? `${health} → ${left}` : `${Math.max(0, health)}<small>/${limit}</small>`}</b></span>`;
}
