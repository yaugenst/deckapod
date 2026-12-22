// The Hearthstone table. You put a turn together by clicking cards, minions and
// targets, and the engine says after every step what is legal next. The same
// table also steps through a recorded game.
import { icon, waves } from "./art.js";
import { covers, describe, heroName, keywords } from "./pool.js";
import { t } from "./text.js";
import { $, ask, escapeHtml } from "./ui.js";

// Two keywords need a shorter name to fit on a minion.
const badges = { ...keywords, DIVINE_SHIELD: t`Shield`, POISONOUS: t`Poison` };
const powers = {
  "Death Knight": t`Summon a 1/1 with Charge`,
  "Demon Hunter": t`+1 Attack`,
  Druid: t`+1 Attack, 1 Armor`,
  Hunter: t`2 damage to the hero`,
  Mage: t`1 damage`,
  Paladin: t`Summon a 1/1`,
  Priest: t`Restore 2 Health`,
  Rogue: t`Equip a 1/2 dagger`,
  Shaman: t`Summon a totem`,
  Warlock: t`Draw a card, take 2`,
  Warrior: t`Gain 2 Armor`,
};
const tails = {
  auto: t`the AI finishes the turn`,
  combat: t`the AI only attacks`,
  end: t`end the turn`,
};

// Names stay on the card even when one word is as wide as the card.
const long = (name) => name.split(/[\s-]/).some((word) => word.length > 11) && "long";

const costOf = (card) => Object.entries(card.cost)[0];

function unit(pool, u, { aim, can, picked }) {
  const card = pool.get(u.card);
  const states = [
    ...u.tags.map((tag) => badges[tag]),
    u.frozen && t`Frozen`,
    u.dormant && t`Asleep`,
    u.silent && t`Silenced`,
  ].filter(Boolean);
  const kind = [
    "unit",
    u.tags.includes("TAUNT") && "taunt",
    u.tags.includes("DIVINE_SHIELD") && "shielded",
    u.tags.includes("STEALTH") && "stealthy",
    u.dormant && "faint",
    long(card.name),
    u.frozen && "frozen",
    aim && "aim",
    can && "can",
    picked && "picked",
  ];
  const { name } = card;
  return `<button type="button" class="${kind.filter(Boolean).join(" ")}" data-unit="${u.id}"
    aria-label="${escapeHtml([t`${name}, ${u.attack} attack, ${u.hp} health`, ...states].join(", "))}">
    <b>${escapeHtml(name)}</b><small>${states.join(" · ")}</small>
    <span class="attack">${u.attack}</span><span class="hp${u.hp < u.health ? " hurt" : ""}">${u.hp}</span></button>`;
}

function handCard(pool, held, { can, picked }) {
  if (held.drawn)
    return `<span class="held drawn" title="${t`A card drawn this turn. It differs from deal to deal.`}"></span>`;
  const card = pool.get(held.card);
  const [resource, cost] = costOf(held);
  const body = held.type === "MINION" || held.type === "WEAPON";
  const kind = [
    "held",
    can && "can",
    picked && "picked",
    held.playable === false && "unavailable",
    long(card.name),
  ];
  return `<button type="button" class="${kind.filter(Boolean).join(" ")}" data-hand="${held.actor ?? ""}">
    <span class="cost ${resource}">${cost}</span><b>${escapeHtml(card.name)}</b>
    <small>${escapeHtml(card.text || held.tags.map((tag) => badges[tag]).join(", "))}</small>
    ${body ? `<span class="attack">${held.attack}</span><span class="hp">${held.health}</span>` : ""}</button>`;
}

function hero(pool, p, name, { who, aim, can, picked }) {
  const weapon = p.weapon && (p.weapon.card === "_token" ? t`Dagger` : pool.get(p.weapon.card).name);
  const kind = ["hero-plate", aim && "aim", can && "can", picked && "picked"];
  return `<button type="button" class="${kind.filter(Boolean).join(" ")}" data-hero="${who}">
    <b>${escapeHtml(heroName(name))}</b><span>${icon("health")} ${Math.max(p.hp, 0)}${p.armor ? ` <i>+${t`${p.armor} armor`}</i>` : ""}</span>
    ${p.weapon ? `<small>${escapeHtml(weapon)} ${p.weapon.attack}/${p.weapon.durability}</small>` : ""}
    ${!p.weapon && p.attack ? `<small>${t`${p.attack} attack this turn`}</small>` : ""}</button>`;
}

