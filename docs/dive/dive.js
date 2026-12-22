// Deep Dive, a run down through a sunken ship with a deck that grows. The crab
// commands whatever lives there. The engine in the worker owns the rules. This
// page draws the view it sends and offers only what it lists.
import { analysis } from "../analysis.js";
import { icon, crab as portrait } from "../art.js";
import { critter } from "../crab.js";
import { glide } from "../duel/motion.js";
import { arrow, bend, beside, fan, fill, lay } from "../duel/table.js";
import { play as sound } from "../sound.js";
import { number, percent, t, translate } from "../text.js";
import { escapeHtml } from "../ui.js";
import { calm, sea } from "../water.js";
import { glyph, rooms, wreck } from "./art.js";
import { called, dress, face, intent, life, rarities, statuses, statusText, trinket } from "./cards.js";
import { creature, diver } from "./foes.js";
import { host, memory, remember } from "./host.js";
import { player } from "./motion.js";

const NOBODY = 255;
const store = "deckapod.dive";
/** How often each choice is played out for the analysis. */
const DEALS = { fight: 1500, run: 400 };
const levels = [
  { name: t`Relaxed`, note: t`Lets its creatures do as they like.`, iterations: 0, mood: "sleepy" },
  { name: t`Sharp`, note: t`Gives orders. Not always good ones.`, iterations: 25, mood: "smug" },
  {
    name: t`Ruthless`,
    note: t`Thinks every order through. Few come back up.`,
    iterations: 1000,
    mood: "angry",
  },
];
const sites = {
  fight: [t`A fight`, t`Pays pearls, and you may take a card.`],
  brute: [t`A brute`, t`A hard fight. It guards a find.`],
  pocket: [t`An air pocket`, t`Catch your breath, or sharpen a card.`],
  trader: [t`The trader`, t`Cards and finds for pearls. Takes cards off your hands, too.`],
  deal: [t`A deal`, t`The crab has an offer.`],
  chest: [t`A chest`, t`Holds a find. No catch, for once.`],
  guardian: [t`The guardian`, t`Nobody goes deeper without beating it.`],
};
const depthNames = [t`The upper deck`, t`The cabins`, t`The hold`];
const waters = ["deep", "night", "warlock"];
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
const one = { minimumFractionDigits: 1, maximumFractionDigits: 1 };

function saved() {
  try {
    return JSON.parse(localStorage.getItem(store)) || undefined;
  } catch {
    return undefined;
  }
}

