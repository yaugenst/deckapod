// The crab as an opponent: how it takes each move, what it remembers and when
// it speaks. It reacts only to what both players can see, so it gives nothing
// away. The one exception is on purpose: now and then its face shows how it
// rates its own hand, for a player who looks closely.
import { play, speak } from "../sound.js";
import { language, translate } from "../text.js";

// One script per language. Without its own, the crab speaks English.
const voices = { en: () => import("./voice/en.js"), de: () => import("./voice/de.js") };
const { names, lines: script } = await (voices[language] ?? voices.en)();

const YOU = 0;
const store = "deckapod.duel.memory";
const pick = (list) => list[Math.floor(Math.random() * list.length)];

// What it remembers from one match to the next.
const blank = { you: 0, crab: 0, last: "", streak: 0, tab: 0, killer: undefined, lost: [] };
export function memory() {
  try {
    return { ...blank, ...JSON.parse(localStorage.getItem(store)) };
  } catch {
    return { ...blank };
  }
}
function remember(changes) {
  try {
    localStorage.setItem(store, JSON.stringify({ ...memory(), ...changes }));
  } catch {
    // Without storage the crab forgets, which makes it a happier crab.
  }
}

/**
 * `rig` is the drawing, `bubble` shows the words, `tricks` are things only the
 * table can do for it: `drop()` lets a card fall out of its shell.
 */
