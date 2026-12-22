// Riptide, the duel in which both sides may answer. The engine in the worker
// owns the rules. This page draws the view it sends, offers only the moves it
// lists, and lets you name attackers and blockers all at once.
import { analysis, estimates } from "../analysis.js";
import { icon } from "../art.js";
import { critter } from "../crab.js";
import { memory } from "../duel/host.js";
import { glide, middle, stagehand } from "../duel/motion.js";
import {
  arrow,
  bend,
  beside,
  celebrate,
  deckTile,
  effort,
  fan,
  fill,
  finale,
  forget,
  heart,
  keep,
  lay,
  levels,
  noise,
  pile,
  posers,
  posing,
  surprise,
  tally,
  winnerOf,
  YOU,
} from "../duel/table.js";
import { music } from "../sound.js";
import { t, translate } from "../text.js";
import { escapeHtml } from "../ui.js";
import { sea } from "../water.js";
import { glyph } from "./art.js";
import {
  charm,
  crew,
  dressed,
  face,
  hidden,
  keywords,
  kinds,
  lands,
  palette,
  piece,
  spoken,
  terms,
  waiting,
} from "./cards.js";
import { host } from "./host.js";
import { more } from "./motion.js";

// The picture of each deck, the water it plays in and what the crab wears to it.
const looks = {
  patrol: { art: "gull", water: "storm", hat: "rain" },
  nightwatch: { art: "skull", water: "warlock", hat: "ghost" },
  fireship: { art: "flame", water: "warrior", hat: "warlock" },
  breakers: { art: "walrus", water: "druid", hat: "cousin" },
  springtide: { art: "sail", water: "hunter", hat: "knit" },
};
// The stages of a turn as the table shows them, with the engine's steps.
const stages = [
  [t`Main`, "main"],
  [t`Attack`, "attack", "charge"],
  [t`Block`, "block"],
  [t`Fight`, "clash"],
  [t`Second main`, "late"],
  [t`End`, "end"],
];
const lessons = [
  [
    t`Lands pay for everything`,
    t`Lay one each turn. The marks on a card show what it costs, and each land gives one mark a turn.`,
  ],
  [
    t`Creatures rest first`,
    t`They can attack from the turn after they arrive. Attackers turn sideways, and a creature lying sideways can’t block.`,
  ],
  [
    t`The other side picks the blocks`,
    t`You only choose who attacks. Whatever nobody blocks hits the player.`,
  ],
  [
    t`Damage is gone by the next turn`,
    t`A creature falls when one turn deals it as much damage as it has health.`,
  ],
  [
    t`Everything can be answered`,
    t`A spell waits on the stack until both sides let it happen. The last one cast happens first. You can cast instants at any time, also in the crab’s turn.`,
  ],
];