export function mount(root, { ask }) {
  let lib, view, run; // `run` is { seed, level, moves, over }.
  let round = 0; // Goes up with every run. Answers for an older one are dropped.
  let busy = false;
  let look; // What you are leafing through instead of the table: "map", "deck" …
  let selected; // The place in your hand of the card you are about to play.
  let hint; // What that card would do, once it is held over somebody.
  let asked = 0;
  let lifted; // On a touch screen the first tap only lifts a card to read it.
  let best; // The move to point out, while the analysis shows it.
  let scene, stage, panel, crab, board;
  let small = []; // The little crabs on the setup screen.
  let drag;
  let dragged = false;
  let touch = false;
  root.className = "duel dive";
  document.body.dataset.scene = "duel";
  const $ = (selector) => root.querySelector(selector);
  const $$ = (selector) => [...root.querySelectorAll(selector)];
  const slot = (selector, html) => fill($(selector), html);
  const pearl = `<i class="ht-pearl" aria-hidden="true"></i>`;
  const finished = () => view.phase === "won" || view.phase === "lost";
  const yours = () => !busy && (view.phase === "turn" || view.phase === "pick");
  const does = (action) => `data-act='${JSON.stringify(action)}'`;

  function wait(on) {
    busy = on;
    root.setAttribute("aria-busy", on);
  }
  function save() {
    try {
      if (run && !run.over) localStorage.setItem(store, JSON.stringify(run));
      else localStorage.removeItem(store);
    } catch {
      // Without storage a run lasts as long as the page.
    }
  }
  function leave() {
    round++;
    wait(false);
    crab?.remove();
    for (const one of small) one.remove();
    small = [];
    scene = stage = panel = crab = selected = hint = best = look = drag = lifted = undefined;
    document.body.classList.remove("danger");
  }

  // ── Before a run ──────────────────────────────────────────────
  const lessons = [
    [
      () => glyph("compass"),
      t`Pick your way down`,
      t`Three depths, seven rooms each. Fights pay pearls and cards. The other rooms heal you, sell to you or make you an offer.`,
    ],
    [
      () => glyph("shield"),
      t`See it coming`,
      t`The crab decides what each creature does next, and you see it before you act. Three air a turn pay for your cards. Guard lasts until your next turn.`,
    ],
    [
      () => glyph("chest"),
      t`Build your deck`,
      t`Take cards that work together and leave the others. Sharpen the good ones. Finds help you in every fight.`,
    ],
  ];
  function setup() {
    leave();
    sea.tint("sea");
    const old = saved();
    const { rooms: record, won, lost, level = 1 } = memory();
    const all = lib.depths * lib.rows;
    root.innerHTML = `
      <div class="lounge"><div class="lounge-crab"></div><div><h1 tabindex="-1">${t`Deep Dive`}</h1>
        <p>${t`A sunken ship, three decks deep. Everything that lives in it takes orders from the crab. At the bottom sits the crab itself.`}</p>
        ${
          won + lost
            ? `<p class="record">${won ? t`You beat the crab ${won} times in ${won + lost} dives` : t`Your deepest dive: room ${record} of ${all}`}<small>${t`The crab disputes this.`}</small></p>`
            : ""
        }
        ${old ? `<button type="button" class="primary" data-do="resume">${t`Resume your dive`}</button>` : ""}</div></div>
      <form class="duel-setup">
        <fieldset><legend>${t`The crab’s mood`}</legend><div class="levels">${levels
          .map(
            ({ name, note, mood }, i) => `<label class="deck level">
              <input type="radio" name="level" value="${i}"${i === (old?.level ?? level) ? " checked" : ""}>
              <span class="level-crab" data-mood="${mood}"></span><b>${name}</b><small>${note}</small></label>`,
          )
          .join("")}</div></fieldset>
        <button type="submit" class="primary huge">${t`Dive`}</button>
      </form>
      <div class="ht-lessons dd-lessons">${lessons.map(([art, title, text]) => `<div><span class="ht-lesson-art">${art()}</span><b>${title}</b><p>${text}</p></div>`).join("")}</div>`;
    small = [
      critter($(".lounge-crab"), { cards: 0, hat: "captain" }),
      ...$$(".level-crab").map((el) => critter(el, { cards: 0, mood: el.dataset.mood })),
    ];
    const form = $("form");
    form.onchange = ({ target }) => small[Number(target.value) + 1].gesture("jump");
    form.onsubmit = (e) => {
      e.preventDefault();
      const picked = Number(form.elements.level.value);
      remember({ level: picked });
      begin({ seed: Math.floor(Math.random() * 2 ** 32), level: picked, moves: [] });
    };
  }

  async function begin(next) {
    leave();
    const now = round;
    try {
      const { seed, moves } = next;
      const start = await ask("dive.start", { seed, moves });
      if (now !== round) return;
      ({ view } = start);
      run = next;
      save();
      sit();
      recall(start.story);
      render();
      if (innerWidth > 720) scrollTo(0, 0);
      $("h1").focus({ preventScroll: true });
      crab.open(view, { fresh: !moves.length, level: run.level });
      await settle(now);
    } catch (e) {
      fail(e, now);
    }
  }
  function fail(e, now = round) {
    if (now !== round) return;
    leave();
    run = undefined;
    save();
    root.innerHTML = `<h1 tabindex="-1">${t`Deep Dive`}</h1><p class="error" role="alert">${t`The dive stopped.`} ${escapeHtml(e.message)}</p>
      <button type="button" class="btn" data-do="setup">${t`Start again`}</button>`;
  }

  // Set the table once. A run only changes what is on it.
  function sit() {
    root.innerHTML = `<div class="den">
      <div class="den-bar"><h1 tabindex="-1">${t`Deep Dive`}</h1><button type="button" class="chip" data-do="setup">${icon("reset")}<span>${t`New dive`}</span></button></div>
      <div class="scene">
        <div class="dd-top">
          <span class="dd-where"></span><span class="dd-purse"></span><span class="dd-finds"></span>
          <button type="button" class="chip" data-look="map">${glyph("compass")}<span>${t`Map`}</span></button>
          <button type="button" class="chip" data-look="deck">${glyph("card")}<span class="dd-count"></span></button>
        </div>
        <div class="dd-stage">
          <div class="dd-wrecks"></div>
          <div class="dd-crab"></div>
          <div class="dd-you" data-id="0"><span class="dd-threat"></span><span class="dd-figure">${diver}</span>
            <span class="dd-life"></span><span class="dd-signs"></span></div>
          <div class="dd-foes"></div>
          <div class="dd-keeps"></div>
          <p class="say" role="status"></p>
          <button type="button" class="end" data-do="end">${t`End turn`}</button>
          <div class="dd-board"></div>
        </div>
        <div class="near dd-near">
          <div class="dd-left"><span class="dd-air" title="${t`Air`}"></span><button type="button" class="pile" data-pile="0" data-heap="draw" data-look="draw"></button></div>
          <div class="grip" data-row="hand"></div>
          <button type="button" class="pile" data-heap="discard" data-look="discard"></button>
        </div>
        <div class="dd-look" hidden></div>
        ${arrow}
        <div class="peek" hidden></div>
      </div>
      <section aria-label="${t`Analysis`}"></section></div>`;
    scene = $(".scene");
    board = undefined;
    crab = host($(".dd-crab"), { lib });
    stage = player(scene, { lib, body, air });
    panel = analysis($("section"), {
      flow: true,
      peeked: () => crab.feel("suspicious", "roll"),
      judged: ({ cost, best: { move } }) => crab.judged(cost, move, view),
      shown(ranking) {
        best = ranking?.rows[0].move.action;
        mark();
      },
    });
  }

  // ── The analysis ──────────────────────────────────────────────
  const title = (depth, room, turn) =>
    turn ? t`Room ${room}, turn ${turn}` : t`${depthNames[depth]}, room ${room}`;
  // A move as markup, for the analysis. `twins` tells that there is more than one
  // creature of that name.
  function named(m, twins) {
    const { action, site, card, foe, find, pick, done, deal, offer, price } = m;
    const own = card && called(lib.cards[card.def], card.sharp);
    const thing = find !== undefined && `<b>${escapeHtml(lib.finds[find].name)}</b>`;
    if (site) return site === "guardian" ? sites[site][0] : t`${sites[site][0]}, way ${m.col + 1}`;
    if (pick)
      return {
        sink: t`Sink ${own}`,
        discard: t`Discard ${own}`,
        tuck: t`${own} onto the draw pile`,
        sharpen: t`Sharpen ${own}`,
        copy: t`Copy ${own}`,
        free: t`${own} for free`,
      }[pick];
    if (done) return { drop: t`Drop ${own}`, twin: t`A second ${own}`, sharpen: t`Sharpen ${own}` }[done];
    if (price !== undefined) return t`Buy ${own || thing}`;
    if (offer !== undefined) return escapeHtml(lib.deals[deal].offers[offer].say);
    if (action === "end") return t`End turn`;
    if (action === "skip") return t`Take no card`;
    if (action === "rest") return t`Catch your breath`;
    if (action === "leave") return t`Move on`;
    if (action.take !== undefined) return t`Take ${own || thing}`;
    if (foe !== null && foe !== undefined) {
      const name = escapeHtml(lib.foes[foe].name);
      return t`${own} at ${twins ? `${name} ${action.play.at + 1}` : name}`;
    }
    return own ?? t`A choice`;
  }
  async function rank(step) {
    const now = step === run.moves.length ? undefined : step;
    const { moves, fighting, deals } = await ask("dive.rank", {
      step: now,
      deals: view.fight ? DEALS.fight : DEALS.run,
    });
    const all = lib.depths * lib.rows;
    const limit = view.you.limit;
    const twins = (m) => moves.some((other) => other.foe === m.foe && other.on !== m.on);
    const few = { maximumFractionDigits: 1 };
    return {
      meta:
        moves.length === 1
          ? t`Your only move, played out ${deals} times`
          : t`${moves.length} moves, each played out ${deals} times with the same luck`,
      legend: fighting
        ? [t`Health you keep`, "", t`Health you lose`]
        : [t`Rooms you see`, "", t`Rooms you don’t`],
      hint: fighting
        ? t`The health you would leave this fight with if you played on by instinct. It knows only what you can see.`
        : t`How many of the ${all} rooms you would see if you played on by instinct. It knows only what you can see.`,
      lost: (sum) => (fighting ? t`${number(sum, few)} health` : t`${number(sum, few)} rooms`),
      rows: moves.map((move) => {
        const share = Math.max(0, Math.min(1, move.value / (fighting ? limit : all)));
        const close = move.cost <= Math.max(move.margin, fighting ? 0.5 : 0.3);
        const chance = percent(move.wins);
        return {
          move,
          id: move.id,
          label: named(move, twins(move)),
          value: number(Math.max(0, move.value), one),
          bar: [share, 0, 1 - share],
          title: chance,
          cost: move.cost,
          close,
          gap: move.cost < 0.05 ? t`Best` : number(-move.cost, one),
          detail: `<p>${fighting ? t`You survive this fight in ${chance} of the tries.` : t`You beat the crab in ${chance} of the tries.`}${
            move.cost >= 0.05
              ? ` ${fighting ? t`Costs ${number(move.cost, one)} health, give or take ${number(move.margin, one)}.` : t`Costs ${number(move.cost, one)} rooms, give or take ${number(move.margin, one)}.`}`
              : ""
          }</p>`,
        };
      }),
    };
  }
  let entered; // The room that the list of moves has got to.
  function heading() {
    const room = view.rooms;
    if (!room || entered === room) return;
    entered = room;
    const site = view.map[view.row - 1]?.[view.col];
    panel.note(`${t`Room ${room}`}${site ? ` · ${sites[site]?.[0] ?? ""}` : ""}`, "turn");
  }
  // Older rooms would only make the list long.
  function recall(story) {
    entered = undefined;
    const last = Math.max(0, ...story.map((m) => m.rooms));
    for (const m of story) {
      if (m.rooms < last - 1) continue;
      if (m.rooms && m.rooms !== entered) {
        entered = m.rooms;
        panel.note(t`Room ${m.rooms}`, "turn");
      }
      const { step } = m;
      panel.recall(named(m), { title: title(m.depth, m.rooms, m.turn), rank: () => rank(step) }, m.id);
    }
  }
  function decide() {
    if (finished()) return panel.finish();
    const step = run.moves.length;
    panel.decide({
      title: title(view.depth, view.rooms, view.fight?.turn),
      acts: {
        play: {
          label: t`Play this`,
          before: true,
          run(id) {
            scene.scrollIntoView({ block: "nearest", behavior: calm.matches ? "auto" : "smooth" });
            const move = ranked?.find((m) => m.id === id);
            if (move) act(move.action);
          },
        },
      },
      rank: async () => {
        const ranking = await rank(step);
        ranked = ranking.rows.map(({ move }) => move);
        return ranking;
      },
    });
  }
  let ranked;

  // ── Drawing ───────────────────────────────────────────────────
  // What is written next to somebody. The playback calls this, too.
  function body(id, b) {
    const el = scene.querySelector(id ? `.dd-foe[data-id="${id}"]` : ".dd-you");
    if (!el) return;
    const seen = hint?.foes.find((f) => f.id === id);
    const own = !id && hint ? { loss: Math.max(0, -hint.health) } : {};
    fill(
      el.querySelector(".dd-life"),
      life(b, seen ? { loss: Math.max(0, seen.lost), falls: seen.falls, spent: seen.guard } : own),
    );
    fill(el.querySelector(".dd-signs"), statuses(b.status));
    el.classList.toggle("doomed", Boolean(seen?.falls));
    el.classList.toggle("guarded", b.guard > 0);
    if (!id) threat(b);
  }
  // What gets through to you if you end your turn now.
  function threat(b) {
    const { fight } = view;
    const open = fight && (view.phase === "turn" || view.phase === "pick");
    if (!open) return fill($(".dd-threat"), "");
    const guard = b.guard + (hint?.guard ?? 0);
    const through = Math.max(0, (hint?.threat ?? fight.threat) - guard);
    const text = through ? t`${through} will hurt` : fight.threat ? t`All blocked` : t`Nothing coming`;
    fill($(".dd-threat"), `<span class="${through ? "bad" : "good"}">${text}</span>`);
  }
  function air(n) {
    slot(".dd-air", `<b>${n}</b>`);
    $(".dd-air").classList.toggle("empty", n <= 0);
  }
  const sizeOf = (foe) => (foe.limit < 26 ? 0.8 : foe.limit < 60 ? 1 : foe.limit < 120 ? 1.25 : 1.6);
  function crowd(foes) {
    const row = $(".dd-foes");
    const old = new Map([...row.children].map((el) => [el.dataset.id, el]));
    for (const [i, foe] of foes.entries()) {
      const { name, art } = lib.foes[foe.def];
      let el = old.get(String(foe.id));
      old.delete(String(foe.id));
      if (!el) {
        el = document.createElement("div");
        el.className = "dd-foe arriving";
        el.dataset.id = foe.id;
        el.dataset.def = foe.def;
        el.style.setProperty("--size", sizeOf(foe));
        el.innerHTML = `<span class="dd-intent"></span><span class="dd-figure${art === "crab" ? " dd-boss" : ""}">${art === "crab" ? "" : creature(art)}</span>
          <b class="dd-name">${escapeHtml(name)}</b><span class="dd-life"></span><span class="dd-signs"></span>
          <button type="button" class="dd-target"></button>`;
      }
      if (row.children[i] !== el) row.insertBefore(el, row.children[i] ?? null);
      el.dataset.at = i;
      const plan = foe.intent;
      const words = plan ? `, ${translate(plan.name)}` : "";
      el.querySelector(".dd-target").setAttribute(
        "aria-label",
        `${name}, ${t`${foe.health} health`}${escapeHtml(words)}`,
      );
      fill(el.querySelector(".dd-intent"), plan ? intent(plan) : "");
      body(foe.id, foe);
    }
    for (const el of old.values()) {
      // The crab leaves the fight on its own legs.
      const own = el.querySelector(".croupier");
      if (own) $(".dd-stage").insertBefore(own, $(".dd-you"));
      el.remove();
    }
    const throne = $(".dd-boss");
    const own = $(".dd-crab");
    if (throne && own && !throne.contains(own)) throne.append(own);
    scene.classList.toggle("last", Boolean(throne));
  }

  const grip = (c) =>
    `<button type="button" class="grip-card" data-hand="" data-card="${c.id}" data-face="${c.def}:${Number(c.sharp)}">${face(lib, c, c)}</button>`;
  function table() {
    const { fight, you } = view;
    crowd(fight.foes);
    body(0, you);
    air(fight.air);
    lay(
      $(".grip"),
      fight.hand.map((c) => ({ key: `c${c.id}`, html: grip(c) })),
    );
    const heap = (cards, name) =>
      `<span class="stack" style="--deep:${Math.min(8, Math.ceil(cards.length / 3))}">${cards.length ? "<i></i>" : ""}</span><small>${name}</small>`;
    slot('[data-heap="draw"]', heap(fight.draw, t`${fight.draw.length} to draw`));
    slot('[data-heap="discard"]', heap(fight.discard, t`${fight.discard.length} discarded`));
    const lasting = fight.keeps.map(
      ({ card, n, count }) =>
        `<span class="dd-keep" data-face="${card.def}:${Number(card.sharp)}">${glyph(lib.cards[card.def].art)}${count || n > 1 ? `<b>${count || n}</b>` : ""}</span>`,
    );
    const sunk = fight.sunk.length
      ? `<button type="button" class="link" data-look="sunk">${t`${fight.sunk.length} sunk`}</button>`
      : "";
    slot(".dd-keeps", lasting.join("") + sunk);
  }

  function top() {
    const { you, pearls, finds, deck, depth, rooms: room } = view;
    slot(
      ".dd-where",
      `<b>${depthNames[depth]}</b><small>${t`Room ${room} of ${lib.depths * lib.rows}`}</small>`,
    );
    slot(".dd-purse", `${pearl}<b>${pearls}</b>`);
    slot(
      ".dd-finds",
      finds
        .map(({ def, count }) =>
          trinket(lib.finds[def], count).replace("<span", `<span data-find="${def}" tabindex="0"`),
        )
        .join(""),
    );
    slot(".dd-count", t`${deck.length} cards`);
    const low = you.health > 0 && you.health <= you.limit * 0.25 && !finished();
    document.body.classList.toggle("danger", low);
  }

  // ── The screens between fights ────────────────────────────────
  // Where a room lies on the map, in percent. The same room never moves.
  function place(row, col) {
    if (row === lib.rows - 1) return [50, 93];
    const jitter = (n) => (((Math.sin(n * 127.1 + view.depth * 31.7) * 43758.5) % 1) + 1) % 1;
    const at = row * lib.cols + col;
    return [
      13 + (col * 74) / (lib.cols - 1) + jitter(at) * 9 - 4.5,
      6 + row * 13.4 + jitter(at + 50) * 4 - 2,
    ];
  }
  function map(live) {
    const { map: grid, ways, path, open, row } = view;
    const lines = [];
    const spots = [];
    for (const [r, line] of grid.entries())
      for (const [c, site] of line.entries()) {
        if (site === "none") continue;
        const [x, y] = place(r, c);
        const been = path[r] === c;
        for (let to = 0; to < lib.cols; to++) {
          if (!(ways[r][c] & (1 << to))) continue;
          const [tx, ty] = place(r + 1, r + 1 === lib.rows - 1 ? 0 : to);
          const walked = been && path[r + 1] === to;
          const next = been && r === row - 1 && r === path.length - 1;
          lines.push(
            `<path class="${walked ? "walked" : next ? "next" : ""}" d="M${x} ${y}C${x} ${y + 6} ${tx} ${ty - 7} ${tx} ${ty}"/>`,
          );
        }
        const can = live && r === row && open.includes(c);
        const [art, color] = rooms[site] ?? ["", "#ff5a3c"];
        const label = `${sites[site][0]}, ${t`way ${c + 1}`}`;
        const shape = site === "guardian" ? guardians[view.depth]() : glyph(art);
        spots.push(
          `<${can ? `button type="button" ${does({ go: c })}` : "span"} class="dd-room dd-at-${site}${been ? " been" : ""}${can ? " open" : ""}${r < row && !been ? " missed" : ""}" style="left:${x}%;top:${y}%;--c:${color}" data-site="${site}" aria-label="${label}">${shape}${been && r === path.length - 1 ? `<i class="dd-here">${diver}</i>` : ""}</${can ? "button" : "span"}>`,
        );
      }
    return `<div class="dd-map"><svg viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">${lines.join("")}</svg>${spots.join("")}</div>`;
  }
  const guardians = [
    () => creature("lobster"),
    () => creature("octopus"),
    () => `<img src="${portrait}" alt="">`,
  ];

  /** Cards to leaf through or, with `pick`, to choose from. Copies lie on one pile. */
  function spread(cards, { pick, sharpen } = {}) {
    const piles = new Map();
    for (const [i, c] of cards.entries()) {
      const key = `${c.def}:${Number(c.sharp)}`;
      const pile = piles.get(key) ?? { ...c, n: 0, at: undefined };
      pile.n++;
      if (c.open) pile.at ??= i;
      piles.set(key, pile);
    }
    const order = ["attack", "skill", "power", "junk"];
    const sorted = [...piles.values()].sort((a, b) => {
      const [x, y] = [a, b].map((c) => lib.cards[c.def]);
      return order.indexOf(x.kind) - order.indexOf(y.kind) || x.name.localeCompare(y.name);
    });
    return `<div class="dd-spread${sharpen ? " dd-sharpens" : ""}">${sorted
      .filter((c) => !pick || c.at !== undefined)
      .map((c) => {
        const inside = `${face(lib, c)}${sharpen ? `<span class="dd-then">${face(lib, { ...c, sharp: true })}</span>` : ""}${c.n > 1 ? `<small class="dd-copies">×${c.n}</small>` : ""}`;
        const about = `data-face="${c.def}:${Number(c.sharp || Boolean(sharpen))}"`;
        return pick
          ? `<button type="button" class="dd-choice" ${about} ${does({ card: c.at })}>${inside}</button>`
          : `<span class="dd-choice" ${about}>${inside}</span>`;
      })
      .join("")}</div>`;
  }
  const offerCard = (c, action, foot) => {
    const { rarity } = lib.cards[c.def];
    return `<button type="button" class="dd-choice" data-face="${c.def}:${Number(c.sharp)}" ${does(action)}>${face(lib, c)}${foot ?? `<small class="dd-rare dd-rank-${rarity}">${rarities[rarity]}</small>`}</button>`;
  };
  const offerFind = (i, inside = "") => {
    const f = lib.finds[i];
    return `<span class="dd-find">${trinket(f)}<b>${escapeHtml(f.name)}</b><small>${f.words}</small></span>${inside}`;
  };
  const screens = {
    map: () => map(true),
    loot: () =>
      `<h2>${t`Take one with you`}</h2><div class="dd-offer">${view.loot.map((c, i) => offerCard(c, { take: i })).join("")}</div>
      <button type="button" class="btn" ${does("skip")}>${t`Take no card`}</button>`,
    grand: () =>
      `<h2>${t`The guardian left something`}</h2><div class="dd-offer">${view.grand.map((f, i) => `<button type="button" class="dd-tile" ${does({ take: i })}>${offerFind(f)}</button>`).join("")}</div>`,
    pocket: () => `<h2>${t`An air pocket`}</h2>
      <div class="dd-row"><button type="button" class="dd-tile dd-rest" ${does("rest")}${view.rest.legal ? "" : " disabled"}>${glyph("bubbles")}<b>${t`Catch your breath`}</b><small>${view.rest.legal ? t`Heal ${view.rest.n}` : t`Your tank won’t let you.`}</small></button>
        <button type="button" class="btn" ${does("leave")}>${t`Move on`}</button></div>
      <h3>${t`Or sharpen a card`}</h3>${spread(view.deck, { pick: true, sharpen: true })}`,
    trader() {
      const ware = (s, i) => {
        const price = `<span class="dd-price">${s.sold ? t`Sold` : `${pearl}${s.price}`}</span>`;
        const off = s.legal ? "" : " disabled";
        if (s.card)
          return offerCard(s.card, { buy: i }, price).replace(
            "<button",
            `<button${off}${s.sold ? ' data-sold=""' : ""}`,
          );
        return `<button type="button" class="dd-tile"${off}${s.sold ? ' data-sold=""' : ""} ${does({ buy: i })}>${offerFind(s.find, price)}</button>`;
      };
      const wares = view.stock.map(ware);
      const cards = wares.filter((_, i) => view.stock[i].card);
      const finds = wares.filter((_, i) => !view.stock[i].card);
      const may = view.deck.some((c) => c.open);
      return `<h2>${t`The trader`}</h2><div class="dd-offer dd-wares">${cards.join("")}</div><div class="dd-offer dd-shelf">${finds.join("")}
        <button type="button" class="dd-tile" data-look="drop"${may ? "" : " disabled"}><span class="dd-find"><span class="dd-trinket">${glyph("sinking")}</span><b>${t`Drop a card`}</b><small>${view.fee ? t`Takes one card out of your deck for good.` : t`One is all I take.`}</small></span>${view.fee ? `<span class="dd-price">${pearl}${view.fee}</span>` : ""}</button></div>
        <button type="button" class="primary" ${does("leave")}>${t`Move on`}</button>`;
    },
    deal() {
      const { def, legal } = view.deal;
      const deal = lib.deals[def];
      return `<h2>${escapeHtml(deal.name)}</h2><p class="dd-pitch">${escapeHtml(deal.pitch)}</p><div class="dd-terms">${deal.offers
        .map(
          (o, i) =>
            `<button type="button" class="dd-tile" ${does({ choose: i })}${legal[i] ? "" : " disabled"}><b>${escapeHtml(o.say)}</b><small>${o.words}</small></button>`,
        )
        .join("")}</div>`;
    },
    deck() {
      const what = {
        drop: t`Which card goes overboard?`,
        twin: t`Which card do you want twice?`,
        sharpen: t`Which card shall be sharpened?`,
      }[view.want];
      return `<h2>${what}</h2>${spread(view.deck, { pick: true, sharpen: view.want === "sharpen" })}`;
    },
    over() {
      const won = view.phase === "won";
      const all = lib.depths * lib.rows;
      return `<div class="finale ${won ? "won" : "lost"}"><h2>${won ? t`You beat the crab!` : t`The sea keeps you`}</h2>
        <p>${won ? t`All ${all} rooms, and back up with ${view.you.health} health.` : t`You got to room ${view.rooms} of ${all}.`}</p>
        <div class="buttons"><button type="button" class="primary" data-do="fresh">${t`New dive`}</button>
        <button type="button" class="btn" data-do="again">${t`Same wreck again`}</button>
        <button type="button" class="btn" data-look="deck">${t`Your deck`}</button></div></div>`;
    },
  };

  // Something to leaf through. It takes the place of the table until you close it.
  function leaf() {
    const el = $(".dd-look");
    el.hidden = !look;
    scene.classList.toggle("looking", Boolean(look));
    for (const chip of $$(".dd-top [data-look]"))
      chip.setAttribute("aria-expanded", chip.dataset.look === look);
    if (!look) return fill(el, "");
    const { fight, deck } = view;
    const inside = {
      map: () => `<h2>${depthNames[view.depth]}</h2>${map(false)}`,
      deck: () => `<h2>${t`Your deck`}</h2>${spread(deck)}`,
      draw: () =>
        `<h2>${t`Cards to draw`}</h2><p class="note">${t`In no particular order.`}</p>${spread(fight?.draw ?? [])}`,
      discard: () =>
        `<h2>${t`Discarded cards`}</h2><p class="note">${t`They come back once you run out of cards to draw.`}</p>${spread(fight?.discard ?? [])}`,
      sunk: () =>
        `<h2>${t`Cards that sank`}</h2><p class="note">${t`Gone until the end of the fight.`}</p>${spread(fight?.sunk ?? [])}`,
      drop: () => `<h2>${t`Which card goes overboard?`}</h2>${spread(deck, { pick: true })}`,
    }[look]();
    fill(el, `<button type="button" class="btn dd-close" data-do="close">${t`Back`}</button>${inside}`);
  }

  // Everything that depends on the pointer or the analysis is only a class.
  function mark() {
    if (!scene) return;
    const { fight, phase, pick } = view;
    if (fight) fan($(".grip"));
    const own = yours();
    const card = selected !== undefined ? fight?.hand[selected] : undefined;
    const aims = own && card && aimed(card);
    const { play, pick: chosen } = best && typeof best === "object" ? best : {};
    for (const el of $$(".grip [data-hand]")) {
      const i = Number(el.dataset.hand);
      const can = own && (phase === "pick" ? pick.fits.includes(i) : fight.hand[i]?.playable);
      el.classList.toggle("can", Boolean(can));
      el.classList.toggle("selected", selected === i || lifted === i);
      el.classList.toggle("hinted", !busy && (play?.card === i || chosen === i));
    }
    for (const el of $$(".dd-foe")) {
      el.classList.toggle("aim", Boolean(aims));
      el.classList.toggle("hinted", !busy && play?.at === Number(el.dataset.at));
    }
    // The trader takes cards on a page of its own.
    $('.dd-board [data-look="drop"]')?.classList.toggle("hinted", !busy && best?.card !== undefined);
    for (const el of $$("[data-act]"))
      el.classList.toggle("hinted", !busy && best !== undefined && same(JSON.parse(el.dataset.act), best));
    scene.classList.toggle("aiming", Boolean(aims));
    const end = $(".end");
    const idle = own && phase === "turn" && !fight.hand.some((c) => c.playable);
    end.disabled = !own || phase !== "turn";
    end.classList.toggle("ready", idle);
    end.classList.toggle("hinted", !busy && best === "end");
    const asks = {
      sink: t`Pick a card to sink.`,
      discard: t`Pick a card to discard.`,
      tuck: t`Pick a card for the top of the draw pile.`,
      sharpen: t`Pick a card to sharpen.`,
      copy: t`Pick a card to copy.`,
      free: t`Pick a card that costs nothing.`,
    };
    const say =
      own && phase === "pick"
        ? asks[pick.what]
        : aims
          ? touch
            ? t`Pick a target.`
            : t`Pick a target. Escape cancels.`
          : own && lifted !== undefined
            ? t`Tap again to play it.`
            : own && fight?.pressure
              ? t`You are too deep for too long. Next turn costs ${fight.pressure} health.`
              : "";
    slot(".say", say);
    if (fight) {
      body(0, view.you);
      for (const foe of fight.foes) body(foe.id, foe);
    }
  }

  function draw() {
    const { fight, phase } = view;
    const over = finished();
    scene.dataset.mode = fight ? "fight" : over ? "over" : phase;
    scene.dataset.depth = view.depth;
    slot(".dd-wrecks", wreck(view.depth));
    top();
    if (fight) {
      table();
      fill($(".dd-board"), "");
    } else {
      crowd([]);
      body(0, view.you);
      lay($(".grip"), []);
      slot(".dd-keeps", "");
      const key = over ? "over" : phase;
      slot(".dd-board", (screens[key] ?? (() => ""))());
    }
    $(".dd-board").hidden = Boolean(fight);
    leaf();
    mark();
  }
  function render() {
    const now = scene;
    const focus = now.contains(document.activeElement);
    glide(scene, draw);
    const mode = `${view.rooms}${scene.dataset.mode}`;
    if (board !== mode) {
      board = mode;
      scene.classList.remove("entered");
      void scene.offsetWidth;
      scene.classList.add("entered");
    }
    if (focus && !now.contains(document.activeElement)) {
      const next = [".grip .can", ".dd-board button:enabled", ".end"].map($).find((el) => el?.offsetParent);
      next?.focus({ preventScroll: true });
    }
    const boss = view.fight?.rank === "guardian";
    sea.tint(over() ?? (boss ? "danger" : view.fight?.rank === "brute" ? "storm" : waters[view.depth]));
  }
  const over = () => (view.phase === "won" ? "victory" : view.phase === "lost" ? "danger" : undefined);

  // ── Making moves ──────────────────────────────────────────────
  // The crab gives its orders. Then it is your turn, or there is nothing to do.
  async function settle(now, thought) {
    if (view.phase === "plan") {
      wait(true);
      mark();
      crab.stay("suspicious");
      const plan = await (thought ?? ask("dive.plan", { iterations: levels[run.level].iterations }));
      if (now !== round) return;
      run.moves = plan.moves;
      save();
      await stage.perform(plan.events, view, () => now !== round);
      if (now !== round) return;
      ({ view } = plan);
      render();
      crab.planned(view);
    }
    wait(false);
    if (finished()) return end();
    mark();
    heading();
    decide();
    crab.wait();
  }
  async function act(action) {
    if (busy || finished()) return;
    const now = round;
    const before = view;
    const cost = action.play && before.fight.hand[action.play.card].cost;
    wait(true);
    asked++;
    selected = hint = best = lifted = undefined;
    peek();
    try {
      const { move, events, view: next, moves } = await ask("dive.act", { action });
      if (now !== round) return;
      run.moves = moves;
      save();
      look = undefined;
      leaf();
      mark();
      crab.wake();
      const twins = before.fight?.foes.filter((f) => f.def === move.foe).length > 1;
      panel.played(move.id, named(move, twins));
      // The crab thinks while you watch what your move did.
      const thought =
        next.phase === "plan" ? ask("dive.plan", { iterations: levels[run.level].iterations }) : undefined;
      thought?.catch(() => {});
      await stage.perform(events, before, () => now !== round, { ...move, cost });
      if (now !== round) return;
      view = next;
      render();
      crab.react({ action, move, events, before, view: next });
      await settle(now, thought);
    } catch (e) {
      fail(e, now);
    }
  }
  function end() {
    const won = view.phase === "won";
    if (!run.over) {
      run.over = true;
      save();
      const { rooms: record = 0, won: w = 0, lost: l = 0 } = memory();
      remember({ rooms: Math.max(record, view.rooms), won: w + won, lost: l + !won });
    }
    mark();
    panel.finish();
    crab.over(won, view);
    sound(won ? "win" : "lose");
    if (won) {
      sea.confetti();
      setTimeout(sea.confetti, 900);
    } else sea.rain("♦", "#ff4b33");
  }

  const aimed = (c) => lib.cards[c.def].faces[Number(c.sharp)].aimed;
  function choose(i) {
    const { fight, phase, pick } = view;
    if (phase === "pick") return pick.fits.includes(i) ? act({ pick: i }) : refuse(i);
    const card = fight.hand[i];
    if (!card?.playable) return refuse(i);
    const aims = aimed(card);
    const lone = aims && fight.foes.length === 1;
    if (selected === i) {
      // A second click puts it back, or plays what needs no target.
      selected = hint = undefined;
      return mark();
    }
    if (touch && lifted !== i && (!aims || lone)) {
      lifted = i;
      selected = hint = undefined;
      preview(i, lone ? 0 : NOBODY);
      return mark();
    }
    lifted = undefined;
    if (!aims) return act({ play: { card: i, at: NOBODY } });
    if (lone) return act({ play: { card: i, at: 0 } });
    selected = i;
    peek();
    mark();
  }
  function refuse(i) {
    selected = hint = lifted = undefined;
    const el = $(`.grip [data-hand="${i}"]`);
    if (!calm.matches)
      el?.animate([{ translate: "0" }, { translate: "6px" }, { translate: "-6px" }, { translate: "0" }], 180);
    mark();
  }
  // Show what a card would do before it does it.
  async function preview(card, at) {
    const now = ++asked;
    const c = view.fight?.hand[card];
    const wanted = card !== undefined && c?.playable && (!aimed(c) || at !== NOBODY);
    const next = wanted ? await ask("dive.forecast", { card, at }) : undefined;
    if (now !== asked || busy) return;
    hint = next ?? undefined;
    mark();
  }
  let hovering; // What the pointer rests on, as far as the preview cares.
  function hover(target) {
    if (!yours() || view.phase !== "turn") return;
    const foe = target?.closest?.(".dd-foe")?.dataset.at;
    const held = target?.closest?.(".grip [data-hand]")?.dataset.hand;
    const card = selected ?? drag?.card ?? (held === undefined ? undefined : Number(held));
    const c = view.fight.hand[card];
    const lone = view.fight.foes.length === 1;
    const at = c && aimed(c) ? (lone ? 0 : foe === undefined ? NOBODY : Number(foe)) : NOBODY;
    const key = `${card}:${at}`;
    if (key === hovering) return;
    hovering = key;
    preview(card, at);
  }

  // ── A closer look ─────────────────────────────────────────────
  let looking;
  const terms = (list) =>
    list.length ? `<dl>${list.map(([k, v]) => `<div><dt>${k}</dt><dd>${v}</dd></div>`).join("")}</dl>` : "";
  const states = (status) => Object.entries(status).map(([id, n]) => [lib.names[id], statusText[id](n)]);
  function about(el) {
    const { find, face: shown, site, id, pile } = el.dataset;
    if (find !== undefined) {
      const f = lib.finds[find];
      return terms([[escapeHtml(f.name), f.words]]);
    }
    if (shown) {
      const [def, sharp] = shown.split(":").map(Number);
      const card = lib.cards[def];
      const more = lib.explain(card, sharp);
      // On offer, also say what it could become.
      const better = el.closest(".dd-offer") && !sharp ? [[t`Sharpened`, card.faces[1].words]] : [];
      const kept = el.closest(".dd-keeps") ? [[escapeHtml(card.name), card.faces[sharp].words]] : [];
      return terms([...kept, ...better, ...more]);
    }
    if (site) return terms([sites[site]]);
    if (pile !== undefined || id === undefined) return "";
    if (id === "0") return terms(states(view.you.status));
    const foe = view.fight?.foes.find((f) => f.id === Number(id));
    if (!foe) return "";
    const { name, moves } = lib.foes[foe.def];
    const next = foe.intent;
    const planned = next && translate(next.name);
    const other = moves.filter((m) => m.name !== planned);
    return `${terms([
      ...(next ? [[t`Next: ${escapeHtml(planned)}`, lib.words(next.text)]] : []),
      ...states(foe.status),
    ])}<p class="dd-habits"><b>${escapeHtml(name)}</b> ${t`can also do this:`} ${other.map((m) => `<span><b>${escapeHtml(m.name)}</b> ${m.words}</span>`).join("")}</p>`;
  }
  function peek(el) {
    clearTimeout(looking);
    const box = $(".peek");
    if (!box) return;
    if (!el || drag) {
      box.hidden = true;
      return;
    }
    const inHand = el.dataset.hand !== undefined;
    looking = setTimeout(
      () => {
        if (!el.isConnected || drag || (busy && inHand)) return;
        const html = about(el);
        box.hidden = !html;
        if (!html) return;
        box.innerHTML = html;
        // What lies next to an offer matters as much, so nothing may cover it.
        if (el.closest(".dd-offer")) below(box, el);
        else beside(box, el, scene, inHand);
      },
      inHand ? 380 : 220,
    );
  }

  function below(box, el) {
    const [a, b] = [el.getBoundingClientRect(), scene.getBoundingClientRect()];
    const left = a.x - b.x + (a.width - box.offsetWidth) / 2;
    box.style.left = `${Math.max(0, Math.min(b.width - box.offsetWidth, left))}px`;
    box.style.top = `${a.bottom - b.y + 6}px`;
  }

  // ── Input ─────────────────────────────────────────────────────
  const fresh = () => ({ seed: Math.floor(Math.random() * 2 ** 32), level: run.level, moves: [] });
  const commands = {
    setup() {
      setup();
      $("h1").focus({ preventScroll: true });
    },
    resume: () => begin(saved()),
    again: () => begin({ ...fresh(), seed: run.seed }),
    fresh: () => begin(fresh()),
    end: () => act("end"),
    close() {
      look = undefined;
      leaf();
    },
  };
  root.onclick = (e) => {
    if (dragged) {
      dragged = false;
      return;
    }
    const el = e.target.closest("button, .dd-foe, [data-find], [data-face]");
    if (!el || el.disabled || el.closest(".analysis")) return;
    const { do: command, look: page, act: action, hand } = el.dataset;
    if (command) {
      if (busy && command === "end") return;
      return commands[command]();
    }
    if (!scene) return;
    if (page) {
      if (busy && page === "drop") return;
      look = look === page ? undefined : page;
      peek();
      leaf();
      mark();
      return;
    }
    // A card you hold goes to the creature you point at. Otherwise a tap tells about it.
    const foe = el.closest(".dd-foe");
    const raised = lifted !== undefined && aimed(view.fight.hand[lifted]) ? lifted : undefined;
    const card = foe ? (selected ?? raised) : undefined;
    if (touch && card === undefined) peek(el.closest("[data-id], [data-find], [data-face], [data-site]"));
    if (busy) return;
    if (action) {
      // What a card becomes shows on the first tap.
      if (touch && el.closest(".dd-sharpens") && !el.classList.contains("shown")) {
        for (const other of $$(".dd-choice.shown")) other.classList.remove("shown");
        el.classList.add("shown");
        return;
      }
      return act(JSON.parse(action));
    }
    if (!yours()) return;
    if (hand) return choose(Number(hand));
    if (card !== undefined) act({ play: { card, at: Number(foe.dataset.at) } });
  };
  const PEEKS = "[data-find], [data-face], [data-site], .dd-foe, .dd-you";
  let under;
  root.onpointerover = (e) => {
    if (e.pointerType !== "mouse" || !scene) return;
    const el = e.target.closest(PEEKS);
    if (el !== under) {
      under = el;
      if (!drag) peek(selected === undefined ? el : undefined);
    }
    if (!drag) hover(e.target);
  };
  root.onfocusin = (e) => {
    if (!scene || !e.target.matches?.(":focus-visible")) return;
    const el = e.target.closest(PEEKS);
    if (el) peek(el);
    hover(e.target);
  };
  root.onfocusout = () => scene && peek();
  root.onpointerdown = (e) => {
    dragged = false;
    touch = e.pointerType === "touch";
    if (busy) stage?.hasten();
    if (!scene || !yours() || view.phase !== "turn" || e.button || touch) return;
    const el = e.target.closest(".grip [data-hand]");
    const i = Number(el?.dataset.hand);
    if (!el || !view.fight.hand[i]?.playable) return;
    drag = {
      el,
      card: i,
      x: e.clientX,
      y: e.clientY,
      at: e.clientX,
      tilt: 0,
      live: false,
      aims: aimed(view.fight.hand[i]),
    };
  };
  root.onpointermove = (e) => {
    const hovered = e.target.closest?.(".grip-card, .dd-choice");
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
      selected = drag.aims ? drag.card : undefined;
      scene.classList.add("dragging", drag.aims ? "aims" : "carries");
      drag.el.classList.add("held");
      mark();
    }
    if (drag.aims) {
      const start = drag.el.getBoundingClientRect();
      const from = { x: start.x + start.width / 2, y: start.y + start.height / 3 };
      bend($(".arrow"), scene, from, { x: e.clientX, y: e.clientY });
      hover(document.elementFromPoint(e.clientX, e.clientY));
      return;
    }
    // A held card swings behind the hand that moves it.
    drag.tilt = drag.tilt * 0.8 + Math.max(-24, Math.min(24, (e.clientX - drag.at) * 1.6)) * 0.2;
    drag.at = e.clientX;
    drag.el.style.translate = `${e.clientX - drag.x}px ${e.clientY - drag.y}px`;
    drag.el.style.setProperty("--swing", `${drag.tilt}deg`);
  };
  function release() {
    if (!drag) return;
    drag.el.classList.remove("held");
    drag.el.style.translate = "";
    scene?.classList.remove("dragging", "aims", "carries");
    drag = undefined;
  }
  const letGo = (e) => {
    if (!drag?.live) {
      drag = undefined;
      return;
    }
    const { card, aims, y } = drag;
    release();
    dragged = true;
    setTimeout(() => {
      dragged = false;
    });
    if (e.type === "pointerup") {
      if (!aims && y - e.clientY > 70) return act({ play: { card, at: NOBODY } });
      const foe = document.elementFromPoint(e.clientX, e.clientY)?.closest?.(".dd-foe");
      if (aims && foe) return act({ play: { card, at: Number(foe.dataset.at) } });
      // With one enemy there is no need to aim well.
      if (aims && view.fight.foes.length === 1 && y - e.clientY > 90) return act({ play: { card, at: 0 } });
    }
    cancel();
  };
  function cancel() {
    selected = hint = lifted = undefined;
    asked++;
    hovering = undefined;
    mark();
  }
  const key = (e) => {
    if (!scene || e.ctrlKey || e.metaKey || e.altKey || /^(input|textarea|select)$/i.test(e.target.localName))
      return;
    if (e.key === "Escape") {
      if (look) return commands.close();
      release();
      if (selected !== undefined || lifted !== undefined) cancel();
      return;
    }
    if (look || !yours()) return;
    const digit = /^\d$/.test(e.key) && (Number(e.key) + 9) % 10;
    if (digit !== false && view.fight.hand[digit]) {
      touch = false;
      // With a card in hand, a number picks its target.
      if (selected !== undefined && view.fight.foes[digit]) act({ play: { card: selected, at: digit } });
      else choose(digit);
    } else if (e.key === "e" && view.phase === "turn") act("end");
  };
  document.addEventListener("pointerup", letGo);
  document.addEventListener("pointercancel", letGo);
  document.addEventListener("keydown", key);

  root.innerHTML = `<h1 tabindex="-1">${t`Deep Dive`}</h1><p>${t`Shuffling…`}</p>`;
  (async () => {
    const now = round;
    try {
      const known = await ask("dive.library");
      if (now !== round) return;
      lib = dress(known);
      setup();
      $("h1").focus({ preventScroll: true });
    } catch (e) {
      fail(e, now);
    }
  })();
  return {
    unmount() {
      leave();
      delete document.body.dataset.scene;
      root.removeAttribute("aria-busy");
      document.removeEventListener("pointerup", letGo);
      document.removeEventListener("pointercancel", letGo);
      document.removeEventListener("keydown", key);
      sea.tint("sea");
    },
  };
}