const crystals = (p) =>
  `<span class="crystals" title="${t`${p.mana} of ${p.crystals} mana`}">${icon("mana")} ${p.mana}<i>/${p.crystals}</i></span>`;

function table(pool, view, heroes, flags = {}) {
  const [us, them] = view.players;
  const { aims = [], actor, can = () => false, foot = "", title = "", power = "" } = flags;
  const aimAt = (token) => aims.includes(token);
  const lane = (p, side) =>
    `<div class="units ${side}">${
      p.board
        .map((u) =>
          unit(pool, u, {
            aim: side === "them" && u.actor && aimAt(u.actor),
            can: side === "us" && can(u),
            picked: side === "us" && actor && u.actor === actor,
          }),
        )
        .join("") || `<span>${t`No minions`}</span>`
    }</div>`;
  return `${waves()}
    <div class="arena">
      <div class="side">${hero(pool, them, heroes[1], { who: "them", aim: aimAt("0") })}
        <span class="backs" title="${t`${them.hand} cards in hand`}">${"<i></i>".repeat(them.hand)}<small>${t`${them.hand} in hand`}</small></span>${title}</div>
      ${lane(them, "them")}
      ${lane(us, "us")}
      <div class="side">${hero(pool, us, heroes[0], { who: "us", can: can("h"), picked: actor === "h" })}
        ${crystals(us)}${power}</div>
      <div class="hand-cards" style="--cards:${Math.max(view.hand.length, 1)}">${
        view.hand
          .map((h) => handCard(pool, h, { can: can(h), picked: actor && h.actor === actor }))
          .join("") || `<span>${t`Your hand is empty`}</span>`
      }</div>
    </div>${foot}`;
}

const stats = ({ cost, attack, health, hp, tags, frozen }) =>
  JSON.stringify([cost, attack, hp ?? health, tags, frozen]);

/** Name the steps of a line, such as `2>1 a1>0 end`, from the starting board. */
export function sayLine(pool, base, line) {
  const [us, them] = base.players;
  const named = (list, i, label) => {
    const card = list[i];
    if (card?.card === "_token") return t`the ${card.attack}/${card.hp ?? card.health} token`;
    const { name } = pool.get(card?.card);
    // Two of the same card need no telling apart, unless they have changed.
    const same = list.filter((x) => pool.get(x.card).name === name).map(stats);
    return new Set(same).size > 1 ? `${name} (${label}${i + 1})` : name;
  };
  const target = (token) => (token === "0" ? t`the hero` : named(them.board, token - 1, "#"));
  const tokens = line.split(" ");
  const last = tokens.at(-1);
  const tail = last in tails ? tokens.pop() : "auto";
  if (!tokens.length)
    return {
      steps: [],
      text: { auto: t`Let the AI play the turn`, combat: t`Only attack`, end: t`Do nothing` }[tail],
      tail,
    };
  const upper = (text) => text[0].toUpperCase() + text.slice(1);
  const card = `${t`card`} `;
  const steps = tokens.map((token) => {
    if (token === "power") return t`Hero power`;
    const [actor, to] = token.split(">");
    if (actor === "h") return t`Hero attacks ${target(to)}`;
    if (actor[0] === "a") return t`${upper(named(us.board, actor.slice(1) - 1, "#"))} attacks ${target(to)}`;
    if (actor[0] === "p") return t`${named(base.hand, actor.slice(1) - 1, card)} attacks ${target(to)}`;
    const name = named(base.hand, actor - 1, card);
    return to === undefined ? t`Play ${name}` : t`${name} on ${target(to)}`;
  });
  const after = { auto: "", combat: t`, then only attack`, end: t`, then end the turn` }[tail];
  return { steps, text: steps.join(", ") + after, tail };
}

