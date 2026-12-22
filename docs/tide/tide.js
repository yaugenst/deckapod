// The High Tide table. Poker hands pile up points against a rising sea, and
// shells change what the hands are worth. The crab plays the same run at a
// table of its own. A run is its seed and moves, so it survives a reload.
import { analysis } from "../analysis.js";
import { face, icon, mini, spoken, waves } from "../art.js";
import { critter } from "../crab.js";
import { play as sound } from "../sound.js";
import { number, percent, sentencesOf, t, translate } from "../text.js";
import { escapeHtml } from "../ui.js";
import { calm, sea } from "../water.js";
import { bottleArt, castle, guestArt, shellArt, starArt } from "./art.js";
import { big, counter } from "./count.js";
import { host, memory, remember } from "./host.js";

const MOST = 5; // Cards in one hand or discard.
const DEALS = 400; // For each decision in the analysis.
const store = "deckapod.tide";
const levels = [
  { name: t`Relaxed`, note: t`Plays on instinct and often drowns early.`, thought: 0, mood: "sleepy" },
  { name: t`Sharp`, note: t`Plays its best ideas through before it picks one.`, thought: 60, mood: "smug" },
  {
    name: t`Ruthless`,
    note: t`Does that four times as long. It mostly gets through the last night.`,
    thought: 240,
    mood: "angry",
  },
];
const rarities = { common: t`Common`, uncommon: t`Uncommon`, rare: t`Rare` };
const suits = ["♣", "♠", "♦", "♥"];
const ranks = "23456789TJQKA";
const one = { maximumFractionDigits: 1 };
const idOf = (action) => (typeof action === "string" ? action : JSON.stringify(action));

function saved() {
  try {
    return JSON.parse(localStorage.getItem(store)) || undefined;
  } catch {
    return undefined;
  }
}

