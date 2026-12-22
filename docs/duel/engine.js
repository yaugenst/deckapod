// The duel's side of the worker. One match at a time lives here, next to the
// rules that produced it. The page only ever sees the filtered view.
import { duel_library, Match } from "../engine/deckapod.js";

let match;

const limit = 2500; // A slow phone gets a weaker crab, never a frozen one.
function think(iterations) {
  const end = performance.now() + limit;
  let done = 0;
  while (done < iterations && performance.now() < end) done = match.think(Math.min(500, iterations));
}

const handlers = {
  library: () => JSON.parse(duel_library()),
  start({ setup }) {
    const next = new Match(JSON.stringify(setup));
    match?.free();
    match = next;
    return JSON.parse(match.view());
  },
  act: ({ index }) => JSON.parse(match.act(index)),
  respond({ iterations }) {
    think(iterations);
    return JSON.parse(match.respond());
  },
  hint({ iterations }) {
    think(iterations);
    return JSON.parse(match.hint());
  },
  decisions: () => [...match.decisions()],
  review: ({ step, iterations }) => JSON.parse(match.review(step, iterations)),
};

export function duel({ type, ...args }) {
  return handlers[type.slice("duel.".length)](args);
}