const heroesOf = (scene) => [scene.study.info.hero, scene.position.vs];

let scene;
let game;

/** Put a new position on the table. Fails if the engine rejects it. */
export async function setTable(study, position, seed, submit) {
  const next = { study, position, seed, submit, tokens: [], tail: "auto" };
  next.base = next.view = await look(next);
  scene = next;
  return next.base;
}

const look = ({ position, seed, tokens }) => {
  const { lines: _, ...rest } = position;
  const lines = tokens.length ? [[...tokens, "end"].join(" ")] : undefined;
  return ask("run", { q: { ...rest, seed, lines, explore: true, lenient: true } }).then((out) => out.report);
};

export const base = () => scene?.base;
export const currentLine = () => [...scene.tokens, scene.tail].join(" ");

/** Lay out the steps of an existing line, for example one from the ranking. */
export async function showLine(line) {
  const tokens = line.split(" ");
  scene.tail = tokens.at(-1) in tails ? tokens.pop() : "auto";
  scene.verdict = undefined;
  await take(tokens);
}

async function take(tokens, about) {
  const mine = scene;
  const view = await look({ ...mine, tokens });
  if (mine !== scene) return;
  Object.assign(scene, { tokens, view, actor: undefined, about });
  drawTable();
}

const actors = () => [...scene.view.players[0].board, ...scene.view.hand];
const optionsOf = (actor) =>
  actor === "h" ? { targets: scene.view.hero } : actors().find((x) => x.actor === actor);
const canAct = (x) => {
  if (scene.verdict || scene.view.outcome !== "open") return false;
  const options = x === "h" ? optionsOf("h") : x;
  return Boolean(options.plain || options.targets?.length);
};

const heading = (turn, text) =>
  `<div class="table-title">${t`Turn ${turn}`}<span>${escapeHtml(text)}</span></div>`;

/** Draw the current turn. A verdict covers the steps once a turn is compared. */
export function drawTable(verdict = scene.verdict) {
  scene.verdict = verdict;
  const { study, view, position, actor, tokens, base } = scene;
  const { pool } = study;
  const options = actor && optionsOf(actor);
  const said = sayLine(pool, base, [...tokens, scene.tail].join(" "));
  const heroes = heroesOf(scene);
  const title = heading(
    position.turn,
    view.outcome === "win" ? t`You win this turn` : verdict ? t`Your turn, played out` : t`Your turn`,
  );
  const power = `<button type="button" class="hero-power ${view.power && !verdict ? "can" : ""}" data-power ${view.power && !verdict ? "" : "disabled"}>
    ${t`Hero power`} <small>${escapeHtml(powers[heroes[0]])} · ${t`${view.power_cost} mana`}</small></button>`;
  let foot;
  if (verdict) {
    foot = `<div class="verdict" tabindex="-1"><div><small>${escapeHtml(said.text)}</small><strong>${verdict.title}</strong><p>${verdict.text}</p></div>
      <span class="actions"><button type="button" class="btn" data-act="again">${t`Try another turn`}</button>
      <button type="button" class="primary" data-act="next">${t`Next board`}</button></span></div>`;
  } else {
    const hint = options
      ? options.targets?.length
        ? options.plain
          ? t`Choose a target, or click again to let the AI pick.`
          : t`Choose a target.`
        : ""
      : scene.about ||
        (tokens.length ? "" : t`Click a card or a minion to build your turn, or let the AI play it.`);
    foot = `<div class="turn-bar">
      <p class="hint" role="status">${hint && typeof hint === "string" ? escapeHtml(hint) : ""}</p>
      ${said.steps.length ? `<ol>${said.steps.map((s) => `<li>${escapeHtml(s)}</li>`).join("")}</ol>` : ""}
      <div class="spread"><label>${t`Then`}<select data-tail>${Object.entries(tails)
        .map(([id, text]) => `<option value="${id}"${id === scene.tail ? " selected" : ""}>${text}</option>`)
        .join("")}</select></label>
      <span class="actions">${tokens.length ? `<button type="button" class="ghost" data-act="undo">${t`Undo`}</button><button type="button" class="ghost" data-act="clear">${t`Start over`}</button>` : ""}
      <button type="button" class="primary" data-act="submit">${t`See how it does`}</button></span></div></div>`;
  }
  const el = $("table");
  const at = el.contains(document.activeElement) && focusKey(document.activeElement);
  el.innerHTML = table(pool, view, heroes, {
    aims: options?.targets,
    actor,
    can: canAct,
    title,
    foot,
    power,
  });
  if (at) el.querySelector(at)?.focus();
  wire(el);
}

