// A playable match against the crab. The engine in the worker owns the rules.
// This page draws the view it sends, offers only the moves it lists, and has
// the stagehand play back the events each move caused.
import { analysis, estimates } from "../analysis.js";
import { icon } from "../art.js";
import { critter } from "../crab.js";
import { music, play } from "../sound.js";
import { t, translate } from "../text.js";
import { escapeHtml } from "../ui.js";
import { sea } from "../water.js";
import { glyph } from "./art.js";
import { host, memory } from "./host.js";
import { glide, stagehand } from "./motion.js";

const YOU = 0;
const levels = [
  {
    name: t`Relaxed`,
    note: t`Plays on instinct. A good way to learn the cards.`,
    iterations: 40,
    nerve: 1.5, // How much its feelings may cost it.
    mood: "sleepy",
  },
  { name: t`Sharp`, note: t`Looks a few turns ahead.`, iterations: 1500, nerve: 1, mood: "smug" },
  {
    name: t`Ruthless`,
    note: t`Thinks as long as it can. Expect to lose some.`,
    iterations: 20000,
    nerve: 0.4,
    mood: "angry",
  },
];
// How it plays, whatever its mood. The engine knows them by these keys.
const styles = [
  { key: "even", name: t`Whatever wins`, note: t`Plays what it thinks is best.` },
  { key: "brawler", name: t`Brawler`, note: t`Goes for you and hopes you fall first.` },
  { key: "bouncer", name: t`Bouncer`, note: t`Throws your creatures out before they settle in.` },
];
const EFFORT = { iterations: 1000, within: 800 };
const NOISE = 0.04; // Smaller gaps than this are within the noise of the estimate.
const title = (s) => s[0].toUpperCase() + s.slice(1);
const meanings = {
  guard: t`Enemies must attack this first.`,
  shell: t`Absorbs the first damage it takes.`,
  venom: t`Destroys any unit it damages.`,
  drain: t`Damage it deals also heals your hero.`,
  rush: t`Can attack units right away.`,
  charge: t`Can attack anything right away.`,
  stealth: t`Cannot be attacked or aimed at until it attacks.`,
  flurry: t`Can attack twice each turn.`,
  regrow: t`Returns once with 1 health when it dies.`,
  rooted: t`Cannot attack.`,
  elusive: t`Spells and hero powers cannot aim at it.`,
  immune: t`Takes no damage.`,
  chill: t`Freezes whatever it damages.`,
  keen: t`Loses attack instead of durability when it hits a unit.`,
};
const extras = [
  [/\bfreeze\b/i, t`Freeze`, t`A frozen unit misses its next attack.`],
  [/\bsilence\b/i, t`Silence`, t`Removes all text, keywords and bonuses.`],
  [/\bdiscover\b/i, t`Discover`, t`Look at three cards and keep one.`],
  [/\barmor\b/i, t`Armor`, t`Absorbs damage before health does.`],
  [/\bsecret\b/i, t`Secret`, t`Stays hidden until the other side sets it off.`],
  [/\boverload\b/i, t`Overload`, t`Locks that much of your mana next turn.`],
  [/\bcombo\b/i, t`Combo`, t`Works if you played another card first this turn.`],
];
const kinds = { spell: t`Spell`, power: t`Hero power`, weapon: t`Weapon` };
const tribes = {
  crab: t`Crab`,
  beast: t`Beast`,
  demon: t`Demon`,
  dragon: t`Dragon`,
  elemental: t`Elemental`,
  mech: t`Mech`,
  murloc: t`Murloc`,
  pirate: t`Pirate`,
  totem: t`Totem`,
  undead: t`Undead`,
  ghost: t`Ghost`,
  fish: t`Fish`,
  bird: t`Bird`,
  jelly: t`Jelly`,
  leviathan: t`Leviathan`,
};
const deckArt = { claw: "crab", storm: "bolt", deep: "turtle", ghost: "ship" };

/**
 * What is played at the table. Another set of cards brings its own house: a
 * title, a place to keep its match, what its cards call the keywords, and
 * `load` to fetch the cards. `real` starts matches with the card file, and
 * `bench` adds something to the setup page.
 */
const tide = {
  title: t`Duel the crab`,
  lead: t`Build a board, protect your hero and take the crab from 30 health to zero.`,
  store: "deckapod.duel",
  words: Object.fromEntries(Object.keys(meanings).map((key) => [key, translate(title(key))])),
  leads: ["Play", "Death"].map(translate),
  second: t`You go second, with an extra card, a Pearl and 6 armor.`,
  load: (ask) => ask("duel.library"),
};

