// The crab at the small tables: poker, blackjack and cribbage. Every hand is
// over after one decision, so it mostly pulls faces, and speaks when a hand
// was worth it.
import { seat } from "./croupier.js";
import { play } from "./sound.js";
import { translate } from "./text.js";

const costumes = {
  draw: { hat: "cowboy", cards: 5 },
  blackjack: { hat: "cousin", cards: 0 },
  cribbage: { hat: "knit", cards: 6 },
};
// Poker hands worth a word, by the name the engine gives them.
const strong = [
  "Three of a kind",
  "Straight",
  "Flush",
  "Full house",
  "Four of a kind",
  "Straight flush",
  "Royal flush",
];

function total(cards) {
  const points = cards.reduce((n, [r]) => n + (r === "A" ? 1 : "TJQK".includes(r) ? 10 : Number(r)), 0);
  return points <= 11 && cards.some(([r]) => r === "A") ? points + 10 : points;
}

// What a finished hand looks like to the crab: who won, what to say about it,
// with which words, and whether it is worth saying.
const views = {
  draw({ piles: [you, them], score }) {
    const words = { mine: translate(them.note), yours: translate(you.note) };
    const big = [you, them].some(({ note }) => strong.includes(note));
    if (score === 0.5) return [0, "drawTie", words, true];
    if (score)
      return [-1, you.note === them.note ? "drawClose" : "drawLost", words, big || you.note === them.note];
    return [1, "drawWon", words, strong.includes(them.note)];
  },
  blackjack({ piles: [you, them], score }) {
    const words = { mine: total(them.cards), yours: total(you.cards) };
    if (words.yours > 21) return [1, "blackjackBust", words, words.yours > 23];
    if (words.mine > 21) return [-1, "blackjackDealerBust", words, words.mine > 23];
    if (words.yours === 21 && you.cards.length === 2) return [-1, "blackjackNatural", words, true];
    return [score === 0.5 ? 0 : score ? -1 : 1, "blackjackClose", words, words.mine === words.yours + 1];
  },
  cribbage({ score }) {
    const n = Math.abs(score);
    return [
      score < 0 ? 1 : score > 11 ? -1 : 0,
      score < 0 ? "cribbageBad" : "cribbageGood",
      { n },
      score < 0 || score > 15,
    ];
  },
};

export function parlor(el) {
  let crab;
  let game;
  let silent = 0; // Hands since its last remark.
  const met = new Set();
  function say(occasion, words) {
    if (crab.say(occasion, words)) silent = 0;
  }
  return {
    /** Take a seat at `id`, in the right costume, or get up from a table without one. */
    sit(id) {
      if (id === game) return;
      crab?.remove();
      game = Object.hasOwn(costumes, id) ? id : undefined;
      el.hidden = !game;
      crab = game && seat(el, costumes[game]);
      if (crab) crab.about = () => [[`${id}Poke`, {}]];
      silent = 0;
      if (!game || met.has(game)) return;
      met.add(game);
      crab.feel("happy", "bow");
      say(`${game}Hello`);
    },
    /** A new hand is on the table, and it is your move. */
    dealt() {
      crab?.wait();
    },
    /** You played it, and this is how it went. `cost` is what a better move was worth. */
    over({ deal }, cost) {
      if (!crab) return;
      crab.wake();
      play("card");
      const [won, occasion, words, notable] = views[game](deal);
      crab.feel(...(won > 0 ? ["gloating", "clack"] : won < 0 ? ["angry", "slam"] : ["suspicious", "shrug"]));
      silent++;
      if (cost) say("sheet", { n: cost });
      else if (silent > (notable ? 1 : 2)) say(occasion, words);
    },
    leave() {
      crab?.remove();
      crab = game = undefined;
    },
  };
}