// Redrawing should not lose the keyboard's place.
const focusKey = ({ dataset }) =>
  Object.entries(dataset)
    .map(([key, value]) => `[data-${key}="${value}"]`)
    .join("");

function about(card, more) {
  return [card.name, describe(card), more, card.cover && card.cover !== "full" && `(${covers[card.cover]})`]
    .filter(Boolean)
    .join(" · ");
}

// Say so when a card just played does less than its text.
function partly({ card, playable }) {
  const { name, cover } = scene.study.pool.get(card);
  if (playable === undefined || !cover || cover === "full") return;
  return cover === "none"
    ? t`The simulator skips the text of ${name}.`
    : t`${name} plays roughly: part of its text is simplified.`;
}

function wire(el) {
  const { pool } = scene.study;
  el.onclick = async (event) => {
    const button = event.target.closest("button");
    if (!button || scene.busy) return;
    const { unit, hand, hero, act } = button.dataset;
    if (act === "submit") return scene.submit("play", currentLine());
    if (act === "next") return scene.submit("next");
    if (act === "again") {
      scene.verdict = undefined;
      scene.submit("again");
      return take([]);
    }
    if (act === "undo") return step(scene.tokens.slice(0, -1));
    if (act === "clear") return step([]);
    if (scene.verdict) return;
    if ("power" in button.dataset) return step([...scene.tokens, "power"]);
    const foe = scene.view.players[1].board.find((u) => u.id === Number(unit));
    const aimed = hero === "them" ? "0" : foe?.actor;
    const picked = scene.actor && optionsOf(scene.actor);
    if (aimed && picked?.targets?.includes(aimed))
      return step([...scene.tokens, `${scene.actor}>${aimed}`], partly(picked));
    const own =
      hero === "us"
        ? { ...optionsOf("h"), actor: "h" }
        : hand
          ? scene.view.hand.find((h) => h.actor === hand)
          : scene.view.players[0].board.find((u) => u.id === Number(unit));
    // A second click on a card lets the engine choose, or puts the card back.
    const again = own?.actor && own.actor === scene.actor;
    if (own && canAct(own) && (own.targets?.length === 0 || (again && own.plain)))
      return step([...scene.tokens, own.actor], partly(own));
    scene.actor = own && canAct(own) && !again ? own.actor : undefined;
    const seen = foe || (hero ? undefined : own);
    const why =
      hand && !canAct(own)
        ? own.playable
          ? ""
          : t`You can’t play this now`
        : unit && !foe && !canAct(own)
          ? t`Can’t attack now`
          : "";
    scene.about = seen && about(pool.get(seen.card), why);
    drawTable();
  };
  const tail = el.querySelector("[data-tail]");
  if (tail)
    tail.onchange = () => {
      scene.tail = tail.value;
    };
}

async function step(tokens, about) {
  scene.busy = true;
  const mine = scene;
  try {
    await take(tokens, about);
  } finally {
    mine.busy = false;
  }
}

/** Put a picked card back. Returns whether there was one. */
export function cancel() {
  if (!scene?.actor) return false;
  scene.actor = undefined;
  drawTable();
  return true;
}

// Watching a recorded game