export function mount(root, { ask, house = tide }) {
  const { store } = house;
  const reminders = Object.fromEntries(
    Object.entries(meanings).map(([key, what]) => [key, [house.words[key], what]]),
  );
  const keywords = [...Object.values(house.words), ...house.leads];
  const keyword = new RegExp(`(?<!\\p{L})(?:${keywords.join("|")})(?!\\p{L})`, "gu");
  let lib, view, match, selected, best, replacing;
  let scene, rig, crab, stage, panel;
  let small = []; // The little crabs on the setup screen.
  let busy = false;
  let ended = false; // Your turn just ended, and the crab has yet to think about it.
  // Leaving a match outdates every answer still on its way from the worker.
  let round = 0;
  let dragged = false;
  let touch = false;
  root.className = "duel";
  document.body.dataset.scene = "duel";
  const $ = (selector) => root.querySelector(selector);
  const card = (id) => lib.cards[id];
  const crew = (id) => card(id).crew || "neutral";
  // What a card file prints stays in its language. The rest has ours.
  const ours = (c) => !house.real || c.ours;
  const say = (c, words) => (ours(c) ? translate(words) : words);
  const name = (c) => say(c, c.name);
  const mode = (words) => (house.real ? words : translate(words));
  const deckName = (d) => (d.own ? d.name : translate(d.name));
  const crewOf = ({ deck }) => lib.decks[deck].crew ?? lib.decks[deck].id;
  function wait(on) {
    busy = on;
    root.setAttribute("aria-busy", on);
  }

  // ── Saved match ─────────────────────────────────────────────
  // Only choices are stored. The engine replays them, so a changed card set
  // must not resume an old match.
  let print;
  const fingerprint = () => {
    if (print !== undefined) return print;
    print = 7;
    const set = { cards: lib.cards, decks: lib.decks.filter((d) => !d.own) };
    for (const c of JSON.stringify(set)) print = (Math.imul(print, 31) + c.charCodeAt(0)) | 0;
    return print;
  };
  function save(now = view) {
    try {
      if (!match || now.phase === "over") localStorage.removeItem(store);
      else {
        // A deck of your own may be gone or changed by the time you return.
        const own = match.decks.map((i) => lib.decks[i].own && lib.decks[i]);
        localStorage.setItem(store, JSON.stringify({ ...match, own, set: fingerprint() }));
      }
    } catch {
      // Private windows can refuse storage. The match still works.
    }
  }
  function saved() {
    try {
      const { own = [], ...old } = JSON.parse(localStorage.getItem(store));
      if (old.set !== fingerprint()) return undefined;
      own.forEach((deck, seat) => {
        if (!deck) return;
        const same = lib.decks.findIndex((d) => JSON.stringify(d.own) === JSON.stringify(deck.own));
        old.decks[seat] = same < 0 ? lib.decks.push({ ...deck, past: true }) - 1 : same;
      });
      return old;
    } catch {
      return undefined;
    }
  }

  // ── Cards ───────────────────────────────────────────────────
  const text = (c) => escapeHtml(say(c, c.text)).replace(keyword, "<b>$&</b>");
  const stats = (c, unit) =>
    c.kind === "unit" || c.kind === "weapon"
      ? `<span class="stat attack">${unit?.attack ?? c.attack}</span><span class="stat health${unit && unit.health < unit.max ? " hurt" : ""}">${unit?.health ?? c.health}</span>`
      : "";
  function face(id, cost = card(id).cost, unit) {
    const c = card(id);
    const change = cost < c.cost ? " less" : cost > c.cost ? " more" : "";
    const kind =
      c.kind === "unit" ? (c.tribe ? (tribes[c.tribe] ?? title(c.tribe)) : "") : (kinds[c.kind] ?? "");
    return `<span class="dcard crew-${crew(id)} kind-${c.kind}${c.cost >= 7 ? " grand" : ""}">
      <span class="art">${glyph(c.art)}</span><span class="cost${change}">${cost}</span>
      <b class="name">${escapeHtml(name(c))}</b><span class="text">${text(c)}</span>
      <small class="tribe">${kind}</small>${stats(c, unit)}<i class="shine"></i></span>`;
  }
  const spoken = (c, cost = c.cost) =>
    `${
      c.kind === "unit"
        ? t`${name(c)}, costs ${cost}, ${c.attack} attack, ${c.health} health.`
        : c.kind === "weapon"
          ? t`${name(c)}, costs ${cost}, ${c.attack} attack, ${c.health} durability.`
          : t`${name(c)}, costs ${cost}.`
    } ${say(c, c.text)}`;

  const hidden = '<span class="dcard crew-neutral hidden-card"><b>?</b></span>';

  function unit(u) {
    const c = card(u.card);
    const classes = ["piece", `crew-${crew(u.card)}`, ...u.keys];
    for (const [state, on] of Object.entries({ frozen: u.frozen, silent: u.silent, asleep: u.asleep }))
      if (on) classes.push(state);
    const state = [
      ...u.keys.map((k) => reminders[k][0]),
      u.frozen && t`Frozen`,
      u.silent && t`Silenced`,
    ].filter(Boolean);
    const badges = u.keys
      .filter((k) => !["guard", "shell", "stealth"].includes(k))
      .map((k) => reminders[k][0][0]);
    const tag = crab?.nameOf(u.id);
    const said = t`${name(c)}, ${u.attack} attack, ${u.health} health`;
    return `<button type="button" class="${classes.join(" ")}" data-id="${u.id}" data-card="${u.card}"
      aria-label="${escapeHtml([said, ...state].join(", "))}">
      <span class="body"><span class="art">${glyph(c.art)}</span></span><small class="name">${escapeHtml(name(c))}</small>
      ${badges.length ? `<span class="badges">${badges.map((b) => `<i>${b}</i>`).join("")}</span>` : ""}${stats(c, u)}
      ${tag ? `<span class="tag">${escapeHtml(tag)}</span>` : ""}</button>`;
  }

  // ── Setup ───────────────────────────────────────────────────
  function leaveTable() {
    round++;
    wait(false);
    crab?.leave();
    rig?.remove();
    for (const s of small) s.remove();
    small = [];
    rig = crab = stage = scene = panel = undefined;
    document.body.classList.remove("danger");
    music(false);
  }
  function setup(mine) {
    leaveTable();
    sea.tint("sea");
    const last = { level: 1, decks: [0, -1], ...match };
    if (mine !== undefined) last.decks = [mine, last.decks[1]];
    last.decks = last.decks.map((i, seat) => (lib.decks[i]?.past ? -seat : i));
    const old = saved();
    const power = (d) => card(d.power);
    const tile = (group, d, i, checked) => `<label class="deck crew-${d.crew}"${d.past ? " hidden" : ""}>
      <input type="radio" name="${group}" value="${i}"${checked ? " checked" : ""}>
      <span class="deck-art">${glyph(d.art)}</span><b>${escapeHtml(deckName(d))}</b><small>${escapeHtml(d.own ? d.blurb : translate(d.blurb))}</small></label>`;
    const decks = lib.decks.map((d) => ({ crew: d.id, art: deckArt[d.id] || "shell", ...d }));
    const surprise = {
      crew: "neutral",
      name: t`Surprise me`,
      blurb: t`The crab picks in secret.`,
      art: "chest",
    };
    const { you, crab: its } = memory();
    const posing = (group, { name, note, mood = "smug", key = "" }, value, checked) =>
      `<label class="deck level"><input type="radio" name="${group}" value="${value}"${checked ? " checked" : ""}><span class="level-crab" data-mood="${mood}" data-style="${key}"></span><b>${name}</b><small>${note}</small></label>`;
    root.innerHTML = `
      <div class="lounge"><div class="lounge-crab"></div><div><h1 tabindex="-1">${house.title}</h1>
        <p>${house.lead}</p>
        ${you + its ? `<p class="record">${t`You ${you}, the crab ${its}`}<small>${t`The crab disputes this.`}</small></p>` : ""}
        ${old ? `<button type="button" class="primary" data-do="resume">${t`Resume your match`}</button>` : ""}</div></div>
      <form class="duel-setup">
        <fieldset><legend>${t`Your deck`}</legend><div class="decks${decks.length > 8 ? " many" : ""}">${decks.map((d, i) => tile("mine", d, i, i === last.decks[0])).join("")}</div>
          <div class="deck-cards" id="duel-list"></div></fieldset>
        <fieldset><legend>${t`The crab’s deck`}</legend><div class="decks slim">${[
          [surprise, -1],
          ...decks.map((d, i) => [d, i]),
        ]
          .map(([d, i]) => tile("theirs", d, i, i === last.decks[1]))
          .join("")}</div></fieldset>
        <fieldset><legend>${t`The crab’s mood`}</legend><div class="levels">${levels
          .map((l, i) => posing("level", l, i, i === last.level))
          .join("")}</div>
          <label class="inline cheats"><input type="checkbox" name="cheats"${last.cheats === false ? "" : " checked"}>
            ${t`It may cheat once, when it is losing. Click the card to catch it.`}</label></fieldset>
        <fieldset><legend>${t`The crab’s style`}</legend><div class="levels">${styles
          .map((s) => posing("style", s, s.key, s.key === (last.style ?? "even")))
          .join("")}</div></fieldset>
        <button type="submit" class="primary huge"${decks.some((d) => !d.past) ? "" : " disabled"}>${t`Deal the cards`}</button>
      </form>`;
    house.bench?.($("form"), lib, setup);
    small = [
      critter($(".lounge-crab"), { cards: 3 }),
      ...[...root.querySelectorAll(".level-crab")].map((el) => {
        const crab = critter(el, { cards: 0, mood: el.dataset.mood });
        crab.temper(el.dataset.style);
        return crab;
      }),
    ];
    const form = $("form");
    const dress = () => {
      const theirs = lib.decks[form.elements.theirs.value];
      const its = theirs?.crew ?? theirs?.id;
      small[0].wear(its);
      small[0].temper(form.elements.style.value);
      sea.tint(its ?? "sea");
    };
    const list = () => {
      const d = lib.decks[form.elements.mine?.value];
      if (!d) return;
      $("#duel-list").innerHTML =
        `<p><b>${escapeHtml(name(power(d)))}</b> ${escapeHtml(say(power(d), power(d).text))} ${
          house.real
            ? t`${power(d).cost} mana, once a turn.`
            : t`Hero power, ${power(d).cost} mana, once a turn.`
        }</p>
        <details><summary>${t`All ${d.cards.reduce((sum, [, n]) => sum + n, 0)} cards`}</summary><div class="spread-cards">${d.cards
          .map(
            ([id, n]) =>
              `<span class="copy">${face(id)}<small>${n === 1 ? t`One copy` : t`${n} copies`}</small></span>`,
          )
          .join("")}</div></details>`;
    };
    form.onchange = (e) => {
      if (e.target.name === "mine") list();
      if (e.target.name === "theirs" || e.target.name === "style") {
        dress();
        small[0].gesture("nod");
      }
      const poses = [...form.querySelectorAll(".level input")];
      if (poses.includes(e.target)) small[poses.indexOf(e.target) + 1].gesture("jump");
    };
    form.onsubmit = (e) => {
      e.preventDefault();
      const theirs = Number(form.elements.theirs.value);
      const open = lib.decks.flatMap((d, i) => (d.past ? [] : i));
      const random = open[Math.floor(Math.random() * open.length)];
      begin({
        decks: [Number(form.elements.mine.value), theirs < 0 ? random : theirs],
        level: Number(form.elements.level.value),
        cheats: form.elements.cheats.checked,
        style: form.elements.style.value,
        seed: Math.floor(Math.random() * 2 ** 32),
        moves: [],
      });
    };
    list();
    dress();
  }

  async function begin(next) {
    const now = ++round;
    try {
      const { seed, moves, style } = next;
      const decks = next.decks.map((i) => (lib.decks[i].own ? { ...lib.decks[i].own, index: i } : i));
      const start = await ask("duel.start", { setup: { decks, seed, moves, style }, cards: house.real });
      if (now !== round) return;
      leaveTable();
      view = start;
      match = next;
      match.diary ??= { staff: {}, mourned: [], log: [] };
      selected = best = undefined;
      replacing = new Set();
      save();
      sit();
      render();
      scrollTo(0, 0);
      $("h1").focus({ preventScroll: true });
      for (const { step, title, id, text, kind } of match.diary.log)
        if (id) panel.recall(text, { title, rank: () => rank(step) }, id);
        else panel.note(text, kind);
      crab.open(view, moves.length > 0);
      music(true, 0.3);
      await turn();
    } catch (e) {
      fail(e, now);
    }
  }
  function fail(e, now = round) {
    if (now !== round) return;
    match = undefined;
    save();
    leaveTable();
    root.innerHTML = `<h1 tabindex="-1">${house.title}</h1><p class="error" role="alert">${t`The match stopped.`} ${escapeHtml(e.message)}</p>
      <button type="button" class="btn" data-do="setup">${t`Start again`}</button>`;
  }

  // Set the table once. A match only ever changes what lies on it.
  function sit() {
    const its = crewOf(view.crab);
    sea.tint(its);
    root.innerHTML = `<div class="den">
      <div class="den-bar"><h1 tabindex="-1">${house.title}</h1><button type="button" class="chip" data-do="setup">${icon("reset")}<span>${t`New match`}</span></button></div>
      <div class="scene">
        <div class="far">
          <div class="plaque theirs" data-life="1"></div>
          <button type="button" class="foe" data-id="h1"><span class="rig"></span></button>
          <p class="bubble" role="status"></p>
          <div class="pile" data-pile="1"></div>
        </div>
        <div class="mat"><i class="rim"></i>
          <div class="shelf" data-row="1"></div>
          <div class="middle"><span class="say" role="status"></span></div>
          <div class="shelf" data-row="0"></div>
          <button type="button" class="end" data-do="end"><b>${t`End turn`}</b></button>
          <div class="talk" hidden></div>
        </div>
        <div class="near">
          <div class="home"><div class="plaque ours" data-life="0"></div><div class="power-slot"></div></div>
          <div class="grip" data-row="hand"></div>
          <div class="pile" data-pile="0"></div>
        </div>
        <svg class="arrow" aria-hidden="true"><path class="shaft"/><path class="head" d="M0-15 26 0 0 15 6 0Z"/></svg>
        <div class="peek" hidden></div>
      </div>
      <section aria-label="${t`Analysis`}"></section></div>`;
    scene = $(".scene");
    rig = critter($(".rig"), { cards: view.crab.hand.length, hat: its });
    crab = host($(".foe"), rig, $(".bubble"), {
      lib,
      hat: its,
      diary: match.diary,
      style: match.style,
      find: (id) => scene.querySelector(`[data-id="${id}"]`),
    });
    stage = stagehand(scene, {
      rig,
      lib: card,
      make: { card: (id) => (id === null ? hidden : face(id)), unit },
      cocky: () => crab.cocky,
    });
    panel = analysis($("section"), {
      flow: true,
      shown(ranking) {
        best = ranking?.rows[0].move.action;
        mark();
      },
      peeked: () => crab.asked(),
    });
  }

  // ── Words ───────────────────────────────────────────────────
  const named = (to) => {
    if (to.card !== null)
      return escapeHtml(
        crab.nameOf(to.id) ? `${name(card(to.card))} (${crab.nameOf(to.id)})` : name(card(to.card)),
      );
    return to.seat === YOU ? t`your hero` : t`the crab`;
  };
  // What a move is called, as markup.
  function phrase(a) {
    if (!a) return t`A choice`;
    const what = a.card !== undefined && a.card !== null ? `<b>${escapeHtml(name(card(a.card)))}</b>` : "";
    switch (a.type) {
      case "play":
      case "power":
        return a.to ? t`${what} on ${named(a.to)}` : what;
      case "attack":
        return t`${`<b>${named(a.from)}</b>`} attacks ${named(a.to)}`;
      case "pick":
        return t`Choose ${a.mode ? escapeHtml(mode(a.mode)) : a.to ? named(a.to) : what}`;
      case "keep":
        return t`Opening hand`;
      default:
        return t`End turn`;
    }
  }
  // List what happened beside the table, and in the match for later.
  function note(text, kind) {
    panel.note(text, kind);
    match.diary.log.push({ text, kind });
  }
  function record({ seat, action, events }) {
    const fell = events.filter((e) => e.event === "death");
    if (seat === YOU) {
      if (panel.deciding) {
        const text = phrase(action);
        match.diary.log.push({
          step: match.moves.length - 1,
          title: t`Turn ${view.turn}`,
          id: action.id,
          text,
        });
        panel.played(action.id, text);
      }
    } else if (view.phase !== "opening" && action?.type !== "end")
      note(
        action
          ? phrase(action)
          : events.some((e) => e.event === "hide")
            ? t`The crab laid a secret`
            : t`The crab made a secret choice`,
      );
    if (fell.length)
      note(t`Fallen: ${fell.map((e) => named({ id: e.unit, card: e.card })).join(", ")}`, "fell");
    for (const e of events) {
      if (e.event === "reveal") note(t`Secret: ${`<b>${escapeHtml(name(card(e.card)))}</b>`}`);
      if (e.event === "burn" && e.card !== null)
        note(t`Hand full. ${escapeHtml(name(card(e.card)))} is lost`, "fell");
      if (e.event === "turn") note(e.seat === YOU ? t`Your turn` : t`The crab’s turn`, "turn");
    }
  }

  // ── Table ───────────────────────────────────────────────────
  const sources = () => {
    const can = new Set();
    for (const a of view.actions) {
      if (a.type === "play") can.add(`c${a.hand}`);
      if (a.type === "attack") can.add(a.from.id);
      if (a.type === "power") can.add("power");
    }
    return can;
  };
  const from = (source) =>
    view.actions.filter((a) =>
      source === "power"
        ? a.type === "power"
        : source[0] === "c"
          ? a.type === "play" && a.hand === Number(source.slice(1))
          : a.type === "attack" && a.from.id === source,
    );

  // Reuse what is already on the table, so that nothing flickers or loses the
  // pointer. Each item has a key and its markup.
  function lay(row, items) {
    const old = new Map([...row.children].map((el) => [el.dataset.key, el]));
    items.forEach(({ key, html }, i) => {
      let el = old.get(key);
      old.delete(key);
      if (!el) {
        el = document.createElement("span");
        el.className = "seat";
        el.dataset.key = key;
      }
      if (el.drawn !== html) {
        el.innerHTML = html;
        el.drawn = html;
      }
      if (row.children[i] !== el) row.insertBefore(el, row.children[i] ?? null);
    });
    for (const el of old.values()) el.remove();
  }
  function slot(selector, html) {
    const el = $(selector);
    if (el.drawn === html) return;
    el.innerHTML = html;
    el.drawn = html;
  }
  // The stagehand changes the table by hand, so draw everything again after it.
  function forget() {
    for (const el of scene.querySelectorAll(".seat, [data-life]")) el.drawn = undefined;
  }

  const life = (
    p,
  ) => `<span class="heart${p.frozen ? " frozen" : ""}"><svg viewBox="0 0 64 60" aria-hidden="true"><path d="M32 56 8 33C-4 20 4 4 18 4c7 0 12 4 14 9 2-5 7-9 14-9 14 0 22 16 10 29Z"/></svg><b>${Math.max(0, p.health)}</b></span>
    ${p.armor ? `<span class="armor"><b>${p.armor}</b></span>` : ""}`;
  const mana = (p) => {
    const total = Math.max(p.crystals, p.mana);
    const state = (i) => (i < p.mana ? "full" : i >= total - p.locked ? "locked" : "");
    const said = [
      t`${p.mana} of ${p.crystals} mana`,
      p.locked && t`${p.locked} locked`,
      p.owed && t`${p.owed} locked next turn`,
    ];
    return `<span class="mana" role="img" aria-label="${said.filter(Boolean).join(", ")}">${Array.from({ length: total }, (_, i) => `<i class="${state(i)}"></i>`).join("")}<b>${p.mana}/${p.crystals}</b>${p.owed ? `<small title="${t`${p.owed} locked next turn`}">−${p.owed}</small>` : ""}</span>`;
  };
  // What a hero carries: a weapon, or bare claws for a turn, and secrets.
  const arms = (p, yours) => {
    const w = p.weapon;
    const weapon = w
      ? `<button type="button" class="weapon" data-card="${w.card}" aria-label="${escapeHtml(t`${name(card(w.card))}, ${w.attack} attack, ${w.durability} durability`)}"><span class="art">${glyph(card(w.card).art)}</span><span class="stat attack">${yours ? Math.max(p.attack, w.attack) : w.attack}</span><span class="stat health">${w.durability}</span></button>`
      : p.attack
        ? `<span class="weapon bare" role="img" aria-label="${t`${p.attack} attack this turn`}"><span class="art">${glyph("claw")}</span><span class="stat attack">${p.attack}</span></span>`
        : "";
    const secrets = p.secrets.map((id) =>
      id === null
        ? `<span class="secret" role="img" aria-label="${t`A secret of the crab`}">?</span>`
        : `<button type="button" class="secret" data-card="${id}" aria-label="${t`Your secret:`} ${escapeHtml(spoken(card(id)))}">?</button>`,
    );
    return `<span class="arms">${weapon}${secrets.length ? `<span class="secrets">${secrets.join("")}</span>` : ""}</span>`;
  };
  const pile = (n) =>
    `<span class="stack" style="--deep:${Math.min(8, Math.ceil(n / 3))}">${n ? "<i></i>" : ""}</span><small>${t`${n} left`}</small>`;

  // Decisions made on the table itself: the opening hand, a choice, the end.
  function decision(yours) {
    const { phase, outcome } = view;
    if (phase === "over") {
      const won = outcome.won === YOU;
      const head = outcome === "draw" ? t`A draw` : won ? t`You win!` : t`The House wins`;
      const gone = crab.mourned();
      const last = gone.slice(-6);
      const rest = gone.length - last.length;
      return `<div class="finale ${won ? "won" : "lost"}"><h2>${head}</h2>
        ${gone.length ? `<p class="grave">${t`In loving memory of`} <b>${escapeHtml(last.join(", "))}</b>${rest ? ` ${t`and ${rest} more`}` : ""}</p>` : ""}
        <div class="buttons"><button type="button" class="primary" data-do="again">${t`Rematch`}</button>
        <button type="button" class="btn" data-do="setup">${t`Change decks`}</button></div></div>`;
    }
    if (yours && phase === "opening") {
      const n = replacing.size;
      const first = view.side === YOU && view.you.hand.length === 3;
      return `<h2>${t`Your opening hand`}</h2><p>${t`Tap the cards you want to replace.`} ${first ? t`You go first.` : house.second}</p>
        <div class="offer">${view.you.hand.map((h, i) => `<button type="button" data-swap="${i}" aria-pressed="${replacing.has(i)}" aria-label="${escapeHtml(spoken(card(h.card)))}">${face(h.card)}</button>`).join("")}</div>
        <div class="buttons"><button type="button" class="primary" data-do="keep">${n ? t`Replace ${n}` : t`Keep them all`}</button></div>`;
    }
    if (yours && phase === "choice")
      return `<h2>${t`Choose one`}</h2><div class="offer">${view.actions
        .map((a) =>
          a.mode
            ? `<button type="button" class="btn mode" data-act="${a.index}">${escapeHtml(mode(a.mode))}<small>${escapeHtml(mode(a.text))}</small></button>`
            : a.to
              ? `<button type="button" class="btn mode" data-act="${a.index}">${named(a.to)}</button>`
              : `<button type="button" data-act="${a.index}" aria-label="${escapeHtml(spoken(card(a.card)))}">${face(a.card)}</button>`,
        )
        .join("")}</div>`;
    return "";
  }

  function draw() {
    view.actions.forEach((a, i) => {
      a.index = i;
    });
    const yours = view.actor === YOU && !busy;
    const { you, crab: its } = view;
    const power = card(you.power);
    slot(
      ".theirs",
      `${life(its)}${arms(its)}${mana(its)}<small class="who">${escapeHtml(deckName(lib.decks[its.deck]))}</small>`,
    );
    slot(
      ".ours",
      `<button type="button" class="medal crew-${crewOf(you)}" data-id="h0" aria-label="${t`You, ${you.health} health, ${you.armor} armor`}">${glyph("captain")}</button>${life(you)}${arms(you, true)}${mana(you)}`,
    );
    $(".foe").setAttribute(
      "aria-label",
      t`The crab, ${its.health} health, ${its.armor} armor, ${its.hand.length} cards in its hand`,
    );
    slot('[data-pile="1"]', pile(its.left));
    slot('[data-pile="0"]', pile(you.left));
    slot(
      ".power-slot",
      `<button type="button" class="power crew-${crewOf(you)}" data-power="1" data-card="${you.power}" aria-label="${t`Hero power:`} ${escapeHtml(spoken(power))}"${you.powered ? " data-used" : ""}><span>${glyph(power.art)}</span><b>${power.cost}</b></button>`,
    );
    for (const [seat, side] of [
      [1, its],
      [0, you],
    ])
      lay(
        $(`.shelf[data-row="${seat}"]`),
        side.board.map((u) => ({ key: u.id, html: unit(u) })),
      );
    const copies = {};
    lay(
      $(".grip"),
      view.phase === "opening"
        ? []
        : you.hand.map((h) => {
            copies[h.card] = (copies[h.card] ?? 0) + 1;
            return {
              key: `${h.card}.${copies[h.card]}`,
              html: `<button type="button" class="grip-card" data-hand data-card="${h.card}" data-cost="${h.cost}" aria-label="${escapeHtml(spoken(card(h.card), h.cost))}">${face(h.card, h.cost)}</button>`,
            };
          }),
    );
    const talk = decision(yours);
    slot(".talk", talk);
    $(".talk").hidden = !talk;
    $(".mat").classList.toggle("covered", Boolean(talk));
    rig.hold(view.phase === "over" && view.outcome.won === YOU ? 0 : its.hand.length);
    const low = you.health > 0 && you.health <= 8 && view.phase !== "over";
    document.body.classList.toggle("danger", low);
    mark();
  }
  // Everything that depends on the pointer or the analysis is only a class.
  function mark() {
    if (!scene) return;
    const yours = view.actor === YOU && !busy;
    const can = yours ? sources() : new Set();
    const options = yours && selected ? from(selected) : [];
    const aim = new Set(options.map((a) => a.to?.id));
    const good =
      yours && best
        ? new Set([best.to?.id, best.from?.id, best.type === "play" && `c${best.hand}`, best.type])
        : new Set();
    const grip = [...scene.querySelectorAll("[data-hand]")];
    grip.forEach((el, i) => {
      el.dataset.hand = i;
      el.parentElement.style.setProperty("--o", i - (grip.length - 1) / 2);
    });
    $(".grip").style.setProperty("--n", grip.length);
    for (const el of scene.querySelectorAll("[data-hand], [data-id], [data-power]")) {
      const id = el.dataset.hand !== undefined ? `c${el.dataset.hand}` : (el.dataset.id ?? "power");
      el.classList.toggle("can", can.has(id));
      el.classList.toggle("aim", aim.has(id));
      el.classList.toggle("selected", selected === id);
      el.classList.toggle("hinted", good.has(id));
    }
    const main = view.phase === "main";
    const idle = yours && main && view.actions.length === 1;
    const end = $(".end");
    end.disabled = !yours || !main;
    end.classList.toggle("ready", idle);
    end.classList.toggle("hinted", good.has("end"));
    $(".mat").classList.toggle(
      "aiming",
      options.some((a) => a.to),
    );
    const say = !main
      ? ""
      : !yours
        ? view.actor === 1
          ? `<span class="thinking">${t`The crab is thinking`}<i></i><i></i><i></i></span>`
          : ""
        : selected
          ? options[0]?.to
            ? touch
              ? t`Pick a glowing target.`
              : t`Pick a glowing target. Escape cancels.`
            : t`Tap again to play it.`
          : idle
            ? t`Nothing left to do this turn.`
            : "";
    slot(".say", say);
  }
  function render() {
    const focus = root.contains(document.activeElement)
      ? ["id", "hand", "do", "power"].map((k) => [k, document.activeElement.dataset[k]]).find(([, v]) => v)
      : undefined;
    glide(scene, draw);
    if (focus && !root.contains(document.activeElement))
      root.querySelector(`[data-${focus[0]}="${focus[1]}"]`)?.focus({ preventScroll: true });
  }

  // ── A closer look ───────────────────────────────────────────
  // The card beside whatever the pointer rests on.
  let looking;
  function peek(el) {
    clearTimeout(looking);
    const box = $(".peek");
    if (!box) return;
    const id = el?.dataset.card;
    if (id === undefined || drag) {
      box.hidden = true;
      return;
    }
    looking = setTimeout(
      () => {
        if (!el.isConnected || drag) return;
        const c = card(id);
        const inHand = el.dataset.hand !== undefined;
        const u = [...view.you.board, ...view.crab.board].find((x) => x.id === el.dataset.id);
        const keys = new Set(u ? u.keys : c.keys);
        const charms = u?.charms.map((charm) => escapeHtml(house.real ? charm : translate(charm))).join(", ");
        const terms = [...keys].map((k) => reminders[k]);
        for (const [test, word, what] of extras) if (test.test(c.text)) terms.push([word, what]);
        for (const [k, term] of Object.entries(reminders))
          if (!keys.has(k) && new RegExp(`\\b${house.terms?.[k] ?? title(k)}\\b`).test(c.text))
            terms.push(term);
        if (u?.frozen) terms.push([t`Frozen`, t`Misses its next attack.`]);
        if (u?.silent) terms.push([t`Silenced`, t`Its text no longer applies.`]);
        if (c.unread) terms.push([t`Not played`, escapeHtml(c.unread)]);
        box.hidden = true;
        if (inHand && !terms.length) return;
        const tag = u && crab.nameOf(u.id);
        box.innerHTML = `${inHand ? "" : face(id, undefined, u)}${tag ? `<p>${t`Goes by ${escapeHtml(tag)}`}</p>` : ""}${charms ? `<p>${t`With ${charms}`}</p>` : ""}${terms.length ? `<dl>${terms.map(([k, v]) => `<div><dt>${k}</dt><dd>${v}</dd></div>`).join("")}</dl>` : ""}`;
        box.hidden = false;
        const [a, b] = [el.getBoundingClientRect(), scene.getBoundingClientRect()];
        const [w, h] = [box.offsetWidth, box.offsetHeight];
        const gap = inHand ? 54 : 14;
        const right = a.right - b.x + gap;
        box.style.left = `${right + w < b.width ? right : Math.max(0, a.x - b.x - w - gap)}px`;
        box.style.top = `${Math.max(0, Math.min(b.height - h - 4, a.y - b.y + a.height / 2 - h / (inHand ? 1 : 2)))}px`;
      },
      el.dataset.hand !== undefined ? 350 : 220,
    );
  }

  // ── Playing ─────────────────────────────────────────────────
  async function rank(step) {
    const { moves } = await ask("duel.rank", { step, ...EFFORT });
    // The place in the line is listed only where it can matter.
    const places = new Map();
    for (const { action: a } of moves)
      if (a.type === "play") places.set(a.card, (places.get(a.card) ?? new Set()).add(a.at));
    const label = ({ action: a }) =>
      places.get(a.card)?.size > 1 ? t`${phrase(a)}, place ${a.at + 1}` : phrase(a);
    return estimates(moves, { label, noise: NOISE });
  }
  // Put your decision up beside the table.
  function decide() {
    if (view.phase === "opening") return panel.pause(t`The analysis starts after the opening hand.`);
    const step = match.moves.length;
    panel.decide({
      title: t`Turn ${view.turn}`,
      acts: {
        play: {
          label: t`Play this`,
          before: true,
          run: (id) => act(view.actions.find((a) => a.id === id)?.index),
        },
      },
      rank: () => rank(step),
    });
  }
  async function show(step) {
    const now = round;
    const before = view;
    match.moves.push(step.index);
    selected = best = undefined;
    peek();
    for (const el of scene.querySelectorAll(".leaving-hand")) el.classList.remove("leaving-hand");
    if (step.seat === YOU && step.action?.type === "play")
      scene.querySelector(`[data-hand="${step.action.hand}"]`)?.classList.add("leaving-hand");
    record(step);
    mark();
    save(step.view);
    crab.brace(step);
    await stage.perform(step);
    if (now !== round) return;
    view = step.view;
    if (view.phase !== "over") crab.react(step, before);
    save();
    forget();
    const { odds = 0.5 } = view;
    music(view.phase !== "over", 0.25 + Math.abs(odds - 0.5) + (view.turn > 10 ? 0.2 : 0));
    if (view.phase === "over") end();
  }
  function end() {
    const { outcome } = view;
    const winner = outcome === "draw" ? "" : outcome.won === YOU ? "you" : "crab";
    const cheated = match.diary.cheat === "free";
    if (cheated) note(t`The crab had helped itself to an extra card`, "fell");
    crab.finish(winner, cheated);
    panel.finish();
    play(winner === "you" ? "win" : "lose");
    if (winner === "you") {
      sea.tint("victory");
      sea.confetti();
      setTimeout(sea.confetti, 900);
    } else if (winner) {
      sea.tint("danger");
      sea.rain("♦", "#ff4b33");
    }
  }
  // Once a match, a crab that is losing helps itself to a card. The engine takes
  // it back if you catch it in time.
  async function cheat() {
    const now = round;
    let step;
    try {
      step = await ask("duel.cheat");
    } catch {
      return; // There was nothing to take.
    }
    if (now !== round) return;
    match.moves.push(step.index);
    match.diary.cheat = "free";
    save();
    const caught = await crab.sneak();
    if (now !== round) return;
    if (caught) {
      match.moves.pop();
      match.diary.cheat = "caught";
      view = await ask("duel.caught");
      if (now !== round) return;
      note(t`You caught the crab with an extra card`, "fell");
      await new Promise((resolve) => setTimeout(resolve, 1500));
    } else ({ view } = step);
    if (now !== round) return;
    save();
    render();
  }
  async function turn() {
    const now = round;
    const theirs = view.actor === 1;
    while (view.actor === 1) {
      wait(true);
      render();
      if (view.phase !== "opening") crab.think();
      if (ended) {
        ended = false;
        crab.reflect(await ask("duel.recap", {}));
        if (now !== round) return;
      }
      if (match.cheats && !match.diary.cheat && view.phase === "main" && crab.tempted) {
        await cheat();
        if (now !== round) return;
        crab.think();
      }
      // Nobody decides in no time at all.
      const { iterations, nerve } = levels[match.level];
      const [step] = await Promise.all([
        ask("duel.respond", { iterations, lean: crab.temper(nerve) }),
        new Promise((resolve) => setTimeout(resolve, view.phase === "opening" ? 0 : 550)),
      ]);
      if (now !== round) return;
      await crab.decide(step.thought);
      if (now !== round) return;
      await show(step);
      if (now !== round) return;
    }
    wait(false);
    render();
    if (view.actor !== YOU) return;
    decide();
    crab.wait(view, theirs);
  }
  async function act(index) {
    if (busy || view.actor !== YOU || index === undefined) return;
    crab.eye();
    wait(true);
    const now = round;
    try {
      const step = await ask("duel.act", { index });
      if (now !== round) return;
      ended = step.action?.type === "end" && step.view.actor === 1;
      await show(step);
      if (now !== round) return;
      await turn();
    } catch (e) {
      fail(e, now);
    }
  }
  function choose(source) {
    const options = from(source);
    if (!options.length) {
      selected = undefined;
      return mark();
    }
    if (selected === source) {
      // A second click plays anything that needs no target.
      selected = undefined;
      return options[0].to ? mark() : act(options[0].index);
    }
    // Cards overlap on a phone, so a first tap only lifts one to read it.
    if (!options[0].to && !touch) return act(options[0].index);
    selected = source;
    if (!touch) peek();
    mark();
  }
  function aimAt(id) {
    const action = selected && from(selected).find((a) => a.to?.id === id);
    if (action) act(action.index);
    return Boolean(action);
  }

  // The crab keeps an eye on what you hold, and on what you hold it over.
  function follow(el) {
    if (busy || view?.actor !== YOU || view.phase !== "main") return;
    const aim = selected && el?.closest(".aim")?.dataset.id;
    crab.eye(aim || (selected || drag?.live || el?.closest("[data-hand]") ? "card" : undefined));
  }

  // ── Input ───────────────────────────────────────────────────
  const commands = {
    setup() {
      setup();
      $("h1").focus({ preventScroll: true });
    },
    resume: () => begin(saved()),
    again: () => begin({ ...match, seed: Math.floor(Math.random() * 2 ** 32), moves: [], diary: undefined }),
    end() {
      act(view.actions.find((a) => a.type === "end")?.index);
    },
    keep() {
      let mask = 0;
      for (let i = 0; i < view.you.hand.length; i++) if (!replacing.has(i)) mask |= 1 << i;
      act(view.actions.find((a) => a.mask === mask).index);
    },
  };
  root.onclick = (e) => {
    if (dragged) {
      dragged = false;
      return;
    }
    const el = e.target.closest("button");
    if (!el || el.disabled || el.closest(".analysis")) return;
    const { do: command, act: index, swap, hand, id, power } = el.dataset;
    if (command) return commands[command]();
    if (!view || !scene) return;
    if (id === "h1" && !(selected && !busy)) return crab.poke();
    if (busy) return;
    if (index) return act(Number(index));
    if (swap) {
      const i = Number(swap);
      if (!replacing.delete(i)) replacing.add(i);
      el.setAttribute("aria-pressed", replacing.has(i));
      const n = replacing.size;
      $("[data-do=keep]").textContent = n ? t`Replace ${n}` : t`Keep them all`;
      return;
    }
    if (touch) peek(el);
    if (view.actor !== YOU || view.phase !== "main") return;
    if (hand) return choose(`c${hand}`);
    if (power) return choose("power");
    if (id && !aimAt(id)) choose(id);
  };
  let over;
  root.onpointerover = (e) => {
    if (e.pointerType !== "mouse" || !scene) return;
    const el = e.target.closest("[data-card]");
    if (el !== over) {
      over = el;
      // Nothing may cover the target while you aim.
      if (!drag) peek(selected ? undefined : el);
    }
    if (!drag?.live) follow(e.target);
  };
  root.onfocusin = (e) => {
    if (e.target.dataset?.card && scene && e.target.matches(":focus-visible")) peek(e.target);
  };
  root.onfocusout = () => scene && peek();

  let drag;
  root.onpointerdown = (e) => {
    dragged = false;
    touch = e.pointerType === "touch";
    if (busy && stage) stage.hasten();
    if (busy || e.button || touch || view?.phase !== "main" || view.actor !== YOU || !scene) return;
    const el = e.target.closest("[data-hand],[data-id],[data-power]");
    if (!el) return;
    const source = el.dataset.hand ? `c${el.dataset.hand}` : (el.dataset.id ?? "power");
    const options = from(source);
    if (options.length)
      drag = { source, el, x: e.clientX, y: e.clientY, at: e.clientX, tilt: 0, options, live: false };
  };
  function point(e) {
    const { el, options } = drag;
    if (!options[0].to) {
      // A held card swings behind the hand that moves it.
      drag.tilt = drag.tilt * 0.8 + Math.max(-24, Math.min(24, (e.clientX - drag.at) * 1.6)) * 0.2;
      drag.at = e.clientX;
      el.style.translate = `${e.clientX - drag.x}px ${e.clientY - drag.y}px`;
      el.style.setProperty("--swing", `${drag.tilt}deg`);
      return;
    }
    const box = scene.getBoundingClientRect();
    const start = el.getBoundingClientRect();
    const [x, y] = [start.x + start.width / 2 - box.x, start.y + start.height / 3 - box.y];
    const [tx, ty] = [e.clientX - box.x, e.clientY - box.y];
    const [mx, my] = [(x + tx) / 2, Math.min(y, ty) - 40];
    $(".arrow .shaft").setAttribute("d", `M${x} ${y}Q${mx} ${my} ${tx} ${ty}`);
    const angle = (Math.atan2(ty - my, tx - mx) * 180) / Math.PI;
    $(".arrow .head").setAttribute("transform", `translate(${tx} ${ty}) rotate(${angle}) translate(-18 0)`);
  }
  root.onpointermove = (e) => {
    const hovered = e.target.closest?.(".grip-card, .offer button");
    if (hovered && !drag) {
      const box = hovered.getBoundingClientRect();
      hovered.style.setProperty("--rx", ((e.clientX - box.x) / box.width - 0.5).toFixed(3));
      hovered.style.setProperty("--ry", ((e.clientY - box.y) / box.height - 0.5).toFixed(3));
    }
    if (!drag) return;
    if (!drag.live) {
      if (Math.hypot(e.clientX - drag.x, e.clientY - drag.y) < 8) return;
      drag.live = true;
      peek();
      selected = drag.options[0].to ? drag.source : undefined;
      scene.classList.add("dragging", drag.options[0].to ? "aims" : "carries");
      drag.el.classList.add("held");
      mark();
    }
    point(e);
    follow(document.elementFromPoint(e.clientX, e.clientY));
  };
  function release() {
    if (!drag) return;
    drag.el.classList.remove("held");
    drag.el.style.translate = "";
    scene?.classList.remove("dragging", "aims", "carries");
    drag = undefined;
  }
  const letGo = (e) => {
    const { live, options, y } = drag ?? {};
    if (!live) {
      drag = undefined;
      return;
    }
    const id = document.elementFromPoint(e.clientX, e.clientY)?.closest?.("[data-id]")?.dataset.id;
    const thrown = !options[0].to && y - e.clientY > 70;
    if (!thrown) release();
    dragged = true;
    setTimeout(() => {
      dragged = false;
    });
    if (thrown) {
      // A unit joins the line where you let go of it.
      const line = [...$('.shelf[data-row="0"]').children].map((el) => el.getBoundingClientRect());
      const at = line.filter((box) => box.x + box.width / 2 < e.clientX).length;
      act((options.find((a) => a.at === at) ?? options[0]).index);
      return release();
    }
    if (options[0].to && id && aimAt(id)) return;
    selected = undefined;
    crab?.eye();
    crab?.dither();
    mark();
  };
  const key = (e) => {
    if (e.key !== "Escape" || !(selected || drag)) return;
    selected = undefined;
    release();
    crab?.eye();
    crab?.dither();
    mark();
  };
  document.addEventListener("pointerup", letGo);
  document.addEventListener("keydown", key);

  root.innerHTML = `<h1 tabindex="-1">${house.title}</h1><p>${t`Shuffling…`}</p>`;
  house
    .load(ask)
    .then((loaded) => {
      if (round) return;
      lib = loaded;
      setup();
    })
    .catch(fail);

  return {
    unmount() {
      leaveTable();
      delete document.body.dataset.scene;
      root.removeAttribute("aria-busy");
      document.removeEventListener("pointerup", letGo);
      document.removeEventListener("keydown", key);
      sea.tint("sea");
    },
  };
}
