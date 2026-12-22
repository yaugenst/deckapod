// Read the deck codes and deck lists that the game and deck sites copy out.
import { t } from "./text.js";

// A code holds card numbers in groups: single copies, pairs, then any count.
export function decode(code) {
  let bytes;
  try {
    bytes = Uint8Array.from(atob(code), (c) => c.charCodeAt(0));
  } catch {
    throw Error(t`That deck code is incomplete. Copy it again.`);
  }
  let at = 0;
  const next = () => {
    let value = 0;
    for (let shift = 1; ; shift *= 128) {
      const byte = bytes[at++];
      if (byte === undefined || shift > 2 ** 35) throw Error(t`That deck code is incomplete. Copy it again.`);
      value += (byte & 127) * shift;
      if (byte < 128) return value;
    }
  };
  if (next() !== 0 || next() !== 1) throw Error(t`That is not a deck code this page can read.`);
  next(); // Format, such as Standard or Wild.
  const heroes = Array.from({ length: next() }, next);
  const cards = [];
  for (const copies of [1, 2, undefined]) {
    for (let left = next(); left > 0; left--) {
      const card = next();
      cards.push([card, copies ?? next()]);
    }
  }
  return { hero: heroes[0], cards };
}

const CODE = /(?:^|\s)(AA[A-Za-z0-9+/]{18,}={0,2})(?=\s|$)/;
export const hasCode = (text) => CODE.test(text);

/**
 * Cards from pasted text: a deck code with or without the text around it, or
 * one card per line such as `2x (4) Fireball`. `find` looks up a name or ID and
 * `number` a card number. Returns IDs, and whatever could not be found.
 */
export function readDeck(text, { find, number, heroes }) {
  const cards = [];
  const missing = [];
  const add = (card, label, copies) => {
    if (!card) missing.push(label);
    else cards.push(...Array(Math.min(copies, 30)).fill(card));
  };
  const title = /^###\s*(.+)$/m.exec(text)?.[1].trim();
  const code = CODE.exec(text)?.[1];
  if (code) {
    const deck = decode(code);
    for (const [id, copies] of deck.cards) add(number(id), `#${id}`, copies);
    return { cards, missing, title, hero: heroes.get(deck.hero) };
  }
  for (const raw of text.split(/\r?\n/)) {
    const line = raw.replace(/^#+/, "").trim();
    if (!line || (raw.startsWith("#") && !/^\d+x? \(\d+\) /.test(line))) continue;
    const [, copies = 1, name] = /^(?:(\d+)\s*[x×]?\s+)?(?:\(\d+\)\s*)?(.+)$/i.exec(line);
    add(find(name), name, Number(copies));
  }
  return { cards, missing, title };
}
