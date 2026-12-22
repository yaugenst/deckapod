// Riptide's side of the worker. Like the first duel, it keeps one match, and
// the page only ever sees your view of it.
import { RiptideMatch, riptide_library } from "../engine/deckapod.js";

let match;

const limit = 2500; // A slow phone gets a weaker crab, never a frozen one.
function think(iterations) {
  const end = performance.now() + limit;
  let done = 0;
  while (done < iterations && performance.now() < end) done = match.think(Math.min(500, iterations));
}

const handlers = {
  library: () => JSON.parse(riptide_library()),
  start({ setup }) {
    const next = new RiptideMatch(JSON.stringify(setup));
    match?.free();
    match = next;
    return JSON.parse(match.view());
  },
  act: ({ index }) => JSON.parse(match.act(index)),
  // All attackers or blockers at once, as pairs of a creature and what it blocks.
  declare: ({ pairs }) => JSON.parse(match.declare(JSON.stringify(pairs))),
  respond({ iterations }) {
    think(iterations);
    return JSON.parse(match.respond());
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
};

export function riptide({ type, ...args }) {
  return handlers[type.slice("riptide.".length)](args);
}
