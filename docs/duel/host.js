// The crab as an opponent: what it feels about each move, and what it says.
// It reacts only to what both players can see, so it gives nothing away. The
// one exception is on purpose: now and then its face shows how it rates its
// own hand, for a player who looks closely.
import { play, speak } from "../sound.js";
import { lines } from "./voice.js";

const YOU = 0;
const store = "deckapod.duel.score";
const pick = (list) => list[Math.floor(Math.random() * list.length)];

export function tally() {
  try {
    return { you: 0, crab: 0, last: "", ...JSON.parse(localStorage.getItem(store)) };
  } catch {
    return { you: 0, crab: 0, last: "" };
  }
}
function count(winner) {
  const score = tally();
  if (winner) score[winner]++;
  score.last = winner;
  try {
    localStorage.setItem(store, JSON.stringify(score));
  } catch {
    // Without storage the crab forgets, which is the kinder crab anyway.
  }
}

// What a step did, from your seat.
function facts({ seat, action, events, view }, before, card) {
  const sum = (event, id) => events.reduce((n, e) => n + (e.event === event && e.to === id ? e.n : 0), 0);
  const fell = events.filter((e) => e.event === "death");
  const mine = new Set(before.you.board.map((u) => u.id));
  const played = action?.type === "play" ? card(action.card) : undefined;
  return {
    yours: seat === YOU,
    type: action?.type,
    played,
    big: played?.kind === "unit" && played.cost >= 7,
    spell: played && played.kind !== "unit",
    onCrab: sum("damage", "h1"),
    onYou: sum("damage", "h0"),
    healed: sum("heal", "h0"),
    itsDead: fell.filter((e) => !mine.has(e.unit)).length,
    yourDead: fell.filter((e) => mine.has(e.unit)).length,
    burnt: events.some((e) => e.event === "burn" && e.seat === YOU),
    swing: (view.odds ?? 0.5) - (before.odds ?? 0.5),
    low: before.crab.health > 8 && view.crab.health <= 8 && view.crab.health > 0,
    youLow: before.you.health > 8 && view.you.health <= 8 && view.you.health > 0,
    idleMana: action?.type === "end" && before.you.mana >= 3 && before.actions.length > 1,
  };
}

// The first occasion that fits wins. Each has a face, a gesture, and how often
// it is worth a remark.
const OCCASIONS = [
  ["sweating", (f) => f.low, "worried", "hurt", 1],
  ["circling", (f) => f.youLow, "gloating", "clack", 1],
  ["ouch", (f) => f.onCrab >= 6, "angry", "hurt", 0.9],
  ["cleared", (f) => f.itsDead + f.yourDead >= 4, "shocked", undefined, 0.9],
  ["smack", (f) => f.onYou >= 6, "gloating", "clack", 0.8],
  ["impressed", (f) => f.yours && f.swing > 0.15, "suspicious", "nod", 0.8],
  ["amused", (f) => f.yours && f.swing < -0.12 && f.type !== "end", "happy", "clack", 0.7],
  ["behold", (f) => !f.yours && f.big, "gloating", "slam", 0.9],
  ["gulp", (f) => f.yours && f.big, "shocked", undefined, 0.8],
  ["overfull", (f) => f.burnt, "happy", "clack", 0.9],
  ["wasteful", (f) => f.yours && f.idleMana, "suspicious", undefined, 0.45],
  ["grieving", (f) => f.yours && f.itsDead > 0, "angry", "slam", 0.4],
  ["snip", (f) => !f.yours && f.yourDead > 0, "smug", "clack", 0.4],
  ["healing", (f) => f.yours && f.healed >= 4, "suspicious", "roll", 0.5],
  ["tickle", (f) => f.onCrab > 0, "suspicious", "hurt", 0.35],
  ["spell", (f) => !f.yours && f.spell, "happy", undefined, 0.3],
];

