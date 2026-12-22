// The crab as an opponent. It follows what you do with its eyes and claws, and
// speaks only when a moment of the match gave it something to say. It reacts
// to what both players can see, so it gives nothing away.
import { croupier } from "../croupier.js";
import { names, pick, script } from "../talk.js";
import { translate } from "../text.js";
import { watcher } from "./moments.js";

const YOU = 0;
const store = "deckapod.duel.memory";

// What it remembers from one match to the next.
const blank = { you: 0, crab: 0, last: "", streak: 0, tab: 0, killer: undefined, lost: [], traitor: false };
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
 * `el` holds the crab, `find` gets the element of a unit by its id. The `diary`
 * is saved with the match, so nobody loses their name over a break.
 */
export function host(el, rig, bubble, { lib, find, hat, diary }) {
  const crab = croupier(el, rig, bubble);
  const { feel, wake } = crab;
  const watch = watcher(lib);
  const name = (card) => (card === undefined || card === null ? undefined : translate(lib.cards[card].name));
  const past = memory();
  const { staff, mourned } = diary; // The names of its creatures by id, and of the dead.
  let grudge; // The unit of yours that killed a favorite: { id, unit, killer }.
  let threat; // Your last card that did real harm, by name.
  let hero; // Its creature that hit you last.
  let slip; // The worst move of your turn, once the analysis has judged it.
  let told = new Set();
  let turn = 0;
  let quiet = 0; // The turn of its last remark.
  let eyes; // What you are aiming at.
  let asleep = false;
  let later, thinking;

  function stopThinking() {
    clearInterval(thinking);
    rig.finger();
  }
  // Say it only if nothing was said for a while, and never the same thing twice.
  function remark(occasion, words, weight) {
    if (told.has(occasion) || turn - quiet < (weight >= 0.8 ? 1 : 3)) return false;
    if (!crab.say(occasion, words, { force: true })) return false;
    quiet = turn;
    // It can lose more than one friend in a match.
    if (occasion !== "fall") told.add(occasion);
    return true;
  }
  // Everyone it plays gets a name, and nobody shares one with the recently dead.
  function hire({ board }) {
    for (const { id } of board) {
      if (staff[id]) continue;
      const taken = new Set([...past.lost, ...mourned, ...Object.values(staff)]);
      const free = names.filter((n) => !taken.has(n));
      staff[id] = pick(free.length ? free : names);
    }
  }
  // How it looks when nothing special happens.
  function settle({ odds = 0.5, crab: { health } }) {
    crab.base =
      odds > 0.8 || health <= 6
        ? "worried"
        : odds > 0.62
          ? "suspicious"
          : odds < 0.22
            ? "gloating"
            : odds < 0.45
              ? "smug"
              : "calm";
  }

  // For every moment: what it says, its face and what its claws do.
  const takes = {
    fall(m) {
      const words = { turns: m.turns > 1 ? m.turns : undefined, kills: m.kills > 1 ? m.kills : undefined };
      if (m.who === "crab")
        return ["yourFall", { ...words, card: name(m.unit.card), unit: hero }, "happy", "clack"];
      const unit = staff[m.unit.id];
      const killer = name(m.by.card);
      if (m.by.id) grudge = { id: m.by.id, unit, killer };
      // It takes its hat off.
      rig.wear();
      setTimeout(() => rig.wear(hat), 2600);
      return ["fall", { ...words, unit, killer }, "sad", undefined, 3000];
    },
    avenged: (m) => ["avenged", m, "happy", "slam"],
    wipe: (m) => [
      m.who === "you" ? "wipeYou" : "wipeCrab",
      { n: m.killed, card: name(m.card) },
      m.who === "you" ? "shocked" : "gloating",
      m.who === "you" ? "cover" : "clack",
    ],
    again: (m) => ["again", { card: name(m.card) }, "shocked", "jump"],
    dreaded: (m) => ["dreaded", { card: name(m.card) }, "shocked", "cover"],
    relief: (m) => ["relief", { card: name(m.card) }, "happy", "bow"],
    traitor: (m) => ["traitor", { card: name(m.card) }, "shocked", "slam"],
    trade: (m) =>
      m.who === "you"
        ? ["tradeYou", { unit: staff[m.defender.id], card: name(m.attacker.card) }, "angry", "slam"]
        : ["tradeCrab", { unit: staff[m.attacker.id], card: name(m.defender.card) }, "gloating", "clack"],
    swing: (m) =>
      m.who === "you"
        ? ["swingYou", { card: name(m.card) }, "shocked", undefined]
        : ["swingCrab", { card: name(m.card) }, "gloating", "clack"],
    turnaround: (m) =>
      m.who === "you"
        ? ["turnaroundYou", { card: name(m.card) }, "shocked", "cover"]
        : ["turnaroundCrab", {}, "gloating", "dance"],
    close: (m) =>
      m.who === "you"
        ? ["closeCrab", { health: m.health }, "worried", "hurt"]
        : ["closeYou", { health: m.health }, "gloating", "clack"],
    threat: (m) => m.who === "crab" && ["threat", { damage: m.damage, health: m.health }, "gloating", "nod"],
    missed_win: (m) =>
      m.who === "you" && [
        "missedWin",
        { card: name(m.moves[0]?.card ?? m.moves[0]?.from?.card) },
        "happy",
        "bow",
      ],
    mistake: (m) => ["mistake", { card: m.card }, "happy", "clack"],
    brilliant: (m) => [
      "brilliant",
      { card: name(m.played?.card ?? m.played?.from?.card) },
      "suspicious",
      "nod",
    ],
    unspent: (m) => ["unspent", { mana: m.mana, card: name(m.card) }, "watching", "peek", 3000],
    burn: (m) => ["burn", { card: name(m.card) }, "happy", "clack"],
  };
  // Show the strongest moment, and speak if it is worth it.
  function take(moments) {
    for (const m of moments) {
      const found = takes[m.kind]?.(m);
      if (!found) continue;
      const [occasion, words, mood, gesture, ms] = found;
      feel(mood, gesture, ms);
      remark(occasion, words, m.weight);
      return true;
    }
    return false;
  }
  // Moments that only the crab knows: old scores and family.
  function personal({ seat, action, events }) {
    const list = [];
    if (seat === YOU && action?.type === "play") {
      const { card } = action;
      if (name(card) === past.killer) list.push({ kind: "again", card, weight: 0.85 });
      else if (lib.cards[card].tribe === "crab" && !past.traitor) {
        // It gets over this, but only once.
        past.traitor = true;
        remember({ traitor: true });
        list.push({ kind: "traitor", card, weight: 0.8 });
      }
    }
    if (grudge && events.some((e) => e.event === "death" && e.unit === grudge.id)) {
      if (seat !== YOU) list.push({ kind: "avenged", ...grudge, weight: 0.85 });
      grudge = undefined;
    }
    return list;
  }

  return {
    /** The name it gave one of its creatures. */
    nameOf: (id) => staff[id],
    mourned: () => mourned,
    /** A match begins, or goes on after a visit elsewhere. */
    open(view, resumed) {
      told = new Set();
      ({ turn } = view);
      quiet = turn - 2;
      hire(view.crab);
      watch.open(view);
      settle(view);
      if (resumed) return feel("happy", "nod");
      const { last, streak, tab, killer, you, crab: its, lost } = past;
      const deck = lib.decks[view.you.deck].id;
      const about = `your${deck[0].toUpperCase()}${deck.slice(1)}`;
      let occasion = view.you.deck === view.crab.deck ? "mirror" : script[about] ? about : "hello";
      if (!you && !its) occasion = "hello";
      else if (last === "you") occasion = streak > 1 ? "beatenAgain" : "beaten";
      else if (last === "crab" && Math.random() < 0.5) occasion = "winner";
      feel(last === "you" ? "suspicious" : "happy", last === "you" ? "slam" : "bow", 2600);
      crab.say(occasion, { killer, tab, best: streak * 2 + 1, dead: pick(lost) }, { force: true });
    },
    /** A move is about to be shown. */
    brace(step) {
      stopThinking();
      asleep = wake();
      hire(step.view.crab);
    },
    /** A move was shown. */
    react(step, before) {
      const { seat, action, events, view } = step;
      ({ turn } = view);
      settle(view);
      const moments = [...personal(step), ...watch.notice(step, before)].sort((a, b) => b.weight - a.weight);
      const yours = new Set(before.you.board.map((u) => u.id));
      for (const e of events)
        if (e.event === "death" && staff[e.unit] && !yours.has(e.unit)) mourned.push(staff[e.unit]);
      const hurt = (who) => events.reduce((n, e) => n + (e.event === "damage" && e.to === who ? e.n : 0), 0);
      const source = action?.card ?? action?.from?.card;
      if (seat === YOU && (hurt("h1") > 2 || moments.some((m) => m.kind === "fall"))) threat = name(source);
      if (seat !== YOU && hurt("h0")) hero = staff[action?.from?.id] ?? hero;
      if (seat === YOU && action?.type === "end") {
        // What it makes of your turn waits until the analysis is through.
        clearTimeout(later);
        later = setTimeout(() => {
          if (slip) take([slip]);
          slip = undefined;
        }, 700);
      }
      if (asleep || (moments.length && take(moments))) return;
      if (hurt("h1")) feel(crab.base === "worried" ? "worried" : "suspicious", undefined, 1200);
      else if (seat === YOU && action?.type === "play") feel("watching", undefined, 1300);
      else crab.relax();
    },
    /** It handles its cards while it makes up its mind. */
    think() {
      crab.stay("thinking");
      stopThinking();
      const reach = () => rig.finger(Math.floor(Math.random() * 10));
      thinking = setInterval(reach, 620);
    },
    /** Your turn. `fresh` if it just began. */
    wait(view, fresh) {
      stopThinking();
      const ready = new Set(
        view.actions.filter((a) => a.type === "attack" && a.to.id === "h1").map((a) => a.from.id),
      );
      const damage = view.you.board.reduce((n, u) => n + (ready.has(u.id) ? u.attack : 0), 0);
      // Whoever looks at its face can tell that the win is on the table.
      if (damage >= view.crab.health + view.crab.armor) crab.base = "worried";
      crab.wait();
      if (!fresh) return;
      slip = undefined;
      const enemy = grudge && find(grudge.id);
      if (!enemy) return;
      // It has not forgotten who did it.
      clearTimeout(later);
      later = setTimeout(() => {
        feel("angry", undefined, 2600);
        rig.watch(enemy);
        later = setTimeout(() => rig.watch(), 2600);
      }, 1200);
    },
    poke: crab.poke,
    /** What you hold a card or an arrow over: a unit's id, "card" or nothing. */
    eye(id) {
      if (id === eyes) return;
      const was = eyes;
      eyes = id;
      if (id === "h1") {
        feel("worried", "cover", 60000);
        return remark("aimed", {}, 0.7);
      }
      if (was === "h1" && told.has("aimed")) remark("spared", {}, 1);
      const target = staff[id] && find(id);
      rig.watch(target || undefined);
      if (target) feel("worried", undefined, 60000);
      else if (id) feel("watching", undefined, 60000);
      else crab.relax(true);
    },
    /** You looked at the analysis before moving. */
    asked() {
      if (told.has("asked")) return;
      feel("suspicious", "roll");
      remark("asked", {}, 0.8);
    },
    /** The analysis has judged your move. `better` is the card of the best one. */
    judged(cost, better) {
      if (cost >= 0.15 && better !== undefined && cost > (slip?.cost ?? 0))
        slip = { kind: "mistake", cost, card: name(better), weight: 0.4 + cost };
    },
    finish(winner) {
      crab.leave();
      stopThinking();
      clearTimeout(later);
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
      crab.base = winner === "you" ? "sad" : winner ? "happy" : "shocked";
      crab.relax(true);
      rig.gesture(winner === "you" ? "faint" : winner ? "dance" : "shrug");
      later = setTimeout(
        () =>
          crab.say(
            winner === "you" ? "lost" : winner ? "won" : "even",
            { tab, killer: threat, unit: hero },
            { force: true },
          ),
        900,
      );
    },
    /** Whether it is winning and wants you to know. */
    get cocky() {
      return crab.base === "gloating";
    },
    leave() {
      stopThinking();
      clearTimeout(later);
      crab.leave();
    },
  };
}
