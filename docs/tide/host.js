// The crab at the High Tide table. It runs the stall, plays the same cards at
// the next table and knows every guest. It speaks about what just happened.
import { seat } from "../croupier.js";
import { pick, script } from "../talk.js";
import { translate } from "../text.js";
import { big } from "./count.js";

const store = "deckapod.tide.memory";
const blank = { best: undefined, you: 0, crab: 0, top: 0, level: undefined };
/** What stays from one run to the next. */
export function memory() {
  try {
    return { ...blank, ...JSON.parse(localStorage.getItem(store)) };
  } catch {
    return { ...blank };
  }
}
export function remember(changes) {
  try {
    localStorage.setItem(store, JSON.stringify({ ...memory(), ...changes }));
  } catch {
    // Without storage every run is the first.
  }
}

const occasion = (id) => `guest${id[0].toUpperCase()}${id.slice(1)}`;

export function host(el, { lib }) {
  const crab = seat(el, { hat: "rain", cards: 3 });
  const shell = (i) => translate(lib.shells[i].name);
  const kind = (id) => translate(lib.kinds.find((k) => k.id === id).name);
  let quiet = 9; // Moves since its last remark.
  let rerolls = 0;
  let bought = 0;
  let mourned = false; // Its own run is over, and it has said so.
  let now;

  /** Heavier moments may come sooner after the last remark. */
  function remark(name, words, weight = 0.5) {
    if (quiet < (weight >= 0.8 ? 0 : weight >= 0.5 ? 2 : 4)) return false;
    if (!crab.say(name, words, { force: weight >= 0.8 })) return false;
    quiet = 0;
    return true;
  }
  // The heaviest of what happened gets its line. The others keep their silence.
  function speak(takes) {
    for (const [weight, name, words, mood, gesture] of takes.sort((a, b) => b[0] - a[0])) {
      if (!remark(name, words, weight)) continue;
      if (mood) crab.feel(mood, gesture, 3200);
      return true;
    }
    return false;
  }

  function afterHand({ move, events, before, view }) {
    const { total, kind: made } = move;
    const words = { n: big(total), kind: kind(made) };
    const share = total / before.target;
    const gains = events.filter(({ what }) => what === "gain").length;
    const glass = events.find(({ what }) => what === "shatter");
    const beaten = view.phase === "stall" || view.phase === "won";
    const takes = [];
    if (events.some(({ what }) => what === "stale"))
      takes.push([0.9, "tideStale", words, "gloating", "giggle"]);
    if (beaten && share >= 1 && before.tide > 1) takes.push([0.8, "tideOneHand", words, "shocked", "jump"]);
    else if (before.tide > 3 && total > (memory().top ?? 0))
      takes.push([0.7, "tideRecord", words, "shocked", "cover"]);
    if (beaten && before.hands === 1) takes.push([0.85, "tideClose", words, "angry", "slam"]);
    if (!beaten && share < 0.05) takes.push([0.6, "tideTiny", words, "gloating", "giggle"]);
    if (!beaten && view.hands === 1 && view.score < before.target * 0.6)
      takes.push([0.65, "tideNeed", { n: big(before.target - view.score) }, "smug", "wink"]);
    if (gains > 14) takes.push([0.6, "tideChain", { n: gains }, "suspicious", "roll"]);
    if (glass) takes.push([0.6, "tideShatter", {}, "happy", "clack"]);
    if (!takes.length)
      crab.feel(
        share > 0.45 ? "worried" : share > 0.2 ? "suspicious" : "smug",
        share > 0.45 ? "hurt" : "nod",
        1500,
      );
    return takes;
  }
  // What your shells did between the tides, and how its own run is going.
  function asides({ events, before, view, rival }) {
    const takes = [];
    const ate = events.find(({ what }) => what === "ate");
    const burst = events.find(({ what }) => what === "broke");
    // Both name a place on the shelf as it was.
    const meal = ate && before.shelf[ate.meal];
    if (meal) takes.push([0.75, "tideAte", { shell: shell(meal.shell) }, "shocked", "cover"]);
    if (burst) takes.push([0.75, "tideBurst", {}, "happy", "giggle"]);
    if (rival && !rival.beaten && !mourned && view.phase !== "tide") {
      mourned = true;
      takes.push([0.95, "tideCrabLost", { n: rival.tide + 1 }, "sad", "faint"]);
    } else if (rival?.beaten && rival.tide === before.tide && view.phase === "stall") {
      const spare = rival.hands - before.hands + 1;
      if (spare > 0 && rival.hands > 1)
        takes.push([0.5, "tideCrabAhead", { n: rival.hands }, "gloating", "bow"]);
      else if (spare < 0) takes.push([0.4, "tideYouAhead", {}, "angry", "shrug"]);
    }
    return takes;
  }
  const stall = {
    buy({ move, view }) {
      bought++;
      const takes = [];
      if (move.shell !== undefined) {
        const { id, rarity } = lib.shells[move.shell];
        const words = { shell: shell(move.shell), n: move.price };
        if (id === "hermit") takes.push([0.9, "buyHermit", {}, "shocked", "jump"]);
        else if (id === "barnacle") takes.push([0.8, "buyBarnacle", {}, "suspicious", "roll"]);
        else takes.push([rarity === "rare" ? 0.7 : 0.45, "tideBuy", words, "happy", "bow"]);
      } else if (move.star) takes.push([0.4, "tideStar", { kind: kind(move.star) }, "smug", "nod"]);
      else takes.push([0.4, "tideBottle", {}, "happy", "giggle"]);
      if (!view.pearls) takes.push([0.65, "tideBroke", {}, "gloating", "clack"]);
      return takes;
    },
    sell: ({ move, before, view }) => [
      [0.6, "tideSell", { shell: shell(move.shell), n: view.pearls - before.pearls }, "smug", "lick"],
    ],
    reroll() {
      rerolls++;
      return rerolls > 2 ? [[0.7, "tideReroll", { n: rerolls }, "suspicious", "shrug"]] : [];
    },
    leave({ before, view }) {
      const takes = [];
      const guest = lib.guests[view.guest.guest].id;
      if (view.guest.here)
        takes.push([
          0.9,
          occasion(guest),
          {},
          guest === "lobster" ? "angry" : "happy",
          guest === "lobster" ? "slam" : "bow",
        ]);
      else if (view.tide % 3 === 0)
        takes.push([0.5, "tideNight", { n: view.tide / 3 + 1 }, "suspicious", "sway"]);
      if (before.pearls > 24) takes.push([0.6, "tideRich", { n: before.pearls }, "suspicious", "lick"]);
      else if (!bought && before.offers.some(({ legal }) => legal))
        takes.push([0.55, "tideNothing", {}, "angry", "shrug"]);
      rerolls = bought = 0;
      return takes;
    },
  };

  crab.about = () => {
    const own = now?.shelf.length ? pick(now.shelf).shell : undefined;
    return [
      ...(own === undefined ? [] : [["pokeShell", { shell: shell(own) }]]),
      ["pokeRain", {}],
      ...(now?.pearls > 9 ? [["pokePurse", { n: now.pearls }]] : []),
    ];
  };

  return {
    feel: crab.feel,
    wake: crab.wake,
    wait: crab.wait,
    stay: crab.stay,
    remove: crab.remove,
    /** Sit down for a run, a new one or one that goes on. */
    open(view, { fresh, level }) {
      now = view;
      crab.base = ["calm", "smug", "smug"][level];
      crab.feel("happy", "bow");
      if (!fresh) crab.say("tideBack", { n: view.tide + 1 }, { force: true });
      else if (script.tideHello) crab.say("tideHello", {}, { force: true });
      quiet = 0;
      crab.wait();
    },
    /** Answers whether it said something. */
    react(news) {
      const { what, before, view } = news;
      now = view;
      quiet++;
      const done = view.phase === "won" || view.phase === "lost";
      if (done) return false; // It waits for the end of its own run.
      const takes = [...(what === "play" ? afterHand(news) : (stall[what]?.(news) ?? [])), ...asides(news)];
      // At the stall it is a merchant, with something to recommend.
      if (before.phase === "tide" && view.phase === "stall") {
        const rare = view.offers.find(
          ({ shell }) => shell !== undefined && lib.shells[shell].rarity !== "common",
        );
        if (rare)
          takes.push([0.42, "tideOffer", { shell: shell(rare.shell), n: rare.price }, "smug", "wink"]);
      }
      return speak(takes);
    },
    /** What a move cost next to the best one, once the analysis knows. */
    judged(cost) {
      if (cost > 0.4) remark("tideSheet", {}, 0.5);
    },
    /** The end. `ahead` is above zero if you won, and below if the crab did. */
    over(ahead, { mine, theirs, won }) {
      const words = { mine, theirs };
      if (won && ahead > 0) crab.feel("shocked", "faint", 6000);
      else if (ahead > 0) crab.feel("sad", "faint", 6000);
      else crab.feel(ahead ? "gloating" : "shocked", ahead ? "dance" : "shrug", 6000);
      crab.say(won ? "tideAll" : ahead > 0 ? "tideLost" : ahead ? "tideWon" : "tideEven", words, {
        force: true,
      });
    },
  };
}