export function host(rig, bubble, { card }) {
  let base = "smug";
  let timer, hush, bored;
  let spokeAt = 0;
  let pokes = 0;
  let yawns = 0;
  const used = {};

  // Go through all lines of an occasion before one comes back.
  function line(occasion) {
    used[occasion] ??= [];
    const all = lines[occasion];
    let left = all.filter((l) => !used[occasion].includes(l));
    if (!left.length) {
      used[occasion] = [];
      left = all;
    }
    const next = pick(left);
    used[occasion].push(next);
    return next;
  }
  function say(occasion, { force = false } = {}) {
    const now = performance.now();
    if (!force && now - spokeAt < 3200) return;
    spokeAt = now;
    const words = occasion === "poke" ? lines.poke[Math.min(pokes++, lines.poke.length - 1)] : line(occasion);
    clearTimeout(hush);
    bubble.textContent = words;
    bubble.classList.remove("up");
    void bubble.offsetWidth; // Restart the bubble's entrance.
    bubble.classList.add("up");
    rig.talk(Math.min(1300, 200 + words.length * 24));
    speak(words, 0.95);
    hush = setTimeout(() => bubble.classList.remove("up"), 2300 + words.length * 42);
  }
  function feel(mood, gesture, ms = 2200) {
    clearTimeout(timer);
    rig.mood(mood);
    if (gesture) rig.gesture(gesture);
    timer = setTimeout(() => rig.mood(base), ms);
  }
  // How it looks when nothing special happens.
  function settle({ odds = 0.5 }, confidence) {
    base = odds > 0.8 ? "worried" : odds > 0.62 ? "suspicious" : odds < 0.25 ? "gloating" : odds < 0.42 ? "smug" : "calm";
    // The tell: a cheerful crab on a losing board is holding something.
    if (confidence !== undefined && confidence - (1 - odds) > 0.2 && Math.random() < 0.4) base = "smug";
  }
  function rest() {
    clearInterval(bored);
    yawns = 0;
  }

  return {
    say,
    feel,
    greet() {
      const { last } = tally();
      base = "smug";
      feel("happy", "wink", 1800);
      say(last === "you" ? "beaten" : last === "crab" ? "winner" : "greet", { force: true });
    },
    react(step, before) {
      rest();
      const f = facts(step, before, card);
      settle(step.view, step.confidence);
      const found = OCCASIONS.find(([, fits]) => fits(f));
      if (!found) return clearTimeout(timer), rig.mood(base);
      const [occasion, , mood, gesture, chance] = found;
      feel(mood, gesture);
      if (Math.random() < chance) say(occasion);
    },
    think() {
      clearTimeout(timer);
      rig.mood("thinking");
      if (Math.random() < 0.12) say("scheming");
    },
    /** Your turn. A crab left waiting gets bored, then sleepy. */
    wait() {
      rest();
      clearTimeout(timer);
      rig.mood(base);
      bored = setInterval(() => {
        yawns++;
        if (yawns > 4) return feel("sleepy", undefined, 26000), yawns === 5 && say("asleep");
        feel("suspicious", pick(["clack", "roll", "shrug"]));
        play("clack");
        if (yawns % 2) say("waiting");
      }, 24000);
    },
    poke() {
      feel(pokes > 3 ? "angry" : "shocked", pokes > 3 ? "slam" : "jump", 1300);
      play("poke");
      say("poke", { force: true });
    },
    /** You are aiming something at its face. */
    cower(on) {
      if (on && rig.feeling !== "worried") {
        feel("worried", undefined, 60000);
        if (Math.random() < 0.25) say("aimed");
      } else if (!on && rig.feeling === "worried") rig.mood(base);
    },
    finish(winner) {
      rest();
      clearTimeout(timer);
      count(winner);
      if (winner === "you") {
        rig.hold(0);
        rig.mood("sad");
        rig.gesture("hurt");
      } else {
        rig.mood(winner ? "happy" : "shocked");
        if (winner) rig.gesture("dance");
      }
      base = rig.feeling;
      setTimeout(() => say(winner === "you" ? "lost" : winner ? "won" : "even", { force: true }), 700);
    },
    leave() {
      rest();
      clearTimeout(timer);
      clearTimeout(hush);
    },
  };
}
