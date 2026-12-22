// Deep Dive's side of the worker. It keeps your run and thinks for the crab,
// which picks the next move of every creature.
import { Descent, dive_library } from "../engine/deckapod.js";

let run;
const breathe = () => new Promise((resolve) => setTimeout(resolve));
const saved = () => ({ moves: JSON.parse(run.moves()) });

const handlers = {
  library: () => JSON.parse(dive_library()),
  // `moves` resume a run. The crab's plans are among them.
  start({ seed, moves = [] }) {
    const next = new Descent(JSON.stringify({ seed, moves }));
    run?.free();
    run = next;
    return { view: JSON.parse(run.view()), story: JSON.parse(run.story()) };
  },
  // `card` is a place in your hand and `at` one in the crowd, or 255 for nobody.
  forecast: ({ card, at }) => JSON.parse(run.forecast(card, at)),
  act: ({ action }) => ({ ...JSON.parse(run.act(JSON.stringify(action))), ...saved() }),
  // At 0 iterations the creatures do as they like.
  plan: ({ iterations }) => ({ ...JSON.parse(run.plan(iterations)), ...saved() }),
  // Compare the moves of a decision on the same luck, as often as fits in the time.
  async rank({ step, deals, within = 900 }) {
    const comparison = run.weigh(step);
    try {
      const end = performance.now() + within;
      const slice = 20;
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

export function dive({ type, ...args }) {
  return handlers[type.slice("dive.".length)](args);
}
