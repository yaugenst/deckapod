// The crab as an opponent. It follows what you do with its eyes and claws, and
// speaks only when a moment of the match gave it something to say. It reacts
// to what both players can see, so it gives nothing away.
import { croupier } from "../croupier.js";
import { names, pick, script } from "../talk.js";
import { t, translate } from "../text.js";
import { calm } from "../water.js";

const YOU = 0;
// Occasions that are only funny once a match.
const once = new Set(["again", "traitor", "aimed", "spared", "asked", "empty"]);
const store = "deckapod.duel.memory";

// What it remembers from one match to the next.
const blank = {
  you: 0,
  crab: 0,
  last: "",
  streak: 0,
  tab: 0,
  killer: undefined,
  lost: [],
  traitor: false,
  cheated: false,
};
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
 * is saved with the match, so nobody loses their name over a break. `style` is
 * how it plays: "brawler", "bouncer" or "even".
 */
export function host(el, rig, bubble, { lib, find, hat, diary, style = "even" }) {
  const crab = croupier(el, rig, bubble);
  const { feel, wake } = crab;
  rig.temper(style);
  const manner = style[0].toUpperCase() + style.slice(1);
  const name = (card) => {
    const c = lib.cards[card];
    // A card file's names stay in its language.
    return c && (c.id || c.ours === false ? c.name : translate(c.name));
  };
  const past = memory();
  const { staff, mourned } = diary; // The names of its creatures by id, and of the dead.
  let grudge; // The unit of yours that killed a favorite: { id, unit, killer }.
  let threat; // Your last card that did real harm, by name.
  let hero; // Its creature that hit you last.
  let dread; // The card it fears you have, by name.
  let regret; // The card you should have played last turn, by name.
  const since = {}; // The turn on which it last spoke about something.
  let seen; // The table as it lies.
  let turn = 0;
  let quiet = 0; // The turn of its last remark.
  let played = []; // Your cards of this turn.
  const copies = {}; // How often you have played each card.
  let powered = 0;
  let lifted = 0; // How often you picked something up this turn and put it back.
  let grief; // Who died, and when.
  let eyes; // What you are aiming at.
  let asleep = false;
  let busy = false;
  let sure = false; // Its next move was easy.
  let doubted = 0; // The turn on which it last hesitated.
  let later, thinking;

  function stopThinking() {
    busy = false;
    clearInterval(thinking);
    rig.finger();
  }
  // What matters more may be said sooner. Nothing comes up again before a few
  // turns have passed, and some things only once a match.
  function remark(occasion, words, weight) {
    if (once.has(occasion) ? since[occasion] : turn - since[occasion] < 6) return false;
    if (turn - quiet < (weight < 0.35 ? 2 : weight < 0.7 ? 1 : 0)) return false;
    if (!crab.say(occasion, words, { force: weight >= 0.8 })) return false;
    since[occasion] = turn;
    quiet = turn;
    return true;
  }
  // Everyone it plays gets a name, and nobody shares one with the recently dead.
  function hire({ board }, events = []) {
    // Whatever one of them is turned into, it is still the same Wendy.
    events.forEach(({ event, unit }, i) => {
      if (event === "transform" && staff[unit]) staff[events[i + 1].unit] = staff[unit];
    });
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
      // One that you had taken from it.
      if (m.unit.seat === YOU && staff[m.unit.id])
        return ["poachedFall", { unit: staff[m.unit.id] }, "sad", undefined, 3000];
      if (m.unit.seat === YOU)
        return ["yourFall", { ...words, card: name(m.unit.card), unit: staff[m.by?.id] }, "happy", "clack"];
      const unit = staff[m.unit.id];
      const killer = name(m.by?.card);
      if (m.by?.seat === YOU && m.by.id !== "h0") grudge = { id: m.by.id, unit, killer };
      grief = { unit, turn };
      // It takes its hat off.
      rig.wear();
      setTimeout(() => rig.wear(hat), 2600);
      return ["fall", { ...words, unit, killer }, "sad", undefined, 3000];
    },
    avenged: (m) => ["avenged", m, "happy", "slam"],
    wipe: (m) => [
      m.who === "you" ? "wipeYou" : "wipeCrab",
      { n: m.killed.length, card: name(m.card) },
      m.who === "you" ? "shocked" : "gloating",
      m.who === "you" ? "cover" : "clack",
    ],
    again: (m) => ["again", { card: name(m.card) }, "shocked", "jump"],
    revenge: (m) => ["revenge", { unit: m.unit, killer: m.killer }, "angry", "slam"],
    // It stares at your hand.
    fear(m) {
      dread = name(m.card);
      later = setTimeout(() => {
        feel("worried", undefined, 3000);
        rig.watch(document.querySelector(".grip"));
        remark("fear", { card: dread }, m.weight);
      }, 900);
    },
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
    threat: (m) =>
      m.who === "crab"
        ? ["threat", { damage: m.damage, health: m.health }, "gloating", "nod"]
        : ["threatYou", { damage: m.damage, health: m.health }, "worried", "cover"],
    missed_win: (m) => [
      "missedWin",
      { card: name(m.moves[0]?.from?.card ?? m.moves[0]?.card) },
      "happy",
      "bow",
    ],
    mistake: (m) => ["mistake", { card: name(m.best?.from?.card ?? m.best?.card) }, "happy", "clack"],
    late: (m) => ["late", { card: m.card }, "suspicious", "roll"],
    brilliant: (m) => [
      "brilliant",
      { card: name(m.played?.card ?? m.played?.from?.card) },
      "suspicious",
      "nod",
    ],
    burn: (m) => m.who === "you" && ["burn", { card: name(m.card) }, "happy", "clack"],
    empty: (m) => m.who === "crab" && ["empty", {}, "worried", "shrug"],
    // Ordinary moves. What to say, how to look, and what to do with its claws.
    small: (m) => [m.about, m.words, m.mood, m.gesture],
  };
  // Show the strongest moment, and speak if it is worth it.
  function take(moments) {
    let shown = false;
    for (const m of moments) {
      // It can't know what depends on your hand, so it keeps its mouth shut.
      if (m.private) continue;
      const found = takes[m.kind]?.(m);
      if (!found) continue;
      const [occasion, words, mood, gesture, ms] = found;
      // Your secrets lie face down for the crab, too.
      if (seen.you.secrets.some((card) => Object.values(words).includes(name(card)))) continue;
      if (!shown) feel(mood, gesture, ms);
      if (remark(occasion, words, m.weight)) return true;
      shown = true;
    }
    return shown;
  }
  // Moments that only the crab knows: old scores and family.
  function personal({ seat, action, events }) {
    const list = [];
    if (seat === YOU && action?.type === "play") {
      const { card } = action;
      if (name(card) === past.killer) list.push({ kind: "again", card, weight: 0.85 });
      else if (regret && name(card) === regret) list.push({ kind: "late", card: regret, weight: 0.5 });
      else if (lib.cards[card]?.tribe === "crab" && !past.traitor) {
        // It gets over this, but only once.
        past.traitor = true;
        remember({ traitor: true });
        list.push({ kind: "traitor", card, weight: 0.8 });
      }
      regret = undefined;
    }
    if (grudge && events.some((e) => e.event === "death" && e.unit === grudge.id)) {
      if (seat !== YOU) list.push({ kind: "avenged", ...grudge, weight: 0.85 });
      grudge = undefined;
    }
    return list;
  }
  // Small talk about ordinary moves. It still has to be about the move.
  function smalltalk({ seat, action, events, view }, before) {
    if (!action) return [];
    const list = [];
    const add = (about, words, weight, mood, gesture) =>
      list.push({ kind: "small", about, words, weight, mood, gesture });
    const { type } = action;
    const c = lib.cards[action.card];
    const card = name(action.card);
    const all = (kind) => events.filter((e) => e.event === kind);
    const at = (who) => events.reduce((n, e) => n + (e.event === "damage" && e.to === who ? e.n : 0), 0);
    const died = all("death");
    const mine = (id) => before.crab.board.some((u) => u.id === id) && staff[id];
    const cardOf = (id) => name(before.you.board.find((u) => u.id === id)?.card);
    for (const e of all("reveal"))
      if (e.seat === YOU) add("sprung", { card: name(e.card) }, 0.75, "shocked", "jump");
      else add("trap", { card: name(e.card) }, 0.75, "gloating", "dance");
    for (const { seat: to, unit } of all("steal"))
      if (to === YOU) add("poached", { unit: staff[unit] }, 0.85, "sad", "cover");
      else add("adopted", { unit: staff[unit], card: cardOf(unit) }, 0.8, "happy", "bow");
    events.forEach(({ event, unit }, i) => {
      if (event !== "transform") return;
      const into = name(events[i + 1].card);
      if (mine(unit)) add("sheep", { unit: staff[unit], card: into }, 0.75, "shocked", "cover");
      else if (cardOf(unit)) add("yourSheep", { card: cardOf(unit), into }, 0.6, "gloating", "wink");
    });
    if (seat === YOU) {
      for (const [kind, about, mood, gesture] of [
        ["return", "sentBack", "shocked", "shrug"],
        ["silence", "silenced", "angry", "slam"],
        ["freeze", "chilled", "angry", "roll"],
      ])
        for (const { unit } of all(kind))
          if (mine(unit)) add(about, { unit: staff[unit] }, 0.5, mood, gesture);
      for (const e of all("discard"))
        if (e.seat === YOU) add("yourDiscard", { card: name(e.card) }, 0.45, "suspicious", "peek");
      if (all("hide").length) add("yourSecret", {}, 0.6, "suspicious", "peek");
      if (type === "play" && c) {
        played.push(card);
        copies[card] = (copies[card] ?? 0) + 1;
        if (c.cost >= 7) add("yourBig", { card, n: c.cost }, 0.45, "shocked", "jump");
        if (copies[card] > 1) add("yourTwin", { card }, 0.4, "suspicious", "roll");
        if (played.length === 4) add("yourSpree", { n: 4, card }, 0.4, "worried", "cover");
        if (view.you.board.length >= 6 && c.kind === "unit")
          add("yourCrowd", { n: view.you.board.length }, 0.4, "worried", "clack");
        if (c.keys.includes("guard")) add("yourWall", { card }, 0.3, "angry", "roll");
        if (c.kind === "unit" && c.cost === 1) add("yourTiny", { card }, 0.25, "smug", "shrug");
        if (c.kind === "unit" && style === "bouncer") add("turnedAway", { card }, 0.36, "suspicious", "roll");
        if (c.kind === "unit") add("yourUnit", { card }, 0.2, "suspicious", "nod");
        else if (c.kind === "weapon") add("yourWeapon", { card }, 0.5, "worried", "cover");
        else add("yourSpell", { card, unit: staff[action.to?.id] }, 0.3, "suspicious", "roll");
      }
      if (type === "power" && ++powered > 2)
        add("yourHabit", { card, n: powered }, 0.35, "suspicious", "roll");
      if (type === "attack" && at("h1")) {
        const words = { card: name(action.from.card), n: at("h1"), health: view.crab.health };
        const old = staff[action.from.id];
        if (old) add("betrayed", { unit: old, n: words.n }, 0.7, "sad", "hurt");
        else if (action.from.id === "h0")
          add("slapped", { n: words.n, card: name(before.you.weapon?.card) }, 0.5, "shocked", "hurt");
        else if (words.n >= 4) add("bitten", words, 0.4, "angry", "hurt");
        else if (words.n === 1) add("tickled", words, 0.35, "gloating", "shrug");
      }
      if (type === "end") {
        if (!played.length && before.you.hand.length > 1 && before.turn > 2)
          add("yourPass", { n: before.you.hand.length }, 0.4, "suspicious", "peek");
        else if (before.you.mana > 3) add("unspent", { mana: before.you.mana }, 0.4, "gloating", "clack");
      }
      return list;
    }
    const unit = staff[action.from?.id];
    if (all("hide").length) add("secret", {}, 0.6, "smug", "roll");
    if (type === "play" && c?.kind === "weapon") add("armed", { card }, 0.5, "gloating", "slam");
    else if (type === "play" && c?.kind === "unit") {
      const id = events.find((e) => e.event === "summon" && e.card === action.card)?.unit;
      const words = { unit: staff[id], card, n: view.crab.board.length };
      if (c.cost >= 7) add("meetBig", words, 0.5, "gloating", "bow");
      if (words.n > 4) add("crowd", words, 0.4, "gloating", "dance");
      add("meet", words, 0.3, "happy", "nod");
    } else if (type === "play" && c) add("spell", { card }, 0.3, "smug", "wink");
    if (type === "attack") {
      const n = at("h0");
      const served = view.crab.board.find((u) => u.id === action.from.id);
      if (n && action.from.id === "h1")
        add("swung", { n, card: name(before.crab.weapon?.card) }, 0.5, "gloating", "dance");
      else if (n >= 3) add("bite", { unit, n, health: view.you.health }, 0.35, "gloating", "clack");
      const prey = died.find((e) => e.unit === action.to?.id);
      const [rival] = before.you.board.toSorted((a, b) => b.attack - a.attack);
      if (style === "brawler" && n && rival)
        add("brawl", { unit, n, card: name(rival.card) }, 0.45, "gloating", "slam");
      if (style === "brawler" && action.to?.id !== "h0")
        add("brawlTrade", { unit, card: name(action.to?.card) }, 0.4, "angry", "clack");
      if (style === "bouncer" && prey) add("bounce", { unit, card: name(prey.card) }, 0.45, "smug", "clack");
      if (prey && served) add("kill", { unit, card: name(prey.card) }, 0.35, "happy", "clack");
    }
    return list;
  }

  // What is on its mind when you poke it, the most pressing first.
  crab.about = () => {
    const list = [];
    const { health } = seen.crab;
    const friend = pick(seen.crab.board.map((u) => staff[u.id]).filter(Boolean));
    if (busy) list.push(["pokeBusy", {}]);
    if (grief && turn - grief.turn < 3) list.push(["pokeGrief", grief]);
    if (grudge) list.push(["pokeGrudge", grudge]);
    if (dread) list.push(["pokeFear", { card: dread }]);
    if (["gloating", "smug"].includes(crab.base)) list.push(["pokeWinning", { health: seen.you.health }]);
    if (crab.base === "worried") list.push(["pokeLosing", { health }]);
    if (friend) list.push(["pokeStaff", { unit: friend }]);
    if (style !== "even") list.push([`poke${manner}`, {}]);
    return list;
  };

  return {
    /** The name it gave one of its creatures. */
    nameOf: (id) => staff[id],
    mourned: () => mourned,
    /** A match begins, or goes on after a visit elsewhere. */
    open(view, resumed) {
      seen = view;
      ({ turn } = view);
      quiet = turn - 2;
      hire(view.crab);
      settle(view);
      if (resumed) return feel("happy", "nod");
      const { last, streak, tab, killer, you, crab: its, lost, cheated } = past;
      // Our own decks are characters. Of others it knows the class.
      const [yourDeck, itsDeck] = [view.you, view.crab].map(({ deck }) => {
        const { id, hero } = lib.decks[deck];
        return hero ? hero[0] + hero.slice(1).toLowerCase() : id[0].toUpperCase() + id.slice(1);
      });
      const openings = ["hello"];
      if (view.you.deck === view.crab.deck) openings.push("mirror", "mirror");
      else openings.push(`your${yourDeck}`);
      if (script[`as${itsDeck}`]) openings.push(`as${itsDeck}`);
      if (style !== "even") openings.push(`style${manner}`, `style${manner}`);
      if (you + its) {
        if (last === "you") openings.push("beaten", "beaten", ...(streak > 1 ? ["beatenAgain"] : []));
        if (last === "crab") openings.push("winner", "winner");
        if (cheated) openings.push("cheater", "cheater");
        if (you + its > 4) openings.push("regular");
      }
      feel(last === "you" ? "suspicious" : "happy", last === "you" ? "slam" : "bow", 2600);
      const words = { killer, tab, best: streak * 2 + 1, dead: pick(lost), n: you + its + 1 };
      crab.say(pick(openings), words, { force: true });
    },
    /** A move is about to be shown. */
    brace(step) {
      stopThinking();
      asleep = wake();
      hire(step.view.crab, step.events);
      // Before it settles an old score, it says so.
      if (step.seat !== YOU && grudge && step.action?.to?.id === grudge.id)
        take([{ kind: "revenge", ...grudge, weight: 0.8 }]);
    },
    /** A move was shown. */
    react(step, before) {
      const { seat, action, events, view } = step;
      seen = view;
      if (view.turn !== turn) {
        played = [];
        lifted = 0;
      }
      ({ turn } = view);
      settle(view);
      const moments = [...personal(step), ...step.moments, ...smalltalk(step, before)].sort(
        (a, b) => b.weight - a.weight,
      );
      const yours = new Set(before.you.board.map((u) => u.id));
      for (const e of events)
        if (e.event === "death" && staff[e.unit] && !yours.has(e.unit)) mourned.push(staff[e.unit]);
      const hurt = (who) => events.reduce((n, e) => n + (e.event === "damage" && e.to === who ? e.n : 0), 0);
      const source = action?.card ?? action?.from?.card;
      if (seat === YOU && (hurt("h1") > 2 || moments.some((m) => m.kind === "fall"))) threat = name(source);
      if (seat !== YOU && hurt("h0")) hero = staff[action?.from?.id] ?? hero;
      if (moments.some((m) => m.kind === "dreaded" || m.kind === "relief")) dread = undefined;
      if (asleep || (moments.length && take(moments))) return;
      if (hurt("h1")) feel(crab.base === "worried" ? "worried" : "suspicious", undefined, 1200);
      else if (seat === YOU && action?.type === "play") feel("watching", undefined, 1300);
      else crab.relax();
    },
    /** What it makes of your turn, once the engine has looked back at it. */
    reflect(moments) {
      const missed = moments.find((m) => m.kind === "mistake");
      // It can say so once the card is on the table.
      regret = missed && name(missed.best?.card);
      return take(moments);
    },
    /** It handles its cards while it makes up its mind. */
    think() {
      crab.stay("thinking");
      stopThinking();
      busy = true;
      const reach = () => rig.finger(Math.floor(Math.random() * 10));
      thinking = setInterval(reach, 620);
    },
    /**
     * It has decided. A close call shows: it reaches for the other move first.
     * Resolves once it is ready to go through with it.
     */
    async decide({ gap, rival } = {}) {
      stopThinking();
      sure = gap > 0.15;
      if (!rival || gap > 0.02 || doubted === turn || calm.matches) return;
      if (rival.hand === undefined && !rival.to && !rival.from) return;
      doubted = turn;
      const rest = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
      const other = rival.to ?? rival.from;
      feel("thinking", undefined, 1500);
      rig.finger(rival.hand);
      rig.watch((other && find(other)) || undefined);
      await rest(620);
      rig.finger();
      rig.watch();
      rig.gesture("roll");
      await rest(420);
    },
    /** What it prefers among moves that are about as good. `nerve` is 0 to 1. */
    temper(nerve) {
      const lean = { slack: 0.04 * nerve };
      if (grudge) return { ...lean, grudge: grudge.id };
      if (crab.base === "gloating") return { ...lean, show: 0.7, face: 0.5 };
      if (crab.base === "worried") return { slack: 0.02 * nerve, guard: 0.8 };
      return undefined;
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
      const enemy = fresh && grudge && find(grudge.id);
      if (!enemy) return;
      // It has not forgotten who did it.
      clearTimeout(later);
      later = setTimeout(() => {
        feel("angry", undefined, 2600);
        rig.watch(enemy);
        remark("glare", grudge, 0.4);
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
      if (was === "h1" && since.aimed) remark("spared", {}, 1);
      const target = staff[id] && find(id);
      rig.watch(target || undefined);
      if (target) {
        feel("worried", undefined, 60000);
        remark("aimedAt", { unit: staff[id] }, 0.35);
      } else if (id) feel("watching", undefined, 60000);
      else crab.relax(true);
    },
    /** You picked something up and put it back. */
    dither() {
      if (++lifted % 3) return;
      feel("suspicious", "roll");
      remark("dither", { n: lifted }, 0.5);
    },
    /** You looked at the analysis before moving. */
    asked() {
      if (since.asked) return;
      feel("suspicious", "roll");
      remark("asked", {}, 0.8);
    },
    /** Whether it is far enough behind to help itself to a card. */
    get tempted() {
      return turn > 5 && (seen.odds ?? 0.5) > 0.66 && Math.random() < 0.4;
    },
    /**
     * It pulls a card from under its shell. Resolves with whether you caught it,
     * which takes a click while the card can be seen.
     */
    sneak() {
      stopThinking();
      const card = document.createElement("button");
      card.type = "button";
      card.className = "sleeve";
      card.ariaLabel = t`Catch the crab cheating`;
      el.after(card);
      feel("suspicious", "roll", 60000);
      return new Promise((resolve) => {
        const done = (caught) => {
          clearTimeout(slow);
          card.classList.add(caught ? "caught" : "gone");
          setTimeout(() => card.remove(), 700);
          if (caught) {
            quiet = turn;
            feel("shocked", "jump", 3000);
            crab.say("cheat", {}, { force: true });
          } else feel("smug", "wink", 2000);
          resolve(caught);
        };
        const slow = setTimeout(done, 3400, false);
        card.onclick = () => done(true);
      });
    },
    /** `cheated` if it got away with its extra card. */
    finish(winner, cheated) {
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
        cheated,
      });
      crab.base = winner === "you" ? "sad" : winner ? "happy" : "shocked";
      crab.relax(true);
      rig.gesture(winner === "you" ? "faint" : winner ? "dance" : "shrug");
      later = setTimeout(
        () =>
          crab.say(
            !winner
              ? "even"
              : cheated
                ? winner === "you"
                  ? "lostCheating"
                  : "wonCheating"
                : winner === "you"
                  ? "lost"
                  : "won",
            { tab, killer: threat, unit: hero },
            { force: true },
          ),
        900,
      );
    },
    /** Whether it puts its next card down with a bang. */
    get cocky() {
      return sure || crab.base === "gloating";
    },
    leave() {
      stopThinking();
      clearTimeout(later);
      crab.leave();
    },
  };
}