export function mount(root, { ask }) {
  root.className = "tide";
  let lib;
  let run; // { seed, level, moves, chase, by, over }
  let view;
  let its; // The crab's run as far as it has got.
  let round = 0; // Goes up with every run. Answers for an older one are dropped.
  let picked = new Set(); // Cards by id.
  let chosen; // The thing the note is about: "shell:0", "bottle:1" or "guest".
  let hovered;
  let shown; // What the picked cards make.
  let asked = 0;
  let best; // The move to point out, while the analysis shows it.
  let busy = false;
  let hurry = false;
  let paid; // What the last tide brought in.
  let chasing = false;
  let panel, crab, count, posing;
  const $ = (selector) => root.querySelector(selector);
  const $$ = (selector) => [...root.querySelectorAll(selector)];

  const nameOf = {
    shell: (i) => escapeHtml(translate(lib.shells[i].name)),
    bottle: (i) => escapeHtml(translate(lib.bottles[i].name)),
    guest: (i) => escapeHtml(translate(lib.guests[i].name)),
    kind: (id) => translate(lib.kinds.find((k) => k.id === id).name),
  };
  const say = (text) => escapeHtml(translate(text));
  const tell = (text) => sentencesOf(text).map(say).join(" ");
  const pearls = (n) => (n === 1 ? t`1 pearl` : t`${n} pearls`);
  const pearl = `<i class="ht-pearl" aria-hidden="true"></i>`;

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
    crab?.remove();
    for (const one of posing ?? []) one.remove();
    for (const chip of document.querySelectorAll(".ht-pop")) chip.remove();
    crab = panel = posing = best = undefined;
    busy = hurry = chasing = false;
  }

  // ── Before a run ──────────────────────────────────────────────
  const lessons = [
    [
      () => face("AH"),
      t`Play poker hands`,
      t`Pick up to five cards. The hand sets the points and the mult, and every card in it adds its own points. The score is one times the other.`,
    ],
    [
      () => castle,
      t`Keep your castle dry`,
      t`You have four hands and three discards to pile up more points than the tide needs. Three tides make a night, and the third brings a guest who changes the rules.`,
    ],
    [
      () => shellArt(["snail", "#7a6fc2", "#d5ccff"]),
      t`Collect shells`,
      t`Between the tides the crab runs a stall. Shells change what your cards are worth, and they work from left to right. Stars raise one kind of hand, bottles change cards.`,
    ],
  ];
  function setup() {
    leave();
    sea.tint("sea");
    const old = saved();
    const { best: record, you, crab: lost, top } = memory();
    root.innerHTML = `
      <div class="lounge"><div class="lounge-crab"></div><div><h1 tabindex="-1">${t`High Tide`}</h1>
        <p>${t`Six nights, 18 tides, and each is higher than the last. The crab plays the same cards at the next table. Whoever keeps the water out longer wins.`}</p>
        ${
          record === undefined
            ? ""
            : `<p class="record">${t`Your best run: ${record} of ${lib.tides} tides`}<small>${t`Runs won against the crab: ${you} of ${you + lost}. Biggest hand: ${big(top)}.`}</small></p>`
        }
        ${old ? `<button type="button" class="primary" data-do="resume">${t`Resume your run`}</button>` : ""}</div></div>
      <form class="duel-setup">
        <fieldset><legend>${t`The crab’s mood`}</legend><div class="levels">${levels
          .map(
            ({ name, note, mood }, i) => `<label class="deck level">
              <input type="radio" name="level" value="${i}"${i === (old?.level ?? memory().level ?? 1) ? " checked" : ""}>
              <span class="level-crab" data-mood="${mood}"></span><b>${name}</b><small>${note}</small></label>`,
          )
          .join("")}</div></fieldset>
        <button type="submit" class="primary huge">${t`Let the tide in`}</button>
      </form>
      <div class="ht-lessons">${lessons.map(([art, title, text]) => `<div><span class="ht-lesson-art">${art()}</span><b>${title}</b><p>${text}</p></div>`).join("")}</div>`;
    posing = [
      critter($(".lounge-crab"), { cards: 3 }),
      ...$$(".level-crab").map((el) => critter(el, { cards: 0, mood: el.dataset.mood })),
    ];
    const form = $("form");
    form.onchange = ({ target }) => posing[Number(target.value) + 1].gesture("jump");
    form.onsubmit = (e) => {
      e.preventDefault();
      const level = Number(form.elements.level.value);
      remember({ level });
      begin({ seed: Math.floor(Math.random() * 2 ** 32), level, moves: [], chase: [] });
    };
  }

  async function begin(next) {
    leave();
    const now = round;
    try {
      const { seed, moves, chase, level } = next;
      const start = await ask("tide.start", { seed, moves, chase, thought: levels[level].thought });
      if (now !== round) return;
      ({ view } = start);
      its = start.rival;
      run = { by: "rank", ...next };
      picked = new Set();
      chosen = hovered = shown = paid = undefined;
      save();
      sit();
      let tide = -1;
      for (const [step, move] of start.story.entries()) {
        if (move.tide !== tide) panel.note(turnTitle(move.tide), "turn");
        ({ tide } = move);
        if (move.to !== undefined) continue;
        panel.recall(named(move), { title: title(move.tide), rank: () => rank(step) }, idOf(move.action));
      }
      render();
      // A phone has no room for the title above the table.
      if (innerWidth > 720) scrollTo(0, 0);
      else $(".booth").scrollIntoView();
      $("h1").focus({ preventScroll: true });
      crab.open(view, { fresh: !moves.length, level });
      decide(view.tide !== tide);
      keepPace();
    } catch (e) {
      fail(e, now);
    }
  }
  function fail(e, now = round) {
    if (now !== round) return;
    leave();
    run = undefined;
    save();
    root.innerHTML = `<h1 tabindex="-1">${t`High Tide`}</h1><p class="error" role="alert">${t`The run stopped.`} ${escapeHtml(e.message)}</p>
      <button type="button" class="btn" data-do="setup">${t`Start again`}</button>`;
  }

  // Set the table once. A run only changes what lies on it.
  function sit() {
    root.innerHTML = `<div class="heading">
        <div><h1 tabindex="-1">${t`High Tide`}</h1><p class="note ht-race" role="status"></p></div>
        <button type="button" class="btn" data-do="setup">${t`New run`}</button></div>
      <div class="workbench"><div class="play"><div class="booth"></div>
        <div class="felt ht-table">${waves()}
          <div class="ht-side"><ol class="ht-night"></ol>
            <div class="ht-gauge" aria-hidden="true"><i class="ht-mound"><i class="ht-castle">${castle}</i></i><i class="ht-water"></i></div>
            <p class="ht-score"></p>
            <div class="ht-stock"></div></div>
          <div class="ht-main">
            <div class="ht-things"><div class="ht-shelf"></div><div class="ht-kit"></div></div>
            <div class="ht-note"></div>
            <div class="ht-beach"><div class="ht-count"><p class="ht-kind" role="status"></p>
                <div class="ht-sum"><b class="ht-points"></b><i>×</i><b class="ht-mult"></b><strong class="ht-total"></strong></div></div>
              <div class="ht-sand"></div></div>
            <div class="ht-hand"></div>
            <div class="ht-do"></div>
            <div class="ht-stall" hidden></div>
          </div></div>
        <div class="ht-books">
          <details><summary>${t`What the hands are worth`}</summary><div class="ht-worth"></div></details>
          <details><summary>${t`Cards left to draw`}</summary><div class="ht-left"></div></details></div>
      </div><section aria-label="${t`Analysis`}"></section></div>`;
    crab = host($(".booth"), {
      lib,
      find: (key) => $(`[data-key="${key}"]`),
      seed: run.seed,
    });
    const now = round;
    count = counter({
      at: {
        card: (id) => id !== null && $(`[data-card="${id}"]`),
        shell: (i) => i !== null && $(`[data-shell="${i}"]`),
        points: $(".ht-points"),
        mult: $(".ht-mult"),
        sum: $(".ht-sum"),
        total: $(".ht-total"),
        gauge: $(".ht-gauge"),
        pearls: $(".ht-stock"),
      },
      rise: (score) => gauge(score),
      rushed: () => hurry,
      gone: () => now !== round,
    });
    panel = analysis($("section"), {
      flow: true,
      peeked: () => crab.feel("suspicious", "roll"),
      judged: ({ cost, best: { move } }) => crab.judged(cost, move),
      shown(ranking) {
        best = ranking?.rows[0].move.action;
        point();
      },
    });
    $(".ht-table").onpointerdown = shift;
  }

  // ── The analysis ──────────────────────────────────────────────
  const title = (tide) => t`Tide ${tide + 1}`;
  const turnTitle = (tide) => (tide % 3 ? title(tide) : `${t`Night ${tide / 3 + 1}`} · ${title(tide)}`);
  // A move as markup, for the analysis.
  function named({ action, cards, kind, shell, bottle, star }) {
    const what = typeof action === "string" ? action : Object.keys(action)[0];
    const hand = (cards ?? []).map(({ card }) => mini(card)).join(" ");
    if (what === "play") return `${nameOf.kind(kind)} <span class="ht-minis">${hand}</span>`;
    if (what === "discard") return t`Discard ${`<span class="ht-minis">${hand}</span>`}`;
    if (what === "pour") return `${nameOf.bottle(bottle)} <span class="ht-minis">${hand}</span>`;
    if (what === "sell") return t`Sell ${nameOf.shell(shell)}`;
    if (what === "reroll") return t`See new shells`;
    if (what === "leave") return t`On to the next tide`;
    if (what === "shift") return t`Move ${nameOf.shell(shell)}`;
    if (star) return t`Star: ${nameOf.kind(star)}`;
    return shell === undefined ? nameOf.bottle(bottle) : nameOf.shell(shell);
  }
  async function rank(step) {
    const now = step === run.moves.length ? undefined : step;
    const { moves, deals, phase } = await ask("tide.rank", { step: now, deals: DEALS });
    return {
      meta:
        moves.length === 1
          ? t`Your only move, on ${deals} decks`
          : t`${moves.length} moves, each on the same ${deals} decks`,
      legend:
        phase === "tide" ? [t`Beats this tide`, "", t`Drowns`] : [t`Beats the next tide`, "", t`Drowns`],
      hint: t`How many tides you would beat in the end if you played on like the relaxed crab. It knows only the cards you can see.`,
      lost: (sum) => t`${number(sum, one)} tides`,
      rows: moves.map((move) => {
        const beats = percent(move.beats);
        const close = move.cost <= Math.max(move.margin, 0.05);
        return {
          move,
          id: idOf(move.action),
          label: named(move),
          value: number(move.tides, { minimumFractionDigits: 1, maximumFractionDigits: 1 }),
          bar: [move.beats, 0, 1 - move.beats],
          title: beats,
          cost: move.cost,
          close,
          gap: move.cost < 0.05 ? t`Best` : number(-move.cost, one),
          detail: `<p>${phase === "tide" ? t`Beats this tide in ${beats} of the decks.` : t`Beats the next tide in ${beats} of the decks.`}${
            move.total === undefined ? "" : ` ${t`The hand makes ${big(move.total)}.`}`
          }${move.cost ? ` ${t`Costs ${number(move.cost, { maximumFractionDigits: 2 })} tides, give or take ${number(move.margin, { maximumFractionDigits: 2 })}.`}` : ""}</p>`,
        };
      }),
    };
  }
  function decide(turn) {
    if (view.phase === "won" || view.phase === "lost") return panel.finish();
    if (turn) panel.note(turnTitle(view.tide), "turn");
    const step = run.moves.length;
    panel.decide({
      title: title(view.tide),
      acts: {
        play: {
          label: t`Play this`,
          before: true,
          run(id) {
            $(".ht-table").scrollIntoView({ block: "nearest", behavior: calm.matches ? "auto" : "smooth" });
            act(id[0] === "{" ? JSON.parse(id) : id);
          },
        },
      },
      rank: () => rank(step),
    });
  }
  // Outline what the best move needs.
  function point() {
    for (const el of $$(".best")) el.classList.remove("best");
    if (!best || busy) return;
    const [what, value] = typeof best === "string" ? [best] : Object.entries(best)[0];
    const cards = (mask) =>
      view.hand.filter((_, i) => mask & (1 << i)).map(({ id }) => `[data-card="${id}"]`);
    const at = {
      play: () => [...cards(value), '[data-do="play"]'],
      discard: () => [...cards(value), '[data-do="discard"]'],
      pour: () => [...cards(value.cards), `[data-bottle="${value.bottle}"]`],
      buy: () => [`[data-buy="${value}"]`],
      sell: () => [`[data-shell="${value}"]`],
      reroll: () => ['[data-do="reroll"]'],
      leave: () => ['[data-do="leave"]'],
      shift: () => [`[data-shell="${value.from}"]`],
    }[what]();
    for (const selector of at) $(selector)?.classList.add("best");
  }

  // ── Drawing the table ─────────────────────────────────────────
  // Whatever has a key glides from where it was. New cards come from the deck.
  function glide(change) {
    const was = new Map($$("[data-key]").map((el) => [el.dataset.key, el.getBoundingClientRect()]));
    change();
    if (calm.matches) return;
    const felt = $(".ht-table").getBoundingClientRect();
    const deck = { x: felt.right - 60, y: felt.bottom - 130, width: 70 };
    let news = 0;
    for (const el of $$("[data-key]")) {
      const { key } = el.dataset;
      const old = was.get(key) ?? (key[0] === "c" ? deck : undefined);
      const now = el.getBoundingClientRect();
      if (!old || !now.width || (Math.abs(old.x - now.x) < 2 && Math.abs(old.y - now.y) < 2)) continue;
      const fresh = old === deck;
      if (fresh && !news) sound("card", 1);
      const [dx, dy] = [old.x + old.width / 2 - now.x - now.width / 2, old.y - now.y];
      el.animate(
        [
          {
            translate: `${dx}px ${dy}px`,
            rotate: fresh ? "14deg" : "0deg",
            scale: Math.min(1.4, old.width / now.width),
          },
          { translate: "0 0", rotate: "0deg", scale: 1 },
        ],
        {
          duration: fresh ? 330 : 260,
          delay: fresh ? 55 * news++ : 0,
          easing: "cubic-bezier(.3,.8,.3,1)",
          fill: "backwards",
        },
      );
    }
  }

  const cardHtml = ({ id, card, coat, blank }) => {
    const about = coat === "none" ? "" : `, ${say(coatOf(coat).name)}`;
    return `<button type="button" class="card ht-card${blank ? " blank" : ""}" data-key="c${id}" data-card="${id}" data-coat="${coat}"
      aria-pressed="${picked.has(id)}" aria-label="${spoken(card)}${about}">${face(card)}${coat === "none" ? "" : `<i class="ht-coat" aria-hidden="true"></i>`}</button>`;
  };
  const coatOf = (id) => lib.coats.find((c) => c.id === id);

  // How high the sand is. The water stands at three quarters of the gauge.
  function gauge(score = view.score, target = view.target) {
    const share = Math.min(1, score / target);
    $(".ht-gauge").style.setProperty("--sand", share);
    $(".ht-score").innerHTML = `<b>${big(score)}</b><span>${t`of ${big(target)}`}</span>`;
  }

  function side() {
    const { tide, guest, heights, hands, discards, phase } = view;
    const tonight = Math.floor(Math.min(tide, lib.tides - 1) / 3) * 3;
    const unknown = phase === "stall" && tide % 3 === 0;
    $(".ht-night").innerHTML = `<li class="ht-title">${t`Night ${tonight / 3 + 1}`}</li>${heights
      .map((height, i) => {
        const at = tonight + i;
        const state = at < tide ? "done" : at === tide ? "now" : "";
        // A new night only shows its guest once it has begun.
        const who =
          i === 2 && unknown
            ? `<span class="quiet" title="${t`Nobody knows yet who comes tonight.`}">?</span>`
            : i === 2
              ? `<button type="button" class="ht-guest" data-thing="guest" aria-label="${nameOf.guest(guest.guest)}">${guestArt(lib.guests[guest.guest].id)}</button>`
              : "";
        return `<li class="${state}"${state === "now" ? ' aria-current="step"' : ""}><span>${big(height)}</span>${state === "done" ? icon("check") : who}</li>`;
      })
      .join("")}`;
    $(".ht-stock").innerHTML =
      `<p><span>${t`Hands`}</span><b>${hands}</b></p><p><span>${t`Discards`}</span><b>${discards}</b></p>
      <p class="ht-money"><span>${t`Pearls`}</span><b>${pearl}${view.pearls}</b></p>`;
    root.style.setProperty("--night", tonight / 15);
  }

  const chip = (thing, key, art, label, extra = "", pressed = chosen === thing) =>
    `<button type="button" class="ht-thing${extra}" data-thing="${thing}" data-key="${key}" aria-pressed="${pressed}" aria-label="${label}">${art}</button>`;
  function shelf() {
    const { shelf, kit } = view;
    const mine = shelf.map(({ shell, shut }, i) =>
      chip(
        `shell:${i}`,
        `s${shell}`,
        shellArt(lib.shells[shell].look),
        `${nameOf.shell(shell)}${shut ? `, ${t`held shut`}` : ""}`,
        shut ? " shut" : "",
      ).replace("<button", `<button data-shell="${i}"`),
    );
    const free = (n, title) =>
      Array.from({ length: n }, () => `<span class="ht-free" title="${title}"></span>`);
    $(".ht-shelf").innerHTML = [...mine, ...free(lib.shelf - shelf.length, t`Room for a shell`)].join("");
    $(".ht-kit").innerHTML = [
      ...kit.map((b, i) =>
        chip(`bottle:${i}`, `b${b}`, bottleArt(lib.bottles[b]), nameOf.bottle(b)).replace(
          "<button",
          `<button data-bottle="${i}"`,
        ),
      ),
      ...free(lib.kit - kit.length, t`Room for a bottle`),
    ].join("");
  }

  // One line on whatever you point at or have chosen, with what you can do.
  function note() {
    const thing = hovered ?? chosen;
    const [what, i] = thing?.split(":") ?? [];
    const parts = {
      shell() {
        const mine = view.shelf[i];
        const { shell, text, price, shut } = mine;
        const tools =
          thing === chosen
            ? `<span class="ht-tools">${view.shelf.length > 1 ? `<button type="button" class="ht-tool turned" data-do="left" aria-label="${t`Move to the left`}"${Number(i) ? "" : " disabled"}>${icon("arrow")}</button><button type="button" class="ht-tool" data-do="right" aria-label="${t`Move to the right`}"${Number(i) < view.shelf.length - 1 ? "" : " disabled"}>${icon("arrow")}</button>` : ""}
              <button type="button" class="ht-tool wide" data-do="sell">${t`Sell for ${price}`} ${pearl}</button></span>`
            : "";
        return [
          nameOf.shell(shell),
          `${shut ? `<em>${t`The guest holds it shut for this hand.`}</em> ` : ""}${tell(text)}`,
          tools,
        ];
      },
      bottle() {
        const { cards, text } = lib.bottles[view.kit[i]];
        const n = picked.size;
        const ready = cards ? view.phase === "tide" && n > 0 && n <= cards : true;
        const hint =
          !cards || ready
            ? ""
            : view.phase === "tide"
              ? t`Pick the cards first.`
              : t`Use it while a tide is in.`;
        const tools =
          thing === chosen
            ? `<span class="ht-tools"><button type="button" class="ht-tool wide" data-do="pour"${ready ? "" : " disabled"}>${t`Open it`}</button></span>`
            : "";
        return [nameOf.bottle(view.kit[i]), `${tell(text)} ${hint ? `<em>${hint}</em>` : ""}`, tools];
      },
      guest() {
        const { guest, here, text } = view.guest;
        return [
          nameOf.guest(guest),
          `${here ? "" : `<em>${view.phase === "stall" && view.tide % 3 === 2 ? t`Comes with the next tide.` : t`Comes with the third tide tonight.`}</em> `}${tell(text)}`,
          "",
        ];
      },
      card() {
        const { card, coat } = view.hand.find((c) => c.id === Number(i)) ?? {};
        if (!card || coat === "none") return;
        return [`${mini(card)} ${say(coatOf(coat).name)}`, tell(coatOf(coat).text), ""];
      },
    };
    const said =
      parts[what]?.() ??
      (view.guest.here || (view.phase === "stall" && view.tide % 3 === 2) ? parts.guest() : undefined);
    $(".ht-note").innerHTML = said
      ? `<p><b>${said[0]}</b> ${said[1]}</p>${said[2]}`
      : `<p class="quiet">${view.shelf.length ? t`Shells work from left to right. Drag one to move it.` : view.phase === "stall" ? t`The shells you buy go up here.` : t`Your shelf is empty. The stall opens after this tide.`}</p>`;
  }

  function sum() {
    const { mult, points, kind, level, stale } = shown ?? {};
    $(".ht-sum").className = `ht-sum${shown ? "" : " empty"}${stale ? " stale" : ""}`;
    $(".ht-points").textContent = shown ? big(points) : "0";
    $(".ht-mult").textContent = shown ? big(mult) : "0";
    $(".ht-total").textContent = "";
    const need = view.guest.here && lib.guests[view.guest.guest].id === "walrus" ? 5 : 0;
    $(".ht-kind").innerHTML = shown
      ? `${nameOf.kind(kind)}${level > 1 ? `<small title="${t`Stars: ${level - 1}`}">★ ${level - 1}</small>` : ""}${stale ? `<small>${t`scores nothing twice`}</small>` : ""}`
      : `<span class="quiet">${need ? t`Pick five cards` : t`Pick up to five cards`}</span>`;
    const scoring = new Set(shown?.scoring);
    for (const el of $$(".ht-hand [data-card]"))
      el.classList.toggle(
        "idle",
        picked.has(Number(el.dataset.card)) && !scoring.has(Number(el.dataset.card)),
      );
    const can = (name, ready) => {
      const button = $(`[data-do="${name}"]`);
      if (button) button.disabled = !ready;
    };
    can("play", shown?.play);
    can("discard", shown?.discard);
  }

  function hand() {
    const cards = [...view.hand];
    if (run.by === "suit") {
      const place = ({ card }) => "SHCD".indexOf(card[1]) * 20 - ranks.indexOf(card[0]);
      cards.sort((a, b) => place(a) - place(b));
    }
    $(".ht-hand").innerHTML = cards.map((c) => `<span>${cardHtml(c)}</span>`).join("");
    $(".ht-do").innerHTML = `<span class="ht-sort" role="group" aria-label="${t`Sort by`}">
        <button type="button" data-by="rank" aria-pressed="${run.by === "rank"}">${t`Rank`}</button><button type="button" data-by="suit" aria-pressed="${run.by === "suit"}">${t`Suit`}</button></span>
      <button type="button" class="on-felt" data-do="discard" disabled>${t`Discard`}</button>
      <button type="button" class="primary" data-do="play" disabled>${t`Play hand`}</button>`;
  }

  const starText = (kind) => {
    const { star } = lib.kinds.find((k) => k.id === kind);
    return t`+${star[0]} points and +${star[1]} mult for this hand, for the rest of the run.`;
  };
  function stall() {
    const { offers, reroll } = view;
    const wares = offers.map((ware, i) => {
      const { price, legal } = ware;
      const [key, art, name, kind, text] =
        ware.shell !== undefined
          ? [
              `s${ware.shell}`,
              shellArt(lib.shells[ware.shell].look),
              nameOf.shell(ware.shell),
              rarities[lib.shells[ware.shell].rarity],
              tell(lib.shells[ware.shell].text),
            ]
          : ware.star
            ? [`t${ware.star}`, starArt(), nameOf.kind(ware.star), t`Star`, starText(ware.star)]
            : [
                `b${ware.bottle}`,
                bottleArt(lib.bottles[ware.bottle]),
                nameOf.bottle(ware.bottle),
                t`Bottle`,
                tell(lib.bottles[ware.bottle].text),
              ];
      const full = !legal && price <= view.pearls ? t`No room` : "";
      return `<div class="ht-ware ${ware.shell === undefined ? "other" : lib.shells[ware.shell].rarity}"><span data-key="${key}">${art}</span>
        <b>${name}</b><small>${kind}</small><p>${text}</p>
        <button type="button" class="btn" data-buy="${i}"${legal ? "" : " disabled"} aria-label="${t`Buy ${name} for ${pearls(price)}`}">${full || `${price} ${pearl}`}</button></div>`;
    });
    const income =
      paid &&
      [
        [t`Tide`, paid.reward],
        [t`Hands left`, paid.hands],
        [t`Interest`, paid.interest],
        [t`Gilded cards`, paid.gilded],
      ].filter(([, n]) => n);
    $(".ht-stall").innerHTML = `<div class="ht-sign"><h2 tabindex="-1">${t`The crab’s stall`}</h2>
        ${income ? `<p class="ht-income">${income.map(([what, n]) => `<span>${what} <b>+${n}</b></span>`).join("")}</p>` : ""}</div>
      <div class="ht-wares">${wares.join("")}</div>
      <div class="ht-do"><button type="button" class="on-felt" data-do="reroll"${reroll.legal ? "" : " disabled"}>${t`New shells for ${reroll.price}`} ${pearl}</button>
        <button type="button" class="primary" data-do="leave">${t`Next tide: ${big(view.target)}`}</button></div>`;
  }

  // ── The race ──────────────────────────────────────────────────
  const finished = () => view.phase === "won" || view.phase === "lost";
  const beaten = () => its.results.filter((r) => r.beaten).length;
  // Only what the crab did on tides you are done with, so it gives nothing away.
  function race() {
    const done = view.tide + (view.phase === "lost" ? 1 : 0);
    const known = its.results.filter((r) => finished() || r.tide < done);
    const last = known.at(-1);
    const at = $(".ht-race");
    if (!last) at.textContent = t`The crab plays the same cards at the next table.`;
    else if (!last.beaten) at.textContent = t`The crab drowned on tide ${last.tide + 1}.`;
    else if (last.tide < done - 1) at.textContent = t`The crab is still playing tide ${last.tide + 2}.`;
    else
      at.textContent = last.hands
        ? last.hands > 1
          ? t`The crab beat tide ${last.tide + 1} with ${last.hands} hands to spare.`
          : t`The crab beat tide ${last.tide + 1} with a hand to spare.`
        : t`The crab beat tide ${last.tide + 1} with its last hand.`;
    return last;
  }
  // The crab keeps pace: it finishes the tide you are on, and once you are done
  // it plays its run to the end.
  async function keepPace() {
    if (chasing) return;
    chasing = true;
    const now = round;
    const mine = run;
    try {
      while (now === round) {
        const open = its.phase === "tide" || its.phase === "stall";
        if (!open || (!finished() && its.tide > view.tide)) break;
        const next = await ask("tide.chase", { tide: finished() ? lib.tides : view.tide, within: 300 });
        if (now !== round || !next) return;
        its = next;
        mine.chase = its.moves;
        save();
        race();
        if (finished()) ending();
      }
    } catch (e) {
      fail(e, now);
    } finally {
      if (now === round) chasing = false;
    }
  }

  function ending() {
    const mine = view.phase === "won" ? lib.tides : view.tide;
    const open = its.phase === "tide" || its.phase === "stall";
    const theirs = beaten();
    // Even on a tie of tides somebody was closer to the next one.
    const last = its.results.at(-1);
    const share = view.phase === "won" ? 1 : view.score / view.target;
    const their = last && !last.beaten ? last.score / last.target : 1;
    const ahead = mine - theirs || Math.sign(share - their);
    const verdict = open
      ? t`The crab is still playing. So far it has beaten ${theirs}.`
      : ahead > 0
        ? t`The crab beat ${theirs}. You win.`
        : ahead < 0
          ? t`The crab beat ${theirs}. It wins this one.`
          : t`The crab beat ${theirs} too. Nobody wins.`;
    if (!open && !run.over) {
      run.over = true;
      save();
      const { best: record = 0, you, crab: lost } = memory();
      remember({ best: Math.max(record, mine), you: you + (ahead > 0), crab: lost + (ahead < 0) });
      crab.over(ahead, { mine, theirs, won: view.phase === "won" });
      if (ahead > 0 || view.phase === "won") sea.confetti();
      sound(ahead >= 0 ? "win" : "lose");
      sea.tint(ahead >= 0 ? "victory" : "danger");
    }
    const stop = $(".ht-stall");
    stop.innerHTML = `<div class="ht-end"><h2 tabindex="-1">${view.phase === "won" ? t`The sea gives up. You beat all ${lib.tides} tides.` : t`The sea took your castle on tide ${view.tide + 1}.`}</h2>
      <p>${view.phase === "won" ? "" : t`You were ${big(view.target - view.score)} points short.`} <span role="status">${verdict}</span></p>
      <div class="ht-bars">${[
        [t`You`, mine, share],
        [t`Crab`, theirs, open ? 0 : their],
      ]
        .map(
          ([who, n, part]) =>
            `<p><span>${who}</span><i><b style="width:${(100 * Math.min(lib.tides, n + (n < lib.tides ? part : 0))) / lib.tides}%"></b></i><b>${n}</b></p>`,
        )
        .join("")}</div>
      <div class="ht-do"><button type="button" class="on-felt" data-do="again">${t`Same cards again`}</button>
        <button type="button" class="primary" data-do="fresh">${t`New run`}</button></div></div>`;
  }

  function books() {
    $(".ht-worth").innerHTML = `<table><tbody>${lib.kinds
      .map(({ id, points, mult, star }, i) => {
        const up = view.levels[i] - 1;
        return `<tr><th>${nameOf.kind(id)}${up ? ` <small>★ ${up}</small>` : ""}</th><td><b class="points">${big(points + up * star[0])}</b> × <b class="mult">${big(mult + up * star[1])}</b></td><td>${t`${view.played[i]} played`}</td></tr>`;
      })
      .reverse()
      .join("")}</tbody></table>`;
    $(".ht-left").innerHTML = `<p>${t`${view.deck} of your ${view.owned} cards are still in the deck.`}</p>
      <table><tbody><tr><td></td>${[...ranks]
        .reverse()
        .map(
          (r) =>
            `<th>${
              r === "T"
                ? 10
                : mini(`${r}S`)
                    .replace(/<svg.*svg>/, "")
                    .replace(/ title="[^"]*"/, "")
            }</th>`,
        )
        .join("")}</tr>
      ${view.left
        .map(
          (row, s) =>
            `<tr><th class="${s > 1 ? "red" : "black"}">${suits[s]}︎</th>${[...row]
              .reverse()
              .map((n) => `<td class="${n ? "" : "none"}">${n || "·"}</td>`)
              .join("")}</tr>`,
        )
        .join("")}</tbody></table>`;
  }

  // The water gets darker night by night, and it knows who is coming.
  function mood() {
    if (view.guest.here) return lib.guests[view.guest.guest].id === "lobster" ? "danger" : "warlock";
    return ["sea", "storm", "night", "ghost", "claw", "rogue"][Math.floor(view.tide / 3)];
  }
  function render() {
    const { phase } = view;
    const tide = phase === "tide";
    glide(() => {
      side();
      shelf();
      note();
      $(".ht-beach").hidden = $(".ht-hand").hidden = $(".ht-main > .ht-do").hidden = !tide;
      $(".ht-stall").hidden = tide;
      $(".ht-sand").innerHTML = "";
      if (tide) {
        $(".ht-stall").innerHTML = "";
        hand();
        sum();
      } else {
        $(".ht-hand").innerHTML = "";
        if (phase === "stall") stall();
        else ending();
      }
      $(".ht-gauge").classList.toggle("lost", phase === "lost");
      $(".ht-gauge").classList.remove("flood");
      gauge(phase === "stall" ? 0 : view.score);
      books();
    });
    race();
    point();
    if (tide || phase === "stall") sea.tint(mood());
  }

  // ── Making moves ──────────────────────────────────────────────
  const mask = () => view.hand.reduce((bits, { id }, i) => bits | (picked.has(id) ? 1 << i : 0), 0);
  async function preview() {
    const now = ++asked;
    const cards = mask();
    try {
      const next = cards ? await ask("tide.preview", { cards }) : undefined;
      if (now !== asked || busy) return;
      shown = next ?? undefined;
      sum();
      note();
      point();
    } catch (e) {
      fail(e);
    }
  }
  function pick(id) {
    if (picked.has(id)) picked.delete(id);
    else if (picked.size < MOST) picked.add(id);
    else {
      $(".ht-hand").animate(
        [{ translate: "0" }, { translate: "6px" }, { translate: "-6px" }, { translate: "0" }],
        160,
      );
      return;
    }
    $(`[data-card="${id}"]`).setAttribute("aria-pressed", picked.has(id));
    crab.wake();
    preview();
  }

  // Your cards go down on the sand, in the order they count.
  function lay(cards) {
    glide(() => {
      for (const id of cards) {
        const el = $(`[data-card="${id}"]`);
        const spot = el?.parentElement;
        if (!spot) continue;
        el.setAttribute("aria-pressed", "false");
        $(".ht-sand").append(spot);
      }
    });
    sound("card", 2);
  }
  async function sweep(cards, to) {
    if (calm.matches) return;
    const flights = cards.map(
      (id, i) =>
        $(`[data-card="${id}"]`)?.animate([{}, { translate: to, rotate: `${20 + i * 9}deg`, opacity: 0 }], {
          duration: hurry ? 90 : 300,
          delay: i * 25,
          easing: "ease-in",
          fill: "forwards",
        }).finished,
    );
    await Promise.allSettled(flights);
  }

  async function act(action) {
    if (busy || finished()) return;
    const now = round;
    const before = view;
    busy = true;
    asked++;
    root.classList.add("busy");
    const typing = root.contains(document.activeElement) && document.activeElement !== $("h1");
    try {
      const { move, events, view: next } = await ask("tide.act", { action });
      if (now !== round) return;
      run.moves.push(action);
      save();
      crab.wake();
      const what = typeof action === "string" ? action : Object.keys(action)[0];
      if (what !== "shift") panel.played(idOf(action), named(move));
      const played = events.find((e) => e.what === "hand");
      if (played) {
        const scored = new Set(played.scoring);
        panel.pause(t`The hand is being counted.`);
        // A move from the analysis has not been picked, so say what it makes.
        shown = { ...played, level: before.levels[lib.kinds.findIndex(({ id }) => id === played.kind)] };
        sum();
        lay(played.cards);
        for (const id of played.cards) $(`[data-card="${id}"]`)?.classList.toggle("idle", !scored.has(id));
        $(".ht-hand").classList.add("wait");
        await count(events, { before: before.score, target: before.target });
        if (now !== round) return;
        if (move.total > (memory().top ?? 0)) remember({ top: move.total });
        if (next.phase !== "tide") await flood(next.phase);
        await sweep(played.cards, "0 -60px");
      } else if (what === "discard") {
        sound("card", 1);
        await sweep([...picked], "60px 200px");
      } else if (what === "pour") pour(before, action.pour);
      if (now !== round) return;
      paid = events.find((e) => e.what === "pay") ?? (next.phase === "stall" ? paid : undefined);
      // A card that is gone cannot stay picked, and a bottle uses its cards up.
      if (what !== "shift") picked = new Set();
      if (what === "shift") chosen = `shell:${action.shift.to}`;
      else if (!(what === "discard" || what === "play")) chosen = undefined;
      hovered = shown = undefined;
      view = next;
      busy = hurry = false;
      root.classList.remove("busy");
      $(".ht-hand").classList.remove("wait");
      render();
      if (what === "shift" && picked.size) preview();
      const spoke = crab.react({ what, move, events, before, view: next, rival: race() });
      if (what === "buy" || what === "sell" || what === "reroll") sound("card", 1);
      if (finished()) crab.stay(spoke ? undefined : "watching");
      else crab.wait();
      decide(next.tide !== before.tide && next.phase !== "won");
      keepPace();
      if (typing) refocus(what);
    } catch (e) {
      busy = false;
      fail(e, now);
    }
  }
  // Redrawing drops the focus, so hand it to the next thing to do.
  function refocus(what) {
    const at = {
      shift: `[data-thing="${chosen}"]`,
      buy: "[data-buy]:enabled",
      reroll: "[data-buy]:enabled",
    }[what];
    const next = [at, ".ht-hand [data-card]", ".ht-stall h2"].find((s) => s && $(s)?.offsetParent);
    if (next) $(next).focus({ preventScroll: true });
  }
  function pour(before, { bottle, cards }) {
    const colors = ["#9cf0dc", "#fff6d8", "#ffc247"];
    const at = before.hand.filter((_, i) => cards & (1 << i)).map(({ id }) => $(`[data-card="${id}"]`));
    for (const el of at.length ? at : [$(`[data-bottle="${bottle}"]`)]) {
      const { x, y, width, height } = el.getBoundingClientRect();
      sea.glitter(x + width / 2, y + height / 2, colors, 22);
      sea.bubbles(x + width / 2, y + height / 2, 8);
    }
    sound("splash", 0.2);
  }
  // The tide comes in, up to the line. Your castle stands above it, or it goes.
  async function flood(phase) {
    const now = round;
    $(".ht-gauge").classList.add("flood", ...(phase === "lost" ? ["lost"] : []));
    if (calm.matches) return;
    await new Promise((resolve) => setTimeout(resolve, hurry ? 250 : 800));
    if (now !== round) return;
    const { x, y, width, height } = $(".ht-gauge").getBoundingClientRect();
    sea.hit(x + width / 2, y + height / 2, phase === "lost" ? 2 : 1);
    if (phase !== "lost") return sound("turn");
    sea.shatter(x + width / 2, y + height / 2, ["#f3cf8e", "#d9a45c", "#ffe7b5"]);
    $(".ht-table").animate(
      [
        { translate: "0 0" },
        { translate: "-7px 4px" },
        { translate: "6px -4px" },
        { translate: "-3px 2px" },
        { translate: "0 0" },
      ],
      calm.matches ? 0 : 380,
    );
    sound("hit", 9);
  }

  // Drag a shell along the shelf.
  function shift(e) {
    const el = e.target.closest?.("[data-shell]");
    if (!el || busy || e.button || view.shelf.length < 2) return;
    const from = Number(el.dataset.shell);
    const spots = $$("[data-shell]").map((s) => s.getBoundingClientRect());
    const start = e.clientX;
    let moved = false;
    const place = (x) => {
      const at = x - start + spots[from].x + spots[from].width / 2;
      return spots.reduce(
        (near, s, i) =>
          Math.abs(s.x + s.width / 2 - at) < Math.abs(spots[near].x + spots[near].width / 2 - at) ? i : near,
        from,
      );
    };
    const move = (e) => {
      if (!moved && Math.abs(e.clientX - start) < 8) return;
      if (!moved) el.setPointerCapture?.(e.pointerId);
      moved = true;
      el.classList.add("dragged");
      el.style.translate = `${e.clientX - start}px -6px`;
    };
    const drop = (e) => {
      removeEventListener("pointermove", move);
      removeEventListener("pointerup", drop);
      removeEventListener("pointercancel", drop);
      el.classList.remove("dragged");
      if (!moved) return;
      // The click that follows a drag means nothing.
      el.addEventListener("click", (e) => e.stopPropagation(), { once: true, capture: true });
      const to = e.type === "pointerup" ? place(e.clientX) : from;
      if (to === from || busy) el.style.translate = "";
      else act({ shift: { from, to } });
    };
    addEventListener("pointermove", move);
    addEventListener("pointerup", drop);
    addEventListener("pointercancel", drop);
  }

  const deeds = {
    setup,
    resume: () => begin(saved()),
    again: () => begin({ seed: run.seed, level: run.level, by: run.by, moves: [], chase: [] }),
    fresh: () =>
      begin({
        seed: Math.floor(Math.random() * 2 ** 32),
        level: run.level,
        by: run.by,
        moves: [],
        chase: [],
      }),
    play: () => act({ play: mask() }),
    discard: () => act({ discard: mask() }),
    reroll: () => act("reroll"),
    leave: () => act("leave"),
    sell: () => act({ sell: Number(chosen.split(":")[1]) }),
    pour() {
      const bottle = Number(chosen.split(":")[1]);
      act({ pour: { bottle, cards: lib.bottles[view.kit[bottle]].cards ? mask() : 0 } });
    },
    left: () => nudge(-1),
    right: () => nudge(1),
  };
  function nudge(by) {
    const from = Number(chosen.split(":")[1]);
    if (view.shelf[from + by]) act({ shift: { from, to: from + by } });
  }

  root.onclick = ({ target }) => {
    if (busy) {
      // A click while the hand is counted means: get on with it.
      if (target.closest(".ht-table")) hurry = true;
      return;
    }
    const button = target.closest("button");
    if (!button || button.disabled) return;
    const { thing, card, buy, by } = button.dataset;
    if (button.dataset.do) deeds[button.dataset.do]();
    else if (card) pick(Number(card));
    else if (buy) act({ buy: Number(buy) });
    else if (by) {
      run.by = by;
      save();
      glide(() => {
        hand();
        sum();
      });
      point();
    } else if (thing) {
      chosen = chosen === thing ? undefined : thing;
      hovered = undefined;
      for (const el of $$("[data-thing]")) el.setAttribute("aria-pressed", el.dataset.thing === chosen);
      note();
    }
  };
  const over = ({ target, pointerType }) => {
    if (!view || busy || pointerType === "touch") return;
    const at = target.closest?.("[data-thing], [data-coat]");
    // On the way to the buttons in the note, keep what it says.
    if (!at && target.closest?.(".ht-note")) return;
    const next =
      at && (at.dataset.thing ?? (at.dataset.coat === "none" ? undefined : `card:${at.dataset.card}`));
    if (next === hovered || !$(".ht-note")) return;
    hovered = next;
    note();
  };
  root.addEventListener("pointerover", over);
  root.addEventListener("focusin", over);

  (async () => {
    const now = round;
    try {
      const known = await ask("tide.library");
      if (now !== round) return;
      lib = known;
      setup();
      $("h1").focus({ preventScroll: true });
    } catch (e) {
      fail(e, now);
    }
  })();
  return {
    unmount() {
      leave();
      sea.tint("sea");
    },
  };
}