// Turn the event log into a list of tables, each with what led to it.
function framesOf(pool, trace) {
  const names = new Map();
  const frames = [];
  let said = [];
  let side = "us";
  let turn;
  // Who acts and who is acted on read differently in some languages.
  const actor = (x) =>
    x.hero ? (x.hero === "us" ? t`Your hero` : t`The enemy hero`) : start(names.get(x.minion) || t`A minion`);
  const target = (x) =>
    x.hero ? (x.hero === "us" ? t`your hero` : t`the enemy hero`) : names.get(x.minion) || t`a minion`;
  const start = (text) => text[0].toUpperCase() + text.slice(1);
  let struck = 0;
  let played;
  for (const e of trace) {
    if (e.side) side = e.side;
    if (e.event === "start") {
      turn = e.turn;
      said.push(side === "us" ? t`Your turn starts.` : t`The opponent’s turn starts.`);
    } else if (e.event === "play") {
      played = e.card;
      const { name } = pool.get(e.card);
      said.push(side === "us" ? t`You play ${name}.` : t`Opponent plays ${name}.`);
    } else if (e.event === "summon") {
      const name = e.card === "_token" ? t`a ${e.attack}/${e.health}` : pool.get(e.card).name;
      names.set(e.unit, e.card === "_token" ? t`the ${e.attack}/${e.health}` : name);
      if (played !== e.card)
        said.push(
          side === "us"
            ? t`${start(name)} appears on your side.`
            : t`${start(name)} appears on the enemy side.`,
        );
      played = undefined;
    } else if (e.event === "strike") {
      said.push(t`${actor(e.attacker)} attacks ${target(e.target)}.`);
      struck = e.target.hero ? 1 : 2;
    } else if (e.event === "hit") {
      if (struck) struck--;
      else said.push(t`${actor(e.target)} takes ${e.amount}.`);
    } else if (e.event === "power")
      said.push(side === "us" ? t`You use the hero power.` : t`Opponent uses the hero power.`);
    else if (e.event === "death") said.push(t`${actor({ minion: e.unit })} dies.`);
    else if (e.event === "steal") said.push(t`${actor(e.target)} loses ${e.amount}.`);
    else if (e.event === "break") said.push(t`A weapon breaks.`);
    else if (e.event === "reborn") said.push(t`It comes back.`);
    else if (e.event === "revive") said.push(t`The hero survives.`);
    else if (e.event === "table") {
      for (const p of e.players)
        for (const u of p.board) if (!names.has(u.id)) names.set(u.id, pool.get(u.card).name);
      frames.push({
        ...e,
        said: said.join(" ") || (frames.length ? t`The turn ends.` : t`The starting board.`),
        side,
        turn,
      });
      said = [];
      struck = 0;
      played = undefined;
    }
  }
  return frames;
}

const endings = {
  wins: t`You win.`,
  losses: t`You lose.`,
  draws: t`Both heroes fall.`,
  open: t`The game goes on from here.`,
};

