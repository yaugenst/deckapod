// The duel's side of the worker. One match at a time lives here, next to the
// rules that produced it. The page only ever sees the filtered view.
import { Cards, duel_library, Match } from "../engine/deckapod.js";

let match;
let real; // The player's own card file, once they have chosen one.

const limit = 2500; // A slow phone gets a weaker crab, never a frozen one.
function think(iterations) {
  const end = performance.now() + limit;
  let done = 0;
  while (done < iterations && performance.now() < end) done = match.think(Math.min(500, iterations));
}

const handlers = {
  library: () => JSON.parse(duel_library()),
  // Read a HearthstoneJSON card file. Answers like `library`, and each of the
  // file's cards also says how much of its text the duel plays.
  async cards({ file }) {
    const next = new Cards(await file.text());
    real?.free();
    real = next;
    return JSON.parse(real.library());
  },
  start({ setup, cards }) {
    if (cards && !real) throw Error("Choose a card file first.");
    const text = JSON.stringify(setup);
    const next = cards ? real.play(text) : new Match(text);
    match?.free();
    match = next;
    return JSON.parse(match.view());
  },
  act: ({ index }) => JSON.parse(match.act(index)),
  // `lean` gives the crab a preference among moves that are about as good:
  // { slack, face, trade, show, guard, grudge }.
  respond({ iterations, lean }) {
    think(iterations);
    return JSON.parse(match.respond(lean ? JSON.stringify(lean) : ""));
  },
  // The crab draws a card it has no right to. Until its next move, `caught` puts
  // it back and answers with the view.
  cheat: () => JSON.parse(match.cheat()),
  caught: () => JSON.parse(match.caught()),
  // Moments of your last turn that take some thought to notice.
  recap({ within = 300 }) {
    const recap = match.recap();
    try {
      const start = performance.now();
      const until = (part) => {
        do recap.run(25);
        while (performance.now() - start < within * part);
      };
      until(0.5);
      recap.focus();
      until(1);
      return JSON.parse(recap.moments());
    } finally {
      recap.free();
    }
  },
  hint({ iterations }) {
    think(iterations);
    return JSON.parse(match.hint());
  },
  // Every move gets the same number of iterations, however many fit in the time.
  rank({ step, iterations, within = limit }) {
    const ranking = match.rank(step);
    try {
      const end = performance.now() + within;
      const slice = 50;
      for (let done = 0; done < iterations && (!done || performance.now() < end); done += slice)
        ranking.run(Math.min(slice, iterations - done));
      return JSON.parse(ranking.view());
    } finally {
      ranking.free();
    }
  },
  decisions: () => [...match.decisions()],
  review: ({ step, iterations }) => JSON.parse(match.review(step, iterations)),
};

export function duel({ type, ...args }) {
  return handlers[type.slice("duel.".length)](args);
}
