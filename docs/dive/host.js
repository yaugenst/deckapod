// The crab in the wreck. It wears the captain's cap, gives the creatures their
// orders and takes every one of your moves personally.
import { seat } from "../croupier.js";
import { pick, script } from "../talk.js";

const store = "deckapod.dive.memory";
const blank = { rooms: 0, won: 0, lost: 0, level: undefined };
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
    // Without storage every dive is the first.
  }
}

// "electric_eel" is met with the lines of "meetElectricEel".
const meet = (id) => `meet${id.replace(/(^|_)(\w)/g, (_, _line, letter) => letter.toUpperCase())}`;
const sum = (events, what, key, fits = () => true) =>
  events.filter((e) => e.what === what && fits(e)).reduce((n, e) => n + e[key], 0);

export function host(el, { lib }) {
  const crab = seat(el, { hat: "captain", cards: 0 });
  let quiet = 9; // Moves since its last remark.
  let spent = 0; // Cards you played this turn.
  let unhurt = true; // In this fight, so far.
  let bought = 0;
  let now;
  const met = new Set();
  const nameOf = (foe) => lib.foes[foe.def].name;
  const itself = (foe) => lib.foes[foe.def].id === "crab";

  /** Heavier moments may come sooner after the last remark. */
  function remark(name, words, weight = 0.5) {
    if (quiet < (weight >= 0.8 ? 0 : weight >= 0.5 ? 3 : 6)) return false;
    if (!crab.say(name, words, { force: weight >= 0.8 })) return false;
    quiet = 0;
    return true;
  }
  // The heaviest of what happened gets its line. The others keep their silence.
  function speak(takes) {
    for (const [weight, name, words, mood, gesture] of takes.sort((a, b) => b[0] - a[0])) {
      if (!remark(name, words, weight)) continue;
      if (mood) crab.feel(mood, gesture, 3000);
      return true;
    }
    return false;
  }

  // You walked into a room.
  function arrive({ events, view }) {
    const takes = [];
    unhurt = true;
    spent = bought = 0;
    const down = events.find((e) => e.what === "down");
    if (down) takes.push([0.95, down.depth === 1 ? "diveCabins" : "diveHold", {}, "smug", "bow"]);
    if (view.fight) {
      const { foes, rank } = view.fight;
      if (foes.some(itself)) return [[1, "diveMe", {}, "angry", "slam"]];
      const stranger = foes.map((f) => lib.foes[f.def].id).find((id) => script[meet(id)] && !met.has(id));
      if (stranger) {
        met.add(stranger);
        takes.push([rank === "guardian" ? 1 : 0.6, meet(stranger), {}, "happy", "bow"]);
      }
      if (rank === "brute") takes.push([0.55, "diveBrute", { foe: nameOf(foes[0]) }, "gloating", "clack"]);
      else if (foes.length > 2) takes.push([0.4, "diveCrowd", { n: foes.length }, "smug", "wink"]);
      else takes.push([0.3, "diveFight", { foe: nameOf(foes[0]) }, "suspicious", "nod"]);
    }
    if (view.phase === "trader")
      takes.push(
        view.pearls < 40
          ? [0.6, "divePoor", { n: view.pearls }, "suspicious", "shrug"]
          : [0.5, "diveShop", { n: view.pearls }, "happy", "lick"],
      );
    if (view.phase === "pocket") takes.push([0.45, "divePocket", {}, "calm", "sway"]);
    return takes;
  }

  // You played a card.
  function played({ move, events, before, view }) {
    const takes = [];
    spent++;
    const name = lib.cards[move.card.def].name;
    const hits = events.filter((e) => e.what === "hit" && e.on);
    const own = before.fight.foes.find(itself);
    const dealt = sum(hits, "hit", "lost");
    const ouch = own ? sum(hits, "hit", "lost", (e) => e.on === own.id) : 0;
    const fallen = events.filter((e) => e.what === "fall");
    if (ouch) {
      const left = view.fight?.foes.find((f) => f.id === own.id)?.health ?? 0;
      const share = left / own.limit;
      const was = own.health / own.limit;
      if (was > 0.5 && share <= 0.5) takes.push([0.95, "diveHalf", {}, "shocked", "jump"]);
      else if (was > 0.2 && share <= 0.2 && left > 0) takes.push([0.95, "diveLast", {}, "worried", "cover"]);
      else if (ouch >= 25) takes.push([0.8, "diveOuch", { n: ouch, card: name }, "angry", "slam"]);
      crab.feel(ouch >= 12 ? "shocked" : "angry", "hurt", 900);
    }
    if (fallen.length > 1)
      takes.push([0.75, "diveSwarm", { n: fallen.length, card: name }, "shocked", "cover"]);
    else if (dealt >= 30) takes.push([0.7, "diveHuge", { n: dealt, card: name }, "shocked", "jump"]);
    else if (fallen.length) {
      const foe = before.fight.foes.find((f) => f.id === fallen[0].on);
      if (foe && !itself(foe)) takes.push([0.4, "diveKill", { foe: nameOf(foe) }, "angry", "shrug"]);
    }
    if (spent === 8) takes.push([0.65, "diveMany", { n: spent }, "suspicious", "roll"]);
    if (!takes.length && dealt) crab.feel("suspicious", dealt > 14 ? "hurt" : undefined, 1000);
    return takes;
  }

  // Your turn is over, and the creatures have done what they were told.
  function suffered({ events, before, view }) {
    const takes = [];
    const { fight, you } = before;
    const lost = sum(events, "hit", "lost", (e) => !e.on);
    const kept = sum(events, "hit", "kept", (e) => !e.on);
    if (lost) unhurt = false;
    const idle = fight.air >= 2 && fight.hand.some((c) => c.playable && c.cost <= fight.air);
    if (view.phase === "lost") return takes;
    if (events.some((e) => e.what === "rescue")) takes.push([1, "diveRescue", {}, "angry", "slam"]);
    if (events.some((e) => e.what === "pressure"))
      takes.push([0.6, "divePressure", {}, "gloating", "giggle"]);
    if (lost >= Math.max(12, you.limit * 0.2))
      takes.push([0.75, "diveHurt", { n: lost }, "gloating", "dance"]);
    else if (idle && lost) takes.push([0.6, "diveLeft", { n: fight.air }, "suspicious", "shrug"]);
    else if (!lost && kept >= 12) takes.push([0.55, "diveBlocked", { n: kept }, "angry", "slam"]);
    else if (lost) crab.feel("happy", "clack", 1500);
    spent = 0;
    return takes;
  }

  // What the rooms without a fight are for.
  function traded({ action, move, events, before }) {
    const card = move.card && lib.cards[move.card.def];
    const thing = card?.name ?? lib.finds[move.find]?.name;
    if (before.phase === "loot")
      return action === "skip"
        ? [[0.45, "diveSkip", {}, "suspicious", "shrug"]]
        : [[card.rarity === "rare" ? 0.6 : 0.35, "diveTake", { card: thing }, "suspicious", "roll"]];
    if (before.phase === "grand") return [[0.6, "diveGrand", { find: thing }, "sad", "bow"]];
    if (move.done === "sharpen") return [[0.45, "diveSharpen", { card: thing }, "worried", "nod"]];
    if (move.done === "drop") return [[0.5, "diveDrop", { card: thing }, "sad", "shrug"]];
    if (move.done === "twin") return [[0.5, "diveTwin", { card: thing }, "suspicious", "roll"]];
    if (action === "rest") {
      const full = before.you.health > before.you.limit * 0.85;
      return [[full ? 0.6 : 0.4, full ? "diveNap" : "diveRest", {}, "sleepy", "sway"]];
    }
    if (move.price !== undefined) {
      bought++;
      return [[0.45, "diveBuy", { thing, n: move.price }, "happy", "bow"]];
    }
    if (action === "leave" && before.phase === "trader" && !bought)
      return [[0.6, "diveNothing", {}, "angry", "slam"]];
    if (move.offer !== undefined) {
      const deal = lib.deals[move.deal];
      const quit = move.offer === deal.offers.length - 1 && !events.some((e) => e.what !== "enter");
      return [quit ? [0.5, "diveNoDeal", {}, "sad", "shrug"] : [0.6, "diveDeal", {}, "gloating", "clack"]];
    }
    return [];
  }

  crab.about = () => {
    const foe = now?.fight?.foes.find((f) => !itself(f));
    return [
      ["pokeCaptain", {}],
      ...(foe ? [["pokeOrders", { foe: nameOf(foe) }]] : []),
      ...(now && now.deck.length > 16 ? [["pokeDeck", { n: now.deck.length }]] : []),
      ...(now && now.you.health < now.you.limit * 0.4 ? [["pokeLow", { n: now.you.health }]] : []),
    ];
  };

  return {
    feel: crab.feel,
    wake: crab.wake,
    wait: crab.wait,
    stay: crab.stay,
    remove: crab.remove,
    /** Go down together, on a new run or one that goes on. */
    open(view, { fresh, level }) {
      now = view;
      crab.base = ["calm", "smug", "smug"][level];
      crab.feel("happy", "bow");
      crab.say(fresh ? "diveHello" : "diveBack", { n: view.rooms }, { force: true });
      quiet = 0;
    },
    /** What it has just told its creatures to do. */
    planned(view) {
      now = view;
      if (view.phase !== "turn") return;
      quiet++;
      const { fight, you } = view;
      const hits = fight.foes.filter((f) => f.intent?.hit).map((f) => [f, f.intent.hit[0] * f.intent.hit[1]]);
      const [foe, n] = hits.sort((a, b) => b[1] - a[1])[0] ?? [];
      const takes = [];
      if (fight.threat >= you.health)
        takes.push([0.8, "diveDeadly", { n: fight.threat }, "gloating", "dance"]);
      else if (n >= 16)
        takes.push(
          itself(foe)
            ? [0.5, "diveMyTurn", { n }, "angry", "clack"]
            : [0.5, "diveOrder", { foe: nameOf(foe), n }, "smug", "wink"],
        );
      else if (!hits.length) takes.push([0.4, "divePause", {}, "suspicious", "nod"]);
      if (fight.turn === 11) takes.push([0.6, "diveLong", { n: fight.turn }, "sleepy", "sway"]);
      speak(takes);
    },
    /** Answers whether it said something. */
    react(news) {
      const { action, before, view, events } = news;
      now = view;
      quiet++;
      const takes = [];
      if (action.go !== undefined) takes.push(...arrive(news));
      else if (action.play) takes.push(...played(news));
      else if (action === "end") takes.push(...suffered(news));
      else if (!before.fight) takes.push(...traded(news));
      const find = events.find((e) => e.what === "find");
      if (find && !news.move.price)
        takes.push([0.5, "diveFind", { find: lib.finds[find.find].name }, "suspicious", "lick"]);
      const won = events.some((e) => e.what === "won");
      if (won) {
        const { health, limit } = view.you;
        if (events.some((e) => e.what === "won" && e.rank === "guardian"))
          takes.push([0.95, before.depth ? "diveOctopusGone" : "diveLobsterGone", {}, "shocked", "faint"]);
        else if (health <= limit * 0.2) takes.push([0.7, "diveBarely", { n: health }, "gloating", "giggle"]);
        else if (unhurt) takes.push([0.6, "diveClean", {}, "angry", "slam"]);
      }
      return speak(takes);
    },
    /** What a move cost next to the best one, once the analysis knows. */
    judged(cost, _best, view) {
      if (view.fight && cost > 9) remark("diveSheet", { n: Math.round(cost) }, 0.5);
    },
    over(won, view) {
      const early = view.depth === 0;
      crab.feel(won ? "shocked" : "gloating", won ? "faint" : "dance", 8000);
      crab.say(won ? "diveBeaten" : early ? "diveEarly" : "diveWon", { n: view.rooms }, { force: true });
    },
    /** Something for it to chew on while nothing happens. */
    muse: () => crab.feel("suspicious", pick(["roll", "clack", "lick"])),
  };
}
