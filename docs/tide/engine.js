// High Tide's side of the worker. It keeps your run and the crab's, which
// starts from the same seed at a table of its own. Longer thoughts come in
// slices, so a click on a card never has to wait for one.
import { Rival, tide_library, Voyage } from "../engine/deckapod.js";

let voyage, rival;
const breathe = () => new Promise((resolve) => setTimeout(resolve));

const handlers = {
  library: () => JSON.parse(tide_library()),
  // `moves` resume a run and `chase` the crab's. `thought` is how many times the
  // crab plays each of its decisions out. At 0 it plays by instinct.
  start({ seed, moves = [], chase = [], thought }) {
    const next = [
      new Voyage(JSON.stringify({ seed, moves })),
      new Rival(JSON.stringify({ seed, moves: chase }), thought),
    ];
    voyage?.free();
    rival?.free();
    [voyage, rival] = next;
    return {
      view: JSON.parse(voyage.view()),
      story: JSON.parse(voyage.story()),
      rival: JSON.parse(rival.view()),
    };
  },
  preview: ({ cards }) => JSON.parse(voyage.preview(cards)),
  act: ({ action }) => JSON.parse(voyage.act(JSON.stringify(action))),
  // Let the crab play on until it is done with a tide, or for a while.
  async chase({ tide, within = 600 }) {
    const mine = rival;
    const end = performance.now() + within;
    while (mine === rival && mine.tide() <= tide && performance.now() < end) {
      if (!mine.step()) break;
      await breathe();
    }
    return mine === rival ? JSON.parse(mine.view()) : undefined;
  },
  // Compare the moves of a decision on the same deals, as many as fit in the time.
  async rank({ step, deals, within = 2500 }) {
    const comparison = voyage.weigh(step);
    try {
      const end = performance.now() + within;
      const slice = 4;
      for (let done = 0; done < deals && (!done || performance.now() < end); done += slice) {
        comparison.run(Math.min(slice, deals - done));
        await breathe();
      }
      return JSON.parse(comparison.view());
    } finally {
      comparison.free();
    }
  },
};

export function tide({ type, ...args }) {
  return handlers[type.slice("tide.".length)](args);
}
