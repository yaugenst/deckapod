// The crab at Riptide. It is the same crab as in the first duel, with the same
// memory. This tells it what went on in the terms it knows, and adds what only
// happens in a game with answers, blocks and lands.
import { host as duelist } from "../duel/host.js";
import { YOU } from "../duel/table.js";

const CRAB = 1;
const LOW = 5; // Health that makes everyone nervous.

export function host(el, rig, bubble, { lib, find, hat, diary }) {
  const cards = lib.cards.map((c) => ({
    ...c,
    kind: c.unit ? "unit" : "spell",
    keys: [],
    tribe: c.id === "cinder" ? "crab" : undefined,
  }));
  const crab = duelist(el, rig, bubble, { lib: { ...lib, cards }, find, hat, diary });
  const name = (card) => cards[card]?.name;
  const { lives } = diary; // Since when each creature has been there, and what it has killed.
  const plain = (side) => ({ ...side, armor: 0, secrets: [] });
  // It sees the moves you have, but would look for a target in each attack.
  const known = (view) => ({ ...view, you: plain(view.you), crab: plain(view.crab), actions: [] });

  // What happened, told as one move: a blow against a player, or else the last
  // spell that came through.
  function told({ seat, events }, before) {
    const unit = (id) => [...before.you.board, ...before.crab.board].find((u) => u.id === id);
    const blows = events.filter((e) => e.event === "damage" && e.combat && e.to[0] === "h");
    const [blow] = blows.toSorted((a, b) => b.n - a.n);
    if (blow) {
      const by = blow.to === "h1" ? YOU : CRAB;
      const from = { id: blow.from, card: unit(blow.from)?.card, seat: by };
      return { seat: by, action: { type: "attack", from, to: { id: blow.to, card: null } } };
    }
    const cast = [...before.stack.filter((i) => !i.ability), ...events.filter((e) => e.event === "cast")];
    const done = events
      .filter((e) => e.event === "resolve")
      .map((e) => cast.find((i) => (i.item ?? i.id) === e.item))
      .findLast(Boolean);
    if (!done) return { seat };
    const to = done.aims.find(Boolean);
    return { seat: done.seat, action: { type: "play", card: done.card, to: to && { id: to } } };
  }

  function moments(step, before, move) {
    const { events, view } = step;
    const list = [];
    const add = (about, words, weight, mood, gesture) =>
      list.push({ kind: "small", about, words, weight, mood, gesture });
    const all = (kind) => events.filter((e) => e.event === kind);
    const { card } = move.action ?? {};
    const units = new Map([...before.you.board, ...before.crab.board].map((u) => [u.id, u]));
    const seatOf = (id) => (before.you.board.some((u) => u.id === id) ? YOU : CRAB);
    const nick = (id) => crab.nameOf(id);

    // ── Who fell, and to whom ───────────────
    const fallen = [...all("death"), ...all("exile")].map(({ unit: id }) => {
      const blow = events.findLast((e) => e.event === "damage" && e.to === id && e.from);
      const by = blow
        ? { id: blow.from, card: units.get(blow.from)?.card, seat: seatOf(blow.from) }
        : // A spell is nobody to bear a grudge against.
          { id: "h0", card, seat: move.seat };
      if (blow && lives[blow.from]) lives[blow.from].kills++;
      const { turn = view.turn, kills = 0 } = lives[id] ?? {};
      const turns = Math.floor((view.turn - turn) / 2);
      return { kind: "fall", unit: { id, card: units.get(id)?.card, seat: seatOf(id) }, turns, kills, by };
    });
    for (const f of fallen) {
      const fame = f.turns + 2 * f.kills;
      if (fame > 1) list.push({ ...f, weight: Math.min(0.9, 0.4 + fame * 0.08) });
    }
    for (const seat of [YOU, CRAB]) {
      const killed = fallen.filter((f) => f.unit.seat === seat);
      if (killed.length > 1 && move.action?.type === "play")
        list.push({ kind: "wipe", who: move.seat === YOU ? "you" : "crab", killed, card, weight: 0.75 });
    }

    // ── How the match goes ──────────────────
    const who = move.seat === YOU ? "you" : "crab";
    const gain = (view.odds - before.odds) * (move.seat === YOU ? 1 : -1);
    const source = card ?? move.action?.from?.card;
    if (gain > 0.15 && source !== undefined) {
      const turned = (before.odds - 0.5) * (view.odds - 0.5) < 0 && gain > 0.2;
      list.push({ kind: turned ? "turnaround" : "swing", who, card: source, weight: 0.4 + gain });
    }
    for (const [side, culprit] of [
      ["you", "crab"],
      ["crab", "you"],
    ])
      if (before[side].health > LOW && view[side].health <= LOW && view[side].health > 0)
        list.push({ kind: "close", who: culprit, health: view[side].health, weight: 0.7 });
    const [turn] = all("turn");
    if (turn) {
      // What the other side could do in its next attack.
      const [me, foe] = turn.seat === YOU ? [view.you, view.crab] : [view.crab, view.you];
      const damage = foe.board.reduce((n, u) => n + (u.held ? 0 : u.attack), 0);
      if (damage >= me.health && foe.board.length > me.board.length)
        list.push({
          kind: "threat",
          who: turn.seat === YOU ? "crab" : "you",
          damage,
          health: me.health,
          weight: 0.55,
        });
    }

    // ── Answers ─────────────────────────────
    for (const e of all("counter")) {
      if (e.seat === YOU) add("counters", { card: name(e.card) }, 0.8, "gloating", "dance");
      else add("countered", { card: name(e.card), by: name(card) }, 0.85, "shocked", "slam");
    }
    for (const e of all("fizzle"))
      if (e.seat === YOU) add("yourFizzle", { card: name(e.card) }, 0.7, "gloating", "giggle");
      else add("fizzle", { card: name(e.card) }, 0.7, "sad", "shrug");
    for (const e of all("paid")) if (e.seat !== YOU) add("paid", { n: e.n }, 0.5, "smug", "clack");
    for (const e of all("summon")) {
      // Out of the dark, in the middle of the other player's turn.
      if (e.seat === before.side || !lib.cards[e.card].keys.includes("flash")) continue;
      if (e.seat === YOU) add("ambushed", { card: name(e.card) }, 0.65, "shocked", "jump");
      else add("ambush", { card: name(e.card) }, 0.65, "gloating", "wink");
    }
    if (all("fog").length && move.seat === YOU) add("fogged", {}, 0.6, "suspicious", "peek");
    for (const e of all("discard"))
      if (e.seat !== YOU && move.seat === YOU) add("robbed", { card: name(e.card) }, 0.6, "sad", "cover");

    // ── In the fight ────────────────────────
    const [{ pairs = [] } = {}] = all("block");
    for (const [blocker, attacker] of pairs) {
      const down = (id) => fallen.some((f) => f.unit.id === id);
      const its = seatOf(attacker) === CRAB;
      const words = its
        ? { unit: nick(attacker), card: name(units.get(blocker)?.card) }
        : { unit: nick(blocker), card: name(units.get(attacker)?.card) };
      if (down(attacker) && !down(blocker))
        if (its) add("badAttack", words, 0.6, "shocked", "cover");
        else add("goodBlock", words, 0.55, "happy", "clack");
      else if (down(blocker) && !down(attacker) && !its) add("badBlock", words, 0.5, "sad", "hurt");
    }
    if (step.seat === YOU && before.step === "block" && !pairs.length) {
      const n = before.you.health - view.you.health;
      if (n > 2) add("unblocked", { n, health: view.you.health }, 0.5, "gloating", "clack");
    }

    // ── Lands ───────────────────────────────
    if (turn?.seat === CRAB) {
      const { mana, hand, landed, land } = before.you;
      if (mana > 1 && hand.length && before.turn > 3)
        add("openLands", { n: mana }, 0.5, "suspicious", "peek");
      if (!landed && land < 4 && before.turn > 3) add("yourDry", { n: land }, 0.55, "gloating", "wink");
    }
    if (turn?.seat === YOU && !before.crab.landed && before.crab.land < 4 && before.turn > 3)
      add("dry", { n: before.crab.land }, 0.55, "sad", "shrug");
    if (step.action?.type === "again")
      if (step.seat === YOU) add("yourAgain", {}, 0.8, "happy", "clack");
      else add("newHand", {}, 0.8, "angry", "slam");
    return list;
  }

  return {
    nameOf: crab.nameOf,
    mourned: crab.mourned,
    poke: crab.poke,
    eye: crab.eye,
    dither: crab.dither,
    asked: crab.asked,
    think: crab.think,
    decide: crab.decide,
    finish: crab.finish,
    leave: crab.leave,
    get cocky() {
      return crab.cocky;
    },
    open: (view, resumed) => crab.open(known(view), resumed),
    brace(step) {
      const to = step.action?.aims?.[0];
      crab.brace({ ...step, view: known(step.view), action: to && { to } });
    },
    react(step, before) {
      const { view, events } = step;
      const move = told(step, before);
      for (const u of [...view.you.board, ...view.crab.board]) lives[u.id] ??= { turn: view.turn, kills: 0 };
      crab.react({ ...move, events, view: known(view), moments: moments(step, before, move) }, known(before));
    },
    wait: (view, fresh) => crab.wait(known(view), fresh),
  };
}