export function mount(root, { ask }) {
  let lib, view, match, best;
  let lifted; // The card in your hand that you touched last.
  let selected; // What you are about to use, and the targets you have picked for it.
  let aims = [];
  let named = new Map(); // Your attackers, or your blockers and whom each of them stops.
  let graveyard; // Whose graveyard lies open.
  let scene, rig, crab, stage, panel, sight;
  let small = []; // The little crabs on the setup screen.
  let busy = false;
  let silent; // The turn in which you don't want to be asked again.
  let rushing; // The turn you are ending without another stop.
  // Leaving a match outdates every answer still on its way from the worker.
  let round = 0;
  let dragged = false;
  let touch = false;
  root.className = "duel riptide";
  document.body.dataset.scene = "duel";
  const $ = (selector) => root.querySelector(selector);
  const slot = (selector, html) => fill($(selector), html);
  const card = (id) => lib.cards[id];
  const deckName = (d) => translate(d.name);
  function wait(on) {
    busy = on;
    root.setAttribute("aria-busy", on);
  }
  const drawer = keep("deckapod.riptide", () => lib.print);
  function save(now = view) {
    if (!match || now.phase === "over") drawer.empty();
    else drawer.put(match);
  }

  // ── Setup ───────────────────────────────────────────────────
  function leaveTable() {
    round++;
    wait(false);
    crab?.leave();
    rig?.remove();
    sight?.disconnect();
    for (const s of small) s.remove();
    small = [];
    rig = crab = stage = scene = panel = undefined;
    document.body.classList.remove("danger");
    music(false);
  }
  function setup() {
    leaveTable();
    sea.tint("sea");
    const last = { level: 1, decks: [0, -1], ...match };
    const old = drawer.get();
    const { you, crab: its } = memory();
    const tile = (group, i, checked) => {
      const d = lib.decks[i];
      const look = d
        ? { crew: crew(d.colors), art: glyph(looks[d.id].art), name: deckName(d), blurb: translate(d.blurb) }
        : { ...surprise, crew: "neutral", art: glyph("chest") };
      return deckTile(group, look, i, checked);
    };
    const all = lib.decks.map((_, i) => i);
    root.innerHTML = `
      <div class="lounge"><div class="lounge-crab"></div><div><h1 tabindex="-1">${t`Riptide`}</h1>
        <p>${t`A duel in which nothing is safe until both sides let it happen. Answer the crab’s moves, and expect it to answer yours.`}</p>
        ${tally(you, its)}
        ${old ? `<button type="button" class="primary" data-do="resume">${t`Resume your match`}</button>` : ""}</div></div>
      <details class="rt-lessons"${old || match ? "" : " open"}><summary>${t`The rules in a minute`}</summary>
        <dl>${lessons.map(([head, words]) => `<div><dt>${head}</dt><dd>${words}</dd></div>`).join("")}</dl></details>
      <form class="duel-setup">
        <fieldset><legend>${t`Your deck`}</legend><div class="decks">${all.map((i) => tile("mine", i, i === last.decks[0])).join("")}</div>
          <div class="deck-cards"></div></fieldset>
        <fieldset><legend>${t`The crab’s deck`}</legend><div class="decks slim">${[-1, ...all]
          .map((i) => tile("theirs", i, i === last.decks[1]))
          .join("")}</div></fieldset>
        <fieldset><legend>${t`The crab’s mood`}</legend><div class="levels">${levels
          .map((l, i) => posing("level", l, i, i === last.level))
          .join("")}</div></fieldset>
        <button type="submit" class="primary huge">${t`Deal the cards`}</button>
      </form>`;
    small = posers(root);
    const form = $("form");
    const dress = () => {
      const { hat, water } = looks[lib.decks[form.elements.theirs.value]?.id] ?? {};
      small[0].wear(hat);
      sea.tint(water ?? "sea");
    };
    const list = () => {
      const { cards } = lib.decks[form.elements.mine.value];
      $(".deck-cards").innerHTML =
        `<details><summary>${t`All ${cards.reduce((sum, [, n]) => sum + n, 0)} cards`}</summary><div class="spread-cards">${cards
          .map(
            ([id, n]) =>
              `<span class="copy">${face(card(id))}<small>${n === 1 ? t`One copy` : t`${n} copies`}</small></span>`,
          )
          .join("")}</div></details>`;
    };
    form.onchange = ({ target }) => {
      if (target.name === "mine") list();
      if (target.name === "theirs") {
        dress();
        small[0].gesture("nod");
      }
      if (target.name === "level") small[Number(target.value) + 1].gesture("jump");
    };
    form.onsubmit = (e) => {
      e.preventDefault();
      const theirs = Number(form.elements.theirs.value);
      begin({
        decks: [
          Number(form.elements.mine.value),
          theirs < 0 ? Math.floor(Math.random() * lib.decks.length) : theirs,
        ],
        level: Number(form.elements.level.value),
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
      const { decks, seed, moves } = next;
      const start = await ask("riptide.start", { setup: { decks, seed, moves } });
      if (now !== round) return;
      leaveTable();
      view = start;
      match = next;
      match.diary ??= { staff: {}, mourned: [], log: [], lives: {} };
      rest();
      silent = rushing = undefined;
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
    root.innerHTML = `<h1 tabindex="-1">${t`Riptide`}</h1><p class="error" role="alert">${t`The match stopped.`} ${escapeHtml(e.message)}</p>
      <button type="button" class="btn" data-do="setup">${t`Start again`}</button>`;
  }

  // Set the table once. A match only ever changes what lies on it.
  function sit() {
    const { hat, water } = looks[lib.decks[view.crab.deck].id];
    sea.tint(water);
    const heap = (seat) =>
      `<div class="pile" data-pile="${seat}"><div class="rt-deck"></div><button type="button" class="link rt-grave" data-grave="${seat === YOU ? "you" : "crab"}"></button></div>`;
    root.innerHTML = `<div class="den">
      <div class="den-bar"><h1 tabindex="-1">${t`Riptide`}</h1><button type="button" class="chip" data-do="setup">${icon("reset")}<span>${t`New match`}</span></button></div>
      <div class="scene">
        <div class="far">
          <div class="plaque theirs" data-life="1"></div>
          <button type="button" class="foe" data-id="h1"><span class="rig"></span></button>
          <p class="bubble" role="status"></p>
          ${heap(1)}
        </div>
        <div class="mat"><i class="rim"></i>
          <div class="rt-stack"><small>${t`Stack`}</small><div class="rt-pile" data-row="stack"></div></div>
          <div class="shelf" data-row="1"></div>
          <div class="middle"><span class="rt-stages"></span><span class="say" role="status"></span></div>
          <div class="shelf" data-row="0"></div>
          <button type="button" class="end" data-do="go"><b></b></button>
          <button type="button" class="chip rt-also" data-do="also" hidden></button>
          <div class="talk" hidden></div>
        </div>
        <div class="near">
          <div class="home"><div class="plaque ours" data-life="0"></div></div>
          <div class="grip" data-row="hand"></div>
          ${heap(0)}
        </div>
        <svg class="rt-ties" aria-hidden="true"></svg>
        ${arrow}
        <div class="peek" hidden></div>
      </div>
      <section aria-label="${t`Analysis`}"></section></div>`;
    scene = $(".scene");
    rig = critter($(".rig"), { cards: view.crab.hand.length, hat });
    crab = host($(".foe"), rig, $(".bubble"), {
      lib,
      hat,
      diary: match.diary,
      find: (id) => scene.querySelector(`[data-id="${id}"]`),
    });
    const cocky = () => crab.cocky;
    stage = stagehand(scene, {
      rig,
      lib: card,
      make: {
        card: (id) => (id === null ? hidden : face(card(id))),
        unit: (u) => piece(u, card(u.card), { cards: lib.cards }),
      },
      cocky,
      palette,
      more: more(scene, { lib: card, rig, tie, cocky }),
    });
    panel = analysis($("section"), {
      flow: true,
      shown(ranking) {
        best = ranking?.rows[0].move.action;
        mark();
      },
      peeked: () => crab.asked(),
    });
    sight = new ResizeObserver(() => scene && !busy && ties());
    sight.observe(scene);
  }

  // ── Words ───────────────────────────────────────────────────
  const bold = (text) => `<b>${escapeHtml(text)}</b>`;
  const whom = ({ id, card: what, seat }) => {
    if (what === null || what === undefined) return seat === YOU ? t`you` : t`the crab`;
    const tag = crab.nameOf(id);
    return escapeHtml(tag ? `${card(what).name} (${tag})` : card(what).name);
  };
  const all = (list) => new Intl.ListFormat(document.documentElement.lang).format(list);
  // What a move is called, as markup.
  function phrase(a) {
    if (!a) return t`A choice`;
    const what = Number.isInteger(a.card) ? bold(card(a.card).name) : "";
    const on = (head) =>
      !a.aims?.length
        ? head
        : a.aims.length > 1
          ? t`${head}: ${whom(a.aims[0])} against ${whom(a.aims[1])}`
          : t`${head} on ${whom(a.aims[0])}`;
    switch (a.type) {
      case "keep":
        return t`Keep the hand`;
      case "again":
        return t`A new hand`;
      case "land":
        return t`Lay ${what}`;
      case "cast":
      case "aim":
        return on(what);
      case "use":
        return on(t`Use ${bold(whom(a.from))}`);
      case "attack":
        return a.units.length ? t`Attack with ${all(a.units.map((u) => bold(whom(u))))}` : t`No attack`;
      case "block":
        return a.units.length
          ? a.units.map(([b, u]) => t`${bold(whom(b))} blocks ${whom(u)}`).join(", ")
          : t`No block`;
      case "discard":
        return t`Discard ${what}`;
      case "sacrifice":
        return t`Give up ${bold(whom(a.from))}`;
      case "scry":
        return a.sink ? t`${what} to the bottom` : t`${what} stays on top`;
      default:
        return a.asked
          ? what
            ? t`Let ${what} happen`
            : t`No answer`
          : a.attack
            ? t`To the attack`
            : a.step === "main" || a.step === "late"
              ? t`End turn`
              : t`Carry on`;
    }
  }
  // List what happened beside the table, and in the match for later.
  function note(text, kind) {
    panel.note(text, kind);
    match.diary.log.push({ text, kind });
  }
  function record({ seat, action, events }) {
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
    } else if (view.phase === "opening") {
      if (action.type === "again") note(t`The crab takes a new hand`);
    } else if (action && !["pass", "discard"].includes(action.type) && action.units?.length !== 0)
      note(phrase(action));
    const fell = events.filter((e) => e.event === "death" || e.event === "exile");
    for (const e of events) {
      if (e.event === "counter") note(t`${bold(card(e.card).name)} is countered`, "fell");
      if (e.event === "fizzle") note(t`${bold(card(e.card).name)} has no target left`, "fell");
      if (e.event === "discard")
        note(
          e.seat === YOU
            ? t`You discard ${bold(card(e.card).name)}`
            : t`The crab discards ${bold(card(e.card).name)}`,
        );
    }
    if (fell.length)
      note(t`Fallen: ${fell.map((e) => whom({ id: e.unit, card: e.card })).join(", ")}`, "fell");
    for (const e of events)
      if (e.event === "turn") note(e.seat === YOU ? t`Your turn` : t`The crab’s turn`, "turn");
  }

  // ── Table ───────────────────────────────────────────────────
  const sourceOf = (a) => (a.hand !== undefined ? `c${a.hand}` : a.from?.id);
  // Of equal cards in your hand, the moves only name the first.
  const twin = (source) => {
    if (source?.[0] !== "c") return source;
    const { hand } = view.you;
    return `c${hand.findIndex((h) => h.card === hand[source.slice(1)]?.card)}`;
  };
  // The moves that start from something, narrowed down by the targets picked so far.
  const from = (source) =>
    view.actions.filter(
      (a) => sourceOf(a) === twin(source) && aims.every((id, i) => (a.aims?.[i] ?? a.to)?.id === id),
    );
  const targetOf = (a) => (a.type === "block" ? a.to : a.aims?.[aims.length]);
  const passing = () => view.actions.find((a) => a.type === "pass");
  function rest() {
    selected = best = graveyard = undefined;
    aims = [];
    named = new Map();
  }

  // Decisions made on the table itself: the opening hand, a look at cards, the end.
  function decision(yours) {
    const { phase, outcome, choice } = view;
    if (phase === "over" && !graveyard) return finale(outcome, crab.mourned(), t`Change decks`);
    const cards = (list, attrs = () => "") =>
      `<div class="offer">${list.map((id, i) => `<button type="button" ${attrs(i)} aria-label="${escapeHtml(spoken(card(id)))}">${face(card(id))}</button>`).join("")}</div>`;
    if (yours && phase === "opening") {
      const { hand, again } = view.you;
      const n = hand.filter((h) => card(h.card).kind === "land").length;
      const other = view.actions.some((a) => a.type === "again");
      return `<h2>${t`Your opening hand`}</h2>
        <p>${n === 1 ? t`One land.` : t`${n} lands.`} ${n < 2 ? t`That is very few.` : n > 5 ? t`That is a lot.` : t`That will do.`} ${view.first === YOU ? t`You go first and draw no card for it.` : t`You go second.`}</p>
        ${cards(hand.map((h) => h.card))}
        <div class="buttons"><button type="button" class="primary" data-do="keep">${t`Keep them all`}</button>
        ${other ? `<button type="button" class="btn" data-do="renew">${t`New hand of ${6 - again} cards`}</button>` : ""}</div>`;
    }
    if (yours && choice?.type === "scry") {
      const [stay] = view.actions;
      return `<h2>${t`The top of your deck`}</h2>${cards([stay.card])}
        <div class="buttons">${view.actions
          .map(
            (a) =>
              `<button type="button" class="${a.sink ? "btn" : "primary"}" data-act="${a.index}">${a.sink ? t`To the bottom` : t`Leave it on top`}</button>`,
          )
          .join("")}</div>`;
    }
    // A card in a graveyard is aimed at right there.
    const buried = yours && selected ? from(selected).filter((a) => targetOf(a)?.id[0] === "g") : [];
    if (buried.length)
      return `<h2>${t`Which one?`}</h2>${cards(
        buried.map((a) => targetOf(a).card),
        (i) => `data-act="${buried[i].index}"`,
      )}<div class="buttons"><button type="button" class="btn" data-do="close">${t`Cancel`}</button></div>`;
    if (graveyard) {
      const { grave } = view[graveyard];
      return `<h2>${graveyard === "you" ? t`Your graveyard` : t`The crab’s graveyard`}</h2>${cards(grave)}
        <div class="buttons"><button type="button" class="btn" data-do="close">${t`Close`}</button></div>`;
    }
    return "";
  }
  const purse = (p) =>
    `<span class="rt-field">${lands(p.lands, lib.cards)}<b class="rt-sum" title="${t`Lands ready to pay`}">${p.mana}/${p.land}</b></span>`;

  function draw() {
    view.actions.forEach((a, i) => {
      a.index = i;
    });
    const { you, crab: its } = view;
    slot(
      ".theirs",
      `${heart(its.health)}${purse(its)}<small class="who">${escapeHtml(deckName(lib.decks[its.deck]))}</small>`,
    );
    slot(
      ".ours",
      `<button type="button" class="medal crew-${crew(lib.decks[you.deck].colors)}" data-id="h0" aria-label="${t`You, ${you.health} health`}">${glyph("captain")}</button>${heart(you.health)}${purse(you)}`,
    );
    $(".foe").setAttribute(
      "aria-label",
      t`The crab, ${its.health} health, ${its.hand.length} cards in its hand`,
    );
    for (const [seat, side, who] of [
      [1, its, "crab"],
      [0, you, "you"],
    ]) {
      slot(`[data-pile="${seat}"] .rt-deck`, pile(side.left));
      const grave = $(`[data-grave="${who}"]`);
      grave.hidden = !side.grave.length;
      grave.textContent = t`${side.grave.length} in the graveyard`;
      const shelf = $(`.shelf[data-row="${seat}"]`);
      const loose = side.charms.filter((c) => !c.host);
      shelf.style.setProperty("--crowd", side.board.length + loose.length * 0.8);
      lay(shelf, [
        ...side.board.map((u) => ({
          key: u.id,
          html: piece(u, card(u.card), { tag: crab.nameOf(u.id), cards: lib.cards }),
        })),
        ...loose.map((c) => ({ key: c.id, html: charm(c, card(c.card)) })),
      ]);
    }
    lay(
      $(".rt-stack .rt-pile"),
      view.stack.map((item) => ({ key: item.id, html: waiting(item, card(item.card)) })),
    );
    $(".mat").classList.toggle("rt-fog", view.fog);
    const copies = {};
    lay(
      $(".grip"),
      view.phase === "opening"
        ? []
        : you.hand.map((h) => {
            copies[h.card] = (copies[h.card] ?? 0) + 1;
            return {
              key: `${h.card}.${copies[h.card]}`,
              html: `<button type="button" class="grip-card" data-hand data-card="${h.card}" aria-label="${escapeHtml(spoken(card(h.card)))}">${face(card(h.card))}</button>`,
            };
          }),
    );
    rig.hold(view.phase === "over" && view.outcome.won === YOU ? 0 : its.hand.length);
    const low = you.health > 0 && you.health <= 6 && view.phase !== "over";
    document.body.classList.toggle("danger", low);
    mark();
  }

  // Lines from spells to their targets and from blockers to attackers.
  function tie(from, to, kind) {
    const [a, b] = [from, to].map((id) => scene.querySelector(`[data-id="${id}"]`));
    if (!a || !b) return;
    const box = scene.getBoundingClientRect();
    const [p, q] = [a, b].map((el) => {
      const { x, y } = middle(el.querySelector(".critter") ?? el);
      return [x - box.x, y - box.y];
    });
    const lift = kind === "rt-blocks" ? 0 : -36;
    const path = document.createElementNS("http://www.w3.org/2000/svg", "path");
    path.setAttribute("class", kind);
    path.dataset.from = from;
    path.setAttribute(
      "d",
      `M${p[0]} ${p[1]}Q${(p[0] + q[0]) / 2} ${(p[1] + q[1]) / 2 + lift} ${q[0]} ${q[1]}`,
    );
    $(".rt-ties").append(path);
  }
  function ties() {
    $(".rt-ties").replaceChildren();
    if ($(".mat").classList.contains("covered")) return;
    for (const { id, aims } of view.stack) for (const to of aims) tie(id, to, "rt-aims");
    const blocks = [...view.you.board, ...view.crab.board].filter((u) => u.blocks);
    for (const u of blocks) tie(u.id, u.blocks, "rt-blocks");
    for (const [id, to] of named) if (to) tie(id, to, "rt-blocks");
  }

  // A creature that takes two to block, and has been given only one.
  const halfBlocked = () => {
    const stops = [...named.values()];
    return view.crab.board.find(
      (u) => u.keys.includes("menace") && stops.filter((id) => id === u.id).length === 1,
    );
  };
  // The words on the big button, and on the small one below it.
  function buttons(yours) {
    const pass = yours && passing();
    if (!pass) return [view.side === YOU ? t`End turn` : t`The crab’s turn`];
    if (view.naming && view.step === "attack")
      return named.size
        ? [t`Attack with ${named.size}`]
        : [t`No attack`, view.actions.length > 2 && t`Attack with all`];
    if (view.naming) return [named.size ? t`Block` : t`No block`];
    if (pass.asked) return [view.stack.length ? t`Let it happen` : t`Carry on`, t`Stop asking this turn`];
    return pass.attack ? [t`To the attack`, t`End turn`] : [t`End turn`];
  }
  function prompt(yours) {
    const { step, stack, choice } = view;
    if (view.phase !== "main") return "";
    if (!yours)
      return view.actor === 1
        ? `<span class="thinking">${t`The crab is thinking`}<i></i><i></i><i></i></span>`
        : "";
    if (choice)
      return {
        discard: choice.left > 1 ? t`Discard ${choice.left} cards.` : t`Discard a card.`,
        sacrifice: t`Give up one of your creatures.`,
        aim: choice.card !== undefined && t`Pick a target for ${escapeHtml(card(choice.card).name)}.`,
      }[choice.type];
    if (selected) {
      const next = from(selected)[0];
      if (!targetOf(next)) return t`Tap again to play it.`;
      if (next.type === "block") return t`Now pick whom it stops.`;
      return aims.length
        ? t`And the second target.`
        : touch
          ? t`Pick a glowing target.`
          : t`Pick a glowing target. Escape cancels.`;
    }
    if (view.naming && step === "attack") return named.size ? "" : t`Pick your attackers.`;
    if (view.naming) {
      const half = halfBlocked();
      if (half) return t`${escapeHtml(card(half.card).name)} needs a second blocker.`;
      return named.size ? "" : t`Pick a blocker, then whom it stops.`;
    }
    if (passing()?.asked) {
      const top = stack.at(-1);
      if (top)
        return top.seat === YOU
          ? t`Your ${bold(card(top.card).name)} waits. Add something?`
          : t`The crab wants ${bold(card(top.card).name)}. Your answer?`;
      if (step === "charge") return t`They are on their way. Do something first?`;
      if (step === "clash") return t`The blocks are set. Any tricks?`;
      return step === "end" ? t`The turn ends. Anything left to do?` : t`Do something first?`;
    }
    if (view.actions.length === 1) return t`Nothing left to do this turn.`;
    return view.actions.some((a) => a.type === "land") ? t`You can still lay a land.` : "";
  }
  // Everything that depends on the pointer or the analysis is only a class.
  function mark() {
    if (!scene) return;
    const yours = view.actor === YOU && !busy;
    const talk = decision(yours);
    slot(".talk", talk);
    $(".talk").hidden = !talk;
    $(".mat").classList.toggle("covered", Boolean(talk));
    const can = new Set(yours ? view.actions.map(sourceOf) : []);
    const options = yours && selected ? from(selected) : [];
    const loose = yours && view.choice?.type === "aim";
    const aim = new Set((loose ? view.actions : options).map((a) => targetOf(a)?.id));
    const good = new Set();
    if (yours && best) {
      good.add(sourceOf(best) ?? best.type);
      for (const a of best.aims ?? []) good.add(a.id);
      for (const u of (best.units ?? []).flat()) good.add(u.id);
      if (best.units && !best.units.length) good.add("pass");
    }
    fan($(".grip"));
    for (const el of scene.querySelectorAll("[data-hand], [data-id]")) {
      const id = el.dataset.hand === undefined ? el.dataset.id : `c${el.dataset.hand}`;
      el.classList.toggle("can", can.has(twin(id)) && !named.has(id));
      el.classList.toggle("aim", aim.has(id));
      el.classList.toggle("selected", selected === id || aims.includes(id));
      el.classList.toggle("hinted", good.has(id));
      el.classList.toggle("rt-named", named.has(id));
    }
    const [main, also] = buttons(yours);
    const pass = yours && passing();
    const end = $(".end");
    slot(".end b", main);
    end.disabled = !pass || view.phase !== "main";
    end.classList.toggle("ready", Boolean(pass) && (view.actions.length === 1 || named.size > 0));
    end.classList.toggle("hinted", good.has("pass"));
    end.classList.toggle("rt-answer", Boolean(pass?.asked));
    $(".rt-also").hidden = !also;
    $(".rt-also").textContent = also || "";
    $(".mat").classList.toggle("aiming", aim.size > 0 && !aim.has(undefined));
    const now = stages.findIndex((s) => s.includes(view.step, 1));
    slot(
      ".rt-stages",
      now < 0
        ? ""
        : stages
            .map(
              ([name], i) =>
                `<i${i === now ? ` class="${view.side === YOU ? "yours" : "its"}"` : ""}>${i === now ? name : ""}</i>`,
            )
            .join(""),
    );
    slot(".say", prompt(yours) || "");
    ties();
  }
  function render() {
    const focus = root.contains(document.activeElement)
      ? ["id", "hand", "do"].map((k) => [k, document.activeElement.dataset[k]]).find(([, v]) => v)
      : undefined;
    glide(scene, draw);
    if (focus && !root.contains(document.activeElement))
      root.querySelector(`[data-${focus[0]}="${focus[1]}"]`)?.focus({ preventScroll: true });
  }

  // ── A closer look ───────────────────────────────────────────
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
    const inHand = el.dataset.hand !== undefined;
    looking = setTimeout(
      () => {
        if (!el.isConnected || drag) return;
        const c = card(id);
        const u = [...view.you.board, ...view.crab.board].find((x) => x.id === el.dataset.id);
        const known = (u ?? c).keys.map((k) => keywords[k]);
        const list = known.map(([word, what]) => [word, what]);
        for (const [test, word, what] of terms)
          if (test.test(c.text) && !list.some(([other]) => other === word)) list.push([word, what]);
        if (c.kind === "instant")
          list.push([kinds.instant, t`Can be cast at any time, even in the middle of a fight.`]);
        if (c.kind === "sorcery" || c.kind === "enchantment")
          list.push([kinds[c.kind], t`Only in the main phases of your own turn.`]);
        if (u?.asleep) list.push([t`Just arrived`, t`Can’t attack yet, but it can block.`]);
        if (u?.held) list.push([t`Held down`, t`Stays sideways in its next turn.`]);
        for (const worn of u?.charms ?? []) list.push([escapeHtml(card(worn).name), card(worn).words]);
        box.hidden = true;
        if (inHand && !list.length) return;
        const tag = u && crab.nameOf(u.id);
        box.innerHTML = `${inHand ? "" : face(c, u)}${tag ? `<p>${t`Goes by ${escapeHtml(tag)}`}</p>` : ""}${list.length ? `<dl>${list.map(([k, v]) => `<div><dt>${k}</dt><dd>${v}</dd></div>`).join("")}</dl>` : ""}`;
        beside(box, el, scene, inHand);
      },
      inHand ? 350 : 220,
    );
  }

  // ── Playing ─────────────────────────────────────────────────
  async function rank(step) {
    const { moves } = await ask("riptide.rank", { step, ...effort });
    return estimates(moves, { label: (m) => phrase(m.action), noise });
  }
  // Put your decision up beside the table.
  let live; // Its ranking.
  function decide() {
    if (view.phase === "opening") return panel.pause(t`The analysis starts after the opening hand.`);
    const step = match.moves.length;
    panel.decide({
      title: t`Turn ${view.turn}`,
      acts: {
        play: {
          label: t`Play this`,
          before: true,
          run: async (id) => {
            if (view.naming) {
              const { action } = (await live).rows.find((r) => r.id === id).move;
              const units = action.units.map((u) => (Array.isArray(u) ? u.map((x) => x.id) : [u.id, null]));
              return declare(units);
            }
            return act(view.actions.find((a) => a.id === id)?.index);
          },
        },
      },
      rank: () => {
        const ranking = rank(step);
        live = ranking;
        return ranking;
      },
    });
  }

  async function show(step) {
    const now = round;
    const before = view;
    match.moves.push(step.plan);
    rest();
    peek();
    for (const el of scene.querySelectorAll(".leaving-hand")) el.classList.remove("leaving-hand");
    if (step.seat === YOU && step.action?.hand !== undefined) {
      const left = `c${step.action.hand}`;
      const card = twin(lifted) === left ? lifted : left;
      scene.querySelector(`[data-hand="${card.slice(1)}"]`)?.classList.add("leaving-hand");
    }
    lifted = undefined;
    record(step);
    mark();
    save(step.view);
    crab.brace(step, before);
    await stage.perform(step);
    if (now !== round) return;
    view = step.view;
    if (view.phase !== "over") crab.react(step, before);
    save();
    forget(scene);
    const { odds } = view;
    music(view.phase !== "over", 0.25 + Math.abs(odds - 0.5) + (view.turn > 14 ? 0.2 : 0));
    if (view.phase !== "over") return;
    const winner = winnerOf(view.outcome);
    crab.finish(winner);
    panel.finish();
    celebrate(winner);
  }
  // Whether you have already said that nothing comes from you here.
  const waved = () =>
    view.actor === YOU &&
    passing() &&
    (passing().asked ? silent === view.turn : rushing === view.turn && view.side === YOU);
  async function turn() {
    const now = round;
    const theirs = view.actor === 1;
    while (view.actor === 1 || waved()) {
      wait(true);
      render();
      let step;
      if (view.actor === YOU) step = await ask("riptide.act", { index: passing().index });
      else {
        if (view.phase !== "opening") crab.think();
        const { iterations } = levels[match.level];
        const start = performance.now();
        step = await ask("riptide.respond", { iterations });
        if (now !== round) return;
        // Nobody decides in no time at all. Letting something pass goes faster.
        const quiet = view.phase === "opening" || step.action?.type === "pass";
        const left = (quiet ? 120 : 450) - (performance.now() - start);
        if (left > 0) await new Promise((resolve) => setTimeout(resolve, left));
        if (now !== round) return;
        await crab.decide(quiet ? undefined : step.thought);
      }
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
  async function play(request) {
    if (busy || view.actor !== YOU) return;
    crab.eye();
    wait(true);
    const now = round;
    try {
      const step = await request();
      if (now !== round) return;
      await show(step);
      if (now !== round) return;
      await turn();
    } catch (e) {
      fail(e, now);
    }
  }
  const act = (index) => index !== undefined && play(() => ask("riptide.act", { index }));
  const declare = (pairs) => play(() => ask("riptide.declare", { pairs }));

  function choose(source) {
    lifted = source;
    const options = from(source);
    const [first] = options;
    if (!first) return drop();
    if (first.type === "attack") {
      if (!named.delete(source)) named.set(source, null);
      return mark();
    }
    const again = selected === source;
    if (first.type === "block") {
      const stood = named.delete(source);
      // Where there is only one attacker, there is nothing to choose.
      if (!stood && options.length === 1) named.set(source, first.to.id);
      selected = stood || again || options.length === 1 ? undefined : source;
      return mark();
    }
    aims = [];
    selected = undefined;
    if (targetOf(first)) selected = again ? undefined : source;
    // Cards overlap on a phone, so a first tap only lifts one to read it.
    else if (again || !touch || source[0] !== "c") return act(first.index);
    else selected = source;
    if (!touch) peek();
    mark();
  }
  function drop() {
    selected = graveyard = undefined;
    aims = [];
    mark();
  }
  /** Aim what is selected at something. Answers whether that was possible. */
  function aimAt(id) {
    const options = view.choice?.type === "aim" ? view.actions : selected ? from(selected) : [];
    const action = options.find((a) => targetOf(a)?.id === id);
    if (!action) return false;
    if (action.type === "block") {
      named.set(selected, id);
      drop();
    } else if (action.aims.length > aims.length + 1) {
      aims.push(id);
      mark();
    } else act(action.index);
    return true;
  }
  // A creature that is ready takes you straight to the attack.
  async function charge(id) {
    const pass = passing();
    if (!pass?.attack || !view.you.board.some((u) => u.id === id && u.ready)) return;
    await act(pass.index);
    if (!busy && view?.naming && view.step === "attack" && from(id).length) choose(id);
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
    resume: () => begin(drawer.get()),
    again: () => begin({ ...match, seed: Math.floor(Math.random() * 2 ** 32), moves: [], diary: undefined }),
    keep: () => act(view.actions.find((a) => a.type === "keep")?.index),
    renew: () => act(view.actions.find((a) => a.type === "again")?.index),
    close: drop,
    go: () => (view.naming ? declare([...named]) : act(passing()?.index)),
    also() {
      if (view.naming) {
        for (const a of view.actions) if (a.type === "attack") named.set(a.from.id, null);
        return mark();
      }
      if (passing().asked) silent = view.turn;
      else rushing = view.turn;
      return act(passing().index);
    },
  };
  root.onclick = (e) => {
    if (dragged) {
      dragged = false;
      return;
    }
    const el = e.target.closest("button");
    if (!el || el.disabled || el.closest(".analysis")) return;
    const { do: command, act: index, hand, id, grave } = el.dataset;
    if (command) return commands[command]();
    if (!view || !scene) return;
    if (grave) {
      graveyard = graveyard === grave ? undefined : grave;
      return mark();
    }
    if (id === "h1" && !el.classList.contains("aim")) return crab.poke();
    if (busy) return;
    if (index) return act(Number(index));
    if (touch) peek(el);
    if (view.actor !== YOU || view.phase !== "main") return;
    if (hand) return choose(`c${hand}`);
    if (!id || aimAt(id)) return;
    if (from(id).length || selected) return choose(id);
    charge(id);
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
    const el = e.target.closest("[data-hand],[data-id]");
    if (!el) return;
    const source = el.dataset.hand ? `c${el.dataset.hand}` : el.dataset.id;
    aims = [];
    lifted = source;
    const [move] = from(source);
    if (move && move.type !== "attack")
      drag = { source, el, x: e.clientX, y: e.clientY, at: e.clientX, tilt: 0, first: move, live: false };
  };
  function point(e) {
    const { el, first } = drag;
    if (!targetOf(first)) {
      // A held card swings behind the hand that moves it.
      drag.tilt = drag.tilt * 0.8 + Math.max(-24, Math.min(24, (e.clientX - drag.at) * 1.6)) * 0.2;
      drag.at = e.clientX;
      el.style.translate = `${e.clientX - drag.x}px ${e.clientY - drag.y}px`;
      el.style.setProperty("--swing", `${drag.tilt}deg`);
      return;
    }
    const start = el.getBoundingClientRect();
    const from = { x: start.x + start.width / 2, y: start.y + start.height / 3 };
    bend($(".arrow"), scene, from, { x: e.clientX, y: e.clientY });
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
      const aimed = Boolean(targetOf(drag.first));
      selected = aimed ? drag.source : undefined;
      if (aimed) named.delete(drag.source);
      scene.classList.add("dragging", aimed ? "aims" : "carries");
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
    const { live, first, y } = drag ?? {};
    if (!live) {
      drag = undefined;
      return;
    }
    dragged = true;
    setTimeout(() => {
      dragged = false;
    });
    if (!targetOf(first) && y - e.clientY > 70) {
      act(first.index);
      return release();
    }
    const id = document.elementFromPoint(e.clientX, e.clientY)?.closest?.("[data-id]")?.dataset.id;
    const aimed = targetOf(first);
    release();
    if (aimed && id && aimAt(id)) return;
    crab?.eye();
    crab?.dither();
    drop();
  };
  const key = (e) => {
    if (e.key !== "Escape" || !scene || !(selected || drag || graveyard || named.size)) return;
    if (!selected && !drag) named = new Map();
    release();
    crab.eye();
    crab.dither();
    drop();
  };
  document.addEventListener("pointerup", letGo);
  document.addEventListener("keydown", key);

  root.innerHTML = `<h1 tabindex="-1">${t`Riptide`}</h1><p>${t`Shuffling…`}</p>`;
  ask("riptide.library")
    .then(({ cards, decks }) => {
      if (round) return;
      lib = { cards: dressed(cards), decks, print: { cards, decks } };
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