export function host(rig, bubble, { card, decks, tricks }) {
  let base = "smug";
  let calmDown, hush, bored;
  let spoke = Number.NEGATIVE_INFINITY;
  let last = {}; // When each occasion last came up.
  let staff = new Map(); // Its creatures by id: { name, since }.
  let grudges = new Map(); // Your creatures that killed one of them.
  let mourned = [];
  let best = 0.5; // The highest and lowest of your chances so far.
  let worst = 0.5;
  let pokes = 0;
  let yawns = 0;
  let asks = 0;
  let peeking = false;
  let turnAt = 0;
  let threat; // Your last card or creature that did it real harm.
  const used = {};

  // Fill in a line, or refuse it while one of its words is missing.
  function fill(line, words) {
    let whole = true;
    const text = line.replace(/\{(\w+)\}/g, (_, key) => {
      whole &&= words[key] !== undefined;
      return words[key];
    });
    return whole ? text : undefined;
  }
  // Go through every line of an occasion before one comes back.
  function choose(occasion, words) {
    used[occasion] ??= new Set();
    const fits = script[occasion].filter((line) => fill(line, words));
    let left = fits.filter((line) => !used[occasion].has(line));
    if (!left.length) {
      used[occasion].clear();
      left = fits;
    }
    const next = pick(left);
    used[occasion].add(next);
    return fill(next, words);
  }
  function say(occasion, words = {}, { force = false, line } = {}) {
    const now = performance.now();
    if (!force && now - spoke < 3600) return false;
    const text = line ?? choose(occasion, { killer: threat, ...words });
    spoke = now;
    last[occasion] = now;
    clearTimeout(hush);
    bubble.textContent = text;
    bubble.classList.remove("up");
    void bubble.offsetWidth; // Restart the bubble's entrance.
    bubble.classList.add("up");
    const loud = text === text.toUpperCase();
    rig.talk(Math.min(1500, 200 + text.length * 22));
    speak(text, loud ? 1.35 : 0.95);
    hush = setTimeout(() => bubble.classList.remove("up"), 2400 + text.length * 52);
    return true;
  }
  function feel(mood, gesture, ms = 2400) {
    clearTimeout(calmDown);
    rig.mood(mood);
    if (gesture) rig.gesture(gesture);
    calmDown = setTimeout(() => rig.mood(base), ms);
  }
  // How it looks when nothing special happens.
  function settle({ odds = 0.5, crab }, confidence) {
    base =
      odds > 0.8 || crab.health <= 6
        ? "worried"
        : odds > 0.62
          ? "suspicious"
          : odds < 0.22
            ? "gloating"
            : odds < 0.45
              ? "smug"
              : "calm";
    // The tell: a cheerful crab on a losing board is holding something.
    if (confidence !== undefined && confidence - (1 - odds) > 0.2 && Math.random() < 0.4) base = "smug";
  }
  function wake() {
    clearInterval(bored);
    const slept = yawns > 5;
    yawns = 0;
    peeking = false;
    rig.watch();
    if (slept) {
      feel("shocked", "jump");
      say("woken", {}, { force: true });
    }
    return slept;
  }

  // Everyone it plays gets a name, and nobody shares one with the recently dead.
  function hire(id, turn) {
    const taken = new Set([...memory().lost, ...mourned, ...[...staff.values()].map((s) => s.name)]);
    const free = names.filter((name) => !taken.has(name));
    staff.set(id, { name: pick(free.length ? free : names), since: turn });
    return staff.get(id).name;
  }

  // What a move did, from the crab's side of the table.
  function facts({ seat, action, events, view }, before) {
    const sum = (event, id) => events.reduce((n, e) => n + (e.event === event && e.to === id ? e.n : 0), 0);
    const yours = new Map(before.you.board.map((u) => [u.id, u]));
    const deaths = events.filter((e) => e.event === "death");
    const fallen = deaths.filter((e) => !yours.has(e.unit));
    const played = action?.type === "play" && action.card !== null ? card(action.card) : undefined;
    const attacker = action?.type === "attack" ? action.from : undefined;
    return {
      mine: seat !== YOU,
      type: action?.type,
      played,
      attacker,
      deaths,
      fallen,
      kills: deaths.filter((e) => yours.has(e.unit)),
      hired: events.filter((e) => e.event === "summon" && e.seat !== YOU),
      onCrab: sum("damage", "h1"),
      onYou: sum("damage", "h0"),
      healed: sum("heal", "h0"),
      burnt: events.some((e) => e.event === "burn" && e.seat === YOU),
      swing: (view.odds ?? 0.5) - (before.odds ?? 0.5),
      low: before.crab.health > 8 && view.crab.health <= 8 && view.crab.health > 0,
      youLow: before.you.health > 8 && view.you.health <= 8 && view.you.health > 0,
      wasted: action?.type === "end" && before.you.mana >= 3 && before.actions.length > 1,
    };
  }

  // Update what it knows, then answer with the first occasion that fits:
  // [occasion, words, mood, gesture, chance to speak].
  function judge(f, step) {
    const { turn, odds = 0.5 } = step.view;
    const named = f.played ?? (f.attacker && f.attacker.card !== null ? card(f.attacker.card) : undefined);
    const source = named && translate(named.name);
    if (!f.mine && source && (f.fallen.length || f.onCrab >= 4)) threat = source;
    const gone = f.fallen.map((e) => staff.get(e.unit)?.name).filter(Boolean);
    for (const e of f.fallen) staff.delete(e.unit);
    mourned.push(...gone);
    const victim = gone.at(-1);
    if (victim && !f.mine && f.attacker) grudges.set(f.attacker.id, { unit: victim, killer: source });
    const avenged = f.kills.map((e) => grudges.get(e.unit)).find(Boolean);
    const hero = f.attacker && staff.get(f.attacker.id)?.name;
    const comeback = best > 0.75 && odds < 0.4;
    const collapse = worst < 0.25 && odds > 0.6;
    if (comeback) best = odds;
    if (collapse) worst = odds;
    best = Math.max(best, odds);
    worst = Math.min(worst, odds);

    if (f.low) return ["sweating", {}, "worried", "hurt", 1];
    if (f.youLow) return ["circling", {}, "gloating", "clack", 1];
    if (comeback) return ["comeback", {}, "gloating", "dance", 1];
    if (collapse) return ["collapse", {}, "shocked", "cover", 1];
    if (f.onCrab >= 6) return ["ouch", {}, "angry", "hurt", 0.95];
    if (gone.length > 2) return ["mournMany", { n: mourned.length }, "sad", "cover", 1];
    if (avenged && f.mine) return ["avenged", avenged, "angry", "slam", 1];
    if (f.deaths.length >= 4) return ["cleared", {}, "shocked", undefined, 0.9];
    if (f.onYou >= 6) return ["smack", {}, "gloating", "clack", 0.85];
    if (victim && !f.mine)
      return [
        "mourn",
        { unit: victim },
        pick(["sad", "angry", "shocked"]),
        pick(["cover", "slam", "hurt"]),
        0.8,
      ];
    if (!f.mine && f.swing > 0.15) return ["impressed", {}, "suspicious", "nod", 0.85];
    if (f.played && !f.mine && f.played.tribe === "crab" && !last.traitor)
      return ["traitor", { killer: source }, "shocked", "slam", 1];
    if (!f.mine && f.played?.kind === "unit" && f.played.cost >= 7)
      return ["gulp", { killer: source }, "shocked", undefined, 0.95];
    if (f.mine && f.hired.length) {
      for (const e of f.hired) if (!staff.has(e.unit)) hire(e.unit, turn);
      const { name } = staff.get(f.hired[0].unit);
      const big = f.played?.kind === "unit" && f.played.cost >= 7;
      return [
        big ? "boast" : "meet",
        { unit: name },
        big ? "gloating" : "happy",
        big ? "slam" : "nod",
        big ? 1 : 0.6,
      ];
    }
    if (hero && f.kills.length) return ["proud", { unit: hero }, "happy", "clack", 0.8];
    if (f.burnt) return ["overfull", {}, "happy", "clack", 0.9];
    if (!f.mine && f.healed >= 4) return ["healing", {}, "suspicious", "roll", 0.6];
    if (!f.mine && f.wasted) return ["wasteful", {}, "suspicious", undefined, 0.6];
    if (!f.mine && f.type === "end" && performance.now() - turnAt < 4000 && turn > 4)
      return ["hasty", {}, "suspicious", "shrug", 0.35];
    if (f.onCrab > 0) return ["tickle", {}, "suspicious", "hurt", 0.4];
    if (f.mine && f.played && f.played.kind !== "unit") return ["spell", {}, "happy", undefined, 0.45];
    const old = [...staff.values()].find((s) => turn - s.since > 6);
    if (f.mine && f.type === "end" && old && !last.veteran)
      return ["veteran", { unit: old.name }, "happy", "nod", 0.6];
    return undefined;
  }

  // Things it does while you think, in this order.
  const pastimes = [
    () => {
      feel("suspicious", "clack");
      play("clack");
    },
    () => {
      peeking = true;
      feel("watching", "peek", 3600);
      setTimeout(() => {
        if (peeking) say("peeking");
        peeking = false;
      }, 2600);
    },
    () => say("waiting") && feel("suspicious", pick(["roll", "shrug"])),
    () => say("whistling") && feel("calm", "sway", 3000),
    () => say("waiting") && feel("sleepy", undefined, 60000),
    () => say("asleep") && feel("sleepy", undefined, 10 ** 8),
  ];

  return {
    /** The name it gave one of its creatures. */
    nameOf: (id) => staff.get(id)?.name,
    mourned: () => mourned,
    say,
    feel,
    /** A match begins, or goes on after a visit elsewhere. */
    open(view, resumed) {
      staff = new Map();
      grudges = new Map();
      mourned = [];
      last = {};
      best = worst = 0.5;
      asks = 0;
      threat = undefined;
      base = "smug";
      for (const u of view.crab.board) hire(u.id, view.turn);
      if (resumed) return feel("happy", "nod");
      const { last: result, streak, tab, killer, you, crab, lost } = memory();
      const words = { killer, tab, best: streak * 2 + 1, dead: pick(lost) };
      const yours = decks[view.you.deck].id;
      const about = `your${yours[0].toUpperCase()}${yours.slice(1)}`;
      let occasion = "greet";
      if (!you && !crab) occasion = "hello";
      else if (result === "you") occasion = streak > 1 ? "beatenAgain" : "beaten";
      else if (result === "crab" && Math.random() < 0.7) occasion = "winner";
      feel(result === "you" ? "suspicious" : "happy", result === "you" ? "slam" : "bow", 2600);
      say(occasion, words, { force: true });
      // A word about your deck, once you have had time to read the first one.
      const mirror = view.you.deck === view.crab.deck;
      setTimeout(() => {
        if (view.phase === "opening" && staff.size === 0 && (mirror || script[about]) && Math.random() < 0.75)
          say(mirror ? "mirror" : about);
      }, 6500);
    },
    begin: (first) => say(first ? "second" : "first"),
    react(step, before) {
      const slept = wake();
      settle(step.view, step.confidence);
      const found = judge(facts(step, before), step);
      if (slept) return;
      if (!found) {
        clearTimeout(calmDown);
        rig.mood(base);
        return;
      }
      const [occasion, words, mood, gesture, chance] = found;
      feel(mood, gesture);
      if (Math.random() < chance) say(occasion, words);
    },
    think() {
      clearTimeout(calmDown);
      rig.mood("thinking");
      if (Math.random() < 0.16) say("scheming");
    },
    /** Your turn. A crab left waiting gets bored, then nosy, then sleepy. */
    wait(fresh) {
      if (fresh) turnAt = performance.now();
      clearInterval(bored);
      clearTimeout(calmDown);
      calmDown = setTimeout(() => rig.mood(base), 1500);
      bored = setInterval(() => {
        if (!document.hidden) pastimes[yawns++]?.();
      }, 16000);
    },
    poke() {
      play("poke");
      if (peeking) {
        peeking = false;
        rig.watch();
        feel("shocked", "jump");
        return say("caught", {}, { force: true });
      }
      if (wake()) return;
      const n = Math.min(pokes++, script.poke.length - 1);
      if (n === 3) tricks.drop();
      feel(
        n === 6 ? "shocked" : n > 3 ? "angry" : "suspicious",
        n === 6 ? "jump" : n > 3 ? "slam" : "nod",
        1700,
      );
      say("poke", {}, { force: true, line: script.poke[n] });
    },
    /** You are aiming something at its face, or stopped doing so. */
    cower(on) {
      if (on === (rig.feeling === "worried" && base !== "worried")) return;
      if (on) {
        feel("worried", "cover", 60000);
        if (Math.random() < 0.3) say("aimed");
      } else {
        rig.mood(base);
        if (last.aimed && Math.random() < 0.3) say("spared");
      }
    },
    /** You looked at the analysis before moving. */
    asked() {
      if (asks++ > 1) return;
      feel("suspicious", "roll");
      say("asked");
    },
    /** The analysis has judged your move. `cost` is in points out of 100. */
    judged(cost, lead) {
      if (cost >= 12) {
        feel("happy", "clack");
        say("sheetBad", { n: Math.round(cost) });
      } else if (!cost && lead >= 10 && Math.random() < 0.4) {
        feel("suspicious", "roll");
        say("sheetGood");
      }
    },
    finish(winner) {
      clearInterval(bored);
      clearTimeout(calmDown);
      const past = memory();
      const tab = past.tab + (winner === "crab" ? 5 : 0);
      remember({
        you: past.you + (winner === "you"),
        crab: past.crab + (winner === "crab"),
        last: winner,
        streak: winner && winner === past.last ? past.streak + 1 : 1,
        killer: winner === "you" ? threat : past.killer,
        lost: [...past.lost, ...mourned].slice(-24),
        tab,
      });
      if (winner === "you") rig.hold(0);
      base = winner === "you" ? "sad" : winner ? "happy" : "shocked";
      rig.mood(base);
      rig.gesture(winner === "you" ? "faint" : winner ? "dance" : "shrug");
      setTimeout(
        () => say(winner === "you" ? "lost" : winner ? "won" : "even", { tab }, { force: true }),
        900,
      );
    },
    leave() {
      clearInterval(bored);
      clearTimeout(calmDown);
      clearTimeout(hush);
    },
  };
}
