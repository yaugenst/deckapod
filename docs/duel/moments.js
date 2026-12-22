// What was worth noticing in a move. Every moment has a `kind`, `who` did it
// and a `weight` from 0 to 1. Cards are library numbers and units { id, card }.
const YOU = 0;
const side = (seat) => (seat === YOU ? "you" : "crab");

export function watcher(lib) {
  // What every unit has done since it arrived.
  let careers = new Map();
  let peak = 0.5; // The highest and lowest of your chances since the lead changed.
  let low = 0.5;

  function meet(view) {
    for (const [seat, { board }] of [
      [0, view.you],
      [1, view.crab],
    ])
      for (const { id, card } of board)
        if (!careers.has(id)) careers.set(id, { card, seat, since: view.turn, kills: 0, damage: 0 });
  }
  const strength = (board) => board.reduce((n, u) => n + (u.frozen ? 0 : u.attack), 0);
  const guarded = (board) => board.some((u) => u.keys.includes("guard"));

  return {
    open(view) {
      careers = new Map();
      peak = low = view.odds ?? 0.5;
      meet(view);
    },
    notice({ seat, action, events, view }, before) {
      const found = [];
      const who = side(seat);
      const add = (kind, weight, facts) => found.push({ kind, who, weight, ...facts });
      const card = action?.card ?? action?.from?.card ?? undefined;
      const [mine, theirs] = seat === YOU ? [before.you, before.crab] : [before.crab, before.you];
      const other = new Set(theirs.board.map((u) => u.id));
      const deaths = events.filter((e) => e.event === "death");
      const killed = deaths.filter((e) => other.has(e.unit));
      const fighter = action?.type === "attack" && careers.get(action.from.id);
      if (fighter) {
        fighter.kills += killed.length;
        for (const e of events) if (e.event === "damage" && e.to !== action.from.id) fighter.damage += e.n;
      }

      for (const e of killed) {
        const { since, kills, damage } = careers.get(e.unit) ?? { since: view.turn, kills: 0, damage: 0 };
        const turns = Math.ceil((view.turn - since) / 2);
        const worth = kills * 0.2 + damage * 0.03 + turns * 0.08 + lib.cards[e.card].cost * 0.05;
        if (worth >= 0.45)
          add("fall", Math.min(0.9, 0.3 + worth / 2), {
            unit: { id: e.unit, card: e.card },
            by: { id: action?.from?.id, card },
            kills,
            damage,
            turns,
          });
      }
      if (killed.length > 2) add("wipe", 0.8, { card, killed: killed.length });
      if (fighter && killed.length === 1 && !deaths.some((e) => e.unit === action.from.id)) {
        const gain = lib.cards[killed[0].card].cost - lib.cards[action.from.card].cost;
        if (gain > 2)
          add("trade", 0.3 + gain * 0.05, {
            attacker: action.from,
            defender: { id: killed[0].unit, card: killed[0].card },
            gain,
          });
      }

      const now = seat === YOU ? view.crab : view.you;
      if (theirs.health - now.health >= 4 && now.health <= 8 && now.health > 0 && theirs.health > 8)
        add("close", 0.85, { health: now.health });

      const { odds = 0.5 } = view;
      const from = before.odds ?? odds;
      const gain = seat === YOU ? odds - from : from - odds;
      if ((seat === YOU && low < 0.3 && odds > 0.62) || (seat !== YOU && peak > 0.7 && odds < 0.38)) {
        add("turnaround", 0.95, { from, to: odds, card });
        peak = low = odds;
      } else if (gain > 0.17 && card !== undefined) add("swing", 0.4 + gain, { from, to: odds, card });
      peak = Math.max(peak, odds);
      low = Math.min(low, odds);

      if (action?.type === "end") {
        const ready = new Set(
          before.actions.filter((a) => a.type === "attack" && a.to.id[0] === "h").map((a) => a.from.id),
        );
        const damage = strength(mine.board.filter((u) => ready.has(u.id)));
        if (damage >= theirs.health + theirs.armor)
          add("missed_win", 1, { moves: before.actions.filter((a) => ready.has(a.from?.id)) });
        const kept = before.actions
          .filter((a) => a.type === "play")
          .map((a) => a.card)
          .sort((a, b) => lib.cards[b].cost - lib.cards[a].cost)[0];
        if (seat === YOU && kept !== undefined && mine.mana > 2)
          add("unspent", 0.3 + mine.mana * 0.04, { mana: mine.mana, card: kept });
        const next = strength(mine.board);
        const wall = theirs.health + theirs.armor;
        if (next >= wall && !guarded(theirs.board)) add("threat", 0.75, { damage: next, health: wall });
      }
      for (const e of events)
        if (e.event === "burn" && e.card !== null && e.seat === YOU) add("burn", 0.5, { card: e.card });

      for (const e of deaths) careers.delete(e.unit);
      meet(view);
      return found.sort((a, b) => b.weight - a.weight);
    },
  };
}