/** Step through one game. `next` fetches the following deal, `leave` returns. */
export function watch(study, { heroes, row, title, turn = 1 }, { next, leave }) {
  clearInterval(game?.timer);
  const frames = framesOf(study.pool, row.trace);
  const result = Object.keys(endings).find((k) => row[k]);
  const mine = { at: 0, timer: undefined };
  game = mine;
  const el = $("table");
  const draw = () => {
    const f = frames[mine.at];
    const end = mine.at === frames.length - 1;
    const hand = f.hand.map((id) => {
      const card = study.pool.get(id);
      return {
        card: id,
        type: card.type,
        cost: { mana: card.cost ?? 0 },
        attack: card.attack,
        health: card.health,
        tags: card.tags || [],
      };
    });
    el.innerHTML = table(study.pool, { players: f.players, hand }, heroes, {
      title: heading(f.turn ?? turn, f.side === "us" ? t`You` : t`Opponent`),
      foot: `<div class="turn-bar replay"><small>${escapeHtml(title)}</small><p class="said" aria-live="polite">${escapeHtml(f.said)}${end ? ` <b>${endings[result]}</b>` : ""}</p>
        <input type="range" min="0" max="${frames.length - 1}" value="${mine.at}" aria-label="${t`Step ${mine.at + 1} of ${frames.length}`}">
        <div class="spread"><span class="actions">
          <button type="button" class="ghost" data-go="-1" aria-label="${t`Back one step`}"${mine.at ? "" : " disabled"}>‹ ${t`Back`}</button>
          <button type="button" class="on-felt" data-go="play">${mine.timer ? t`Pause` : end ? t`Play again` : t`Play`}</button>
          <button type="button" class="ghost" data-go="1" aria-label="${t`Forward one step`}"${end ? " disabled" : ""}>${t`Next`} ›</button></span>
          <span class="actions"><button type="button" class="ghost" data-go="deal">${t`Another game`}</button>
          <button type="button" class="on-felt" data-go="leave">${t`Done`}</button></span></div></div>`,
    });
    el.querySelector("[type=range]").oninput = (event) => go(Number(event.target.value), "[type=range]");
  };
  const stop = () => {
    clearInterval(mine.timer);
    mine.timer = undefined;
  };
  const go = (at, focus) => {
    mine.at = Math.max(0, Math.min(at, frames.length - 1));
    if (mine.at === frames.length - 1) stop();
    draw();
    el.querySelector(focus)?.focus();
  };
  el.onclick = (event) => {
    const { go: to } = event.target.closest("button")?.dataset || {};
    if (!to) return;
    if (to === "play") {
      if (mine.timer) stop();
      else {
        if (mine.at === frames.length - 1) mine.at = 0;
        mine.timer = setInterval(() => {
          if (game !== mine || !el.isConnected || el.hidden) stop();
          else go(mine.at + 1, el.contains(document.activeElement) ? "[data-go=play]" : undefined);
        }, 1100);
      }
      go(mine.at, "[data-go=play]");
    } else if (to === "deal") {
      stop();
      next();
    } else if (to === "leave") {
      stop();
      leave();
    } else {
      stop();
      go(mine.at + Number(to), `[data-go="${to}"]:enabled, [data-go=play]`);
    }
  };
  draw();
}
export function stopWatching() {
  clearInterval(game?.timer);
  game = undefined;
}

/** Two decks side by side, for a matchup. */
export function drawMatchup({ study, report, q }, watchGame) {
  const { lists, pool } = study;
  const opponents = lists.opponents.filter(
    (d) => (!q.vs || d.hero === q.vs) && (!q.family || d.name === q.family),
  );
  const pile = (deck, label) => {
    const buckets = Array(8).fill(0);
    for (const id of deck.cards) buckets[Math.min(pool.get(id).cost, 7)]++;
    const ignored = deck.cards.filter((id) => pool.get(id).cover === "none").length;
    return `<div class="contender"><small>${label}</small><strong>${escapeHtml(heroName((deck !== lists.us && deck.name) || deck.hero))}</strong>
      <span>${t`${deck.cards.length} cards`}${ignored ? ` · ${t`${ignored} without their text`}` : ""}</span>
      <div class="curve" aria-label="${t`Cards by mana cost`}">${buckets
        .map(
          (n, i) => `<div title="${t`${n} cards at ${i === 7 ? "7+" : i} mana`}">
        <b style="height:${(n * 58) / Math.max(...buckets)}px"></b>${i}${i === 7 ? "+" : ""}</div>`,
        )
        .join("")}</div></div>`;
  };
  const other =
    report.opponents === 1
      ? pile(opponents[0], t`Opponent`)
      : `<div class="contender"><small>${t`Opponent pool`}</small><strong>${t`${report.opponents} decks`}</strong><span>${t`One per game`}</span></div>`;
  $("table").innerHTML =
    `${waves()}<div class="spread"><div class="table-title">${t`Matchup`}<span>${t`Whole games from the opening hand`}</span></div></div>
    <div class="matchup">${pile(lists.us, t`You`)}<i>${t`vs`}</i>${other}</div>
    <div class="decisions"><button type="button" class="on-felt" data-watch>${icon("play")}${t`Watch a game`}</button></div>`;
  $("table").onclick = (event) => {
    if (event.target.closest("[data-watch]")) watchGame();
  };
}
export { heroesOf };
