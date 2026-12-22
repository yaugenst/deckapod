// A playable match against the crab. The engine in the worker owns the rules.
// This page draws the view it sends, offers only the moves it lists, and plays
// back the events each move caused.
import { icon } from "../art.js";
import { escapeHtml } from "../ui.js";
import { glyph } from "./art.js";
import { playback } from "./motion.js";

const YOU = 0;
const store = "deckapod.duel";
const levels = [
  { name: "Relaxed", note: "Plays on instinct. A good way to learn the cards.", iterations: 40 },
  { name: "Sharp", note: "Looks a few turns ahead.", iterations: 1500 },
  { name: "Ruthless", note: "Thinks as long as it can. Expect to lose some.", iterations: 20000 },
];
const reminders = {
  guard: "Enemies must attack this first.",
  shell: "Absorbs the first damage it takes.",
  venom: "Destroys any unit it damages.",
  drain: "Damage it deals also heals your hero.",
  rush: "Can attack units right away.",
  charge: "Can attack anything right away.",
  stealth: "Cannot be attacked or aimed at until it attacks.",
  flurry: "Can attack twice each turn.",
  regrow: "Returns once with 1 health when it dies.",
  rooted: "Cannot attack.",
};
const extras = [
  [/\bfreeze\b/i, "Freeze", "A frozen unit misses its next attack."],
  [/\bsilence\b/i, "Silence", "Removes all text, keywords and bonuses."],
  [/\bdiscover\b/i, "Discover", "Look at three cards and keep one."],
  [/\barmor\b/i, "Armor", "Absorbs damage before health does."],
];
// The page icon is the crab in both the site and the single-file build.
const crabArt = document.querySelector("link[rel=icon]").href;
const title = (s) => s[0].toUpperCase() + s.slice(1);
const percent = (x) => `${Math.round(x * 100)}%`;

export function mount(root, { ask }) {
  let lib, view, match, selected, hint, inspected, replacing;
  let busy = false;
  // Leaving a match outdates every answer still on its way from the worker.
  let round = 0;
  let dragged = false;
  let touch = false;
  let log = [];
  root.className = "duel";
  const $ = (selector) => root.querySelector(selector);
  const card = (id) => lib.cards[id];
  function wait(on) {
    busy = on;
    root.setAttribute("aria-busy", on);
  }

  // ── Saved match ─────────────────────────────────────────────
  // Only choices are stored. The engine replays them, so a changed card set
  // must not resume an old match.
  const fingerprint = () => {
    let h = 7;
    for (const c of JSON.stringify(lib)) h = (Math.imul(h, 31) + c.charCodeAt(0)) | 0;
    return h;
  };
  function save(now = view) {
    try {
      if (!match || now.phase === "over") localStorage.removeItem(store);
      else localStorage.setItem(store, JSON.stringify({ ...match, set: fingerprint() }));
    } catch {
      // Private windows can refuse storage. The match still works.
    }
  }
  function saved() {
    try {
      const old = JSON.parse(localStorage.getItem(store));
      return old?.set === fingerprint() ? old : undefined;
    } catch {
      return undefined;
    }
  }

  // ── Cards ───────────────────────────────────────────────────
  const text = (c) =>
    escapeHtml(c.text).replace(
      /\b(Play|Death|Guard|Shell|Venom|Drain|Rush|Charge|Stealth|Flurry|Regrow|Rooted)\b(?=[:.]| and|$)/g,
      "<b>$1</b>",
    );
  const stats = (c, unit) =>
    c.kind === "unit"
      ? `<span class="stat attack">${unit?.attack ?? c.attack}</span><span class="stat health${unit && unit.health < unit.max ? " hurt" : ""}">${unit?.health ?? c.health}</span>`
      : "";
  function face(id, cost = card(id).cost, unit) {
    const c = card(id);
    const change = cost < c.cost ? " less" : cost > c.cost ? " more" : "";
    return `<span class="dcard crew-${c.crew || "neutral"}">
      <span class="cost${change}">${cost}</span><span class="art">${glyph(c.art)}</span>
      <b class="name">${escapeHtml(c.name)}</b><span class="text">${text(c)}</span>
      <small class="tribe">${c.tribe ? title(c.tribe) : c.kind === "unit" ? "" : title(c.kind)}</small>${stats(c, unit)}</span>`;
  }
  const spoken = (c, cost = c.cost) =>
    `${c.name}, costs ${cost}${c.kind === "unit" ? `, ${c.attack} attack, ${c.health} health` : ""}. ${c.text}`;

  // ── Setup ───────────────────────────────────────────────────
  function setup() {
    const last = match ?? { level: 1, decks: [0, -1] };
    const old = saved();
    const power = (d) => card(d.power);
    const tile = (name, d, i, checked) => `<label class="deck crew-${d.id}">
      <input type="radio" name="${name}" value="${i}"${checked ? " checked" : ""}>
      <span class="deck-art">${glyph(d.art)}</span><b>${escapeHtml(d.name)}</b><small>${escapeHtml(d.blurb)}</small></label>`;
    const icons = { claw: "crab", storm: "bolt", deep: "turtle", ghost: "ship" };
    const decks = lib.decks.map((d) => ({ ...d, art: icons[d.id] || "shell" }));
    const surprise = { id: "neutral", name: "Surprise me", blurb: "The crab picks in secret.", art: "chest" };
    root.innerHTML = `
      <div class="duel-top"><div><h1 tabindex="-1">Duel the crab</h1>
        <p class="note">Build a board, protect your hero and take theirs from 30 health to zero.</p></div>
        ${old ? `<button type="button" class="btn" data-do="resume">Resume your match</button>` : ""}</div>
      <form class="duel-setup">
        <fieldset><legend>Your deck</legend><div class="decks">${decks.map((d, i) => tile("mine", d, i, i === last.decks[0])).join("")}</div></fieldset>
        <div class="deck-list" id="duel-list"></div>
        <fieldset><legend>The crab’s deck</legend><div class="decks slim">${[
          [surprise, -1],
          ...decks.map((d, i) => [d, i]),
        ]
          .map(([d, i]) => tile("theirs", d, i, i === last.decks[1]))
          .join("")}</div></fieldset>
        <fieldset><legend>The crab’s mood</legend><div class="levels">${levels
          .map(
            (l, i) =>
              `<label class="deck"><input type="radio" name="level" value="${i}"${i === last.level ? " checked" : ""}><b>${l.name}</b><small>${l.note}</small></label>`,
          )
          .join("")}</div></fieldset>
        <button type="submit" class="primary">Deal the cards</button>
      </form>`;
    const form = $("form");
    const list = () => {
      const d = lib.decks[form.elements.mine.value];
      $("#duel-list").innerHTML =
        `<p><b>Hero power</b> ${escapeHtml(power(d).name)}: ${escapeHtml(power(d).text)} Costs ${power(d).cost} mana, once a turn.</p>
        <details><summary>All 30 cards</summary><div class="spread-cards">${d.cards
          .map(
            ([id, n]) =>
              `<span class="copy">${face(id)}<small>${n === 1 ? "One copy" : `${n} copies`}</small></span>`,
          )
          .join("")}</div></details>`;
    };
    form.onchange = (e) => e.target.name === "mine" && list();
    form.onsubmit = (e) => {
      e.preventDefault();
      const theirs = Number(form.elements.theirs.value);
      const random = Math.floor(Math.random() * lib.decks.length);
      begin({
        decks: [Number(form.elements.mine.value), theirs < 0 ? random : theirs],
        level: Number(form.elements.level.value),
        seed: Math.floor(Math.random() * 2 ** 32),
        moves: [],
      });
    };
    list();
  }

  async function begin(next) {
    const now = ++round;
    try {
      const { decks, seed, moves } = next;
      const start = await ask("duel.start", { setup: { decks, seed, moves } });
      if (now !== round) return;
      view = start;
      match = next;
      log = [];
      selected = hint = inspected = undefined;
      replacing = new Set();
      save();
      render();
      $("h1").focus({ preventScroll: true });
      await turn();
    } catch (e) {
      fail(e, now);
    }
  }
  function fail(e, now = round) {
    if (now !== round) return;
    wait(false);
    match = undefined;
    save();
    root.innerHTML = `<h1 tabindex="-1">Duel the crab</h1><p class="error" role="alert">The match stopped. ${escapeHtml(e.message)}</p>
      <button type="button" class="btn" data-do="setup">Start again</button>`;
  }

  // ── Words ───────────────────────────────────────────────────
  const named = (to, seat) => {
    if (!to) return "";
    if (to.card !== null) return card(to.card).name;
    return to.seat === seat
      ? seat === YOU
        ? "your own hero"
        : "its own hero"
      : to.seat === YOU
        ? "you"
        : "the crab";
  };
  function phrase(a, seat) {
    if (!a) return seat === YOU ? "Made a choice" : "The crab made a secret choice";
    const on = a.to ? ` on ${named(a.to, seat)}` : "";
    switch (a.type) {
      case "play":
        return `${card(a.card).name}${on}`;
      case "attack":
        return `${named(a.from, seat)} attacks ${named(a.to, seat)}`;
      case "power":
        return `${card(a.card).name}${on}`;
      case "pick":
        return `Choose ${a.mode || card(a.card).name}`;
      case "keep":
        return "Opening hand";
      default:
        return "End turn";
    }
  }
  function record({ seat, action, events }) {
    const fell = events.filter((e) => e.event === "death").map((e) => card(e.card).name);
    const burnt = events.filter((e) => e.event === "burn").map((e) => card(e.card).name);
    if (action?.type !== "end" && action?.type !== "keep") {
      const lost = fell.length ? `. ${fell.join(", ")} ${fell.length > 1 ? "die" : "dies"}` : "";
      log.push({ seat, text: phrase(action, seat) + lost });
    } else if (fell.length)
      log.push({ seat, text: `${fell.join(", ")} ${fell.length > 1 ? "die" : "dies"}` });
    if (burnt.length) log.push({ seat, text: `Hand full. Lost ${burnt.join(", ")}` });
    for (const e of events)
      if (e.event === "turn")
        log.push({ turn: e.turn, text: e.seat === YOU ? "Your turn" : "The crab’s turn" });
    log = log.slice(-80);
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
  const aims = () => new Set(selected ? from(selected).map((a) => a.to?.id) : []);

  function unit(u, can, aim) {
    const c = card(u.card);
    const classes = ["piece", `crew-${c.crew || "neutral"}`, ...u.keys];
    for (const [name, on] of Object.entries({
      frozen: u.frozen,
      silent: u.silent,
      asleep: u.asleep,
      can: can.has(u.id),
      aim: aim.has(u.id),
      selected: selected === u.id,
      hinted: hint?.marks.has(u.id),
    }))
      if (on) classes.push(name);
    const state = [...u.keys, u.frozen && "frozen", u.silent && "silenced"].filter(Boolean).join(", ");
    const badges = u.keys
      .filter((k) => !["guard", "shell", "stealth"].includes(k))
      .map((k) => k.slice(0, 1).toUpperCase());
    return `<button type="button" class="${classes.join(" ")}" data-id="${u.id}" data-card="${u.card}"
      aria-label="${escapeHtml(c.name)}, ${u.attack} attack, ${u.health} health${state && `, ${state}`}">
      <span class="body"><span class="art">${glyph(c.art)}</span><small class="name">${escapeHtml(c.name)}</small></span>
      ${badges.length ? `<span class="badges">${badges.map((b) => `<i>${b}</i>`).join("")}</span>` : ""}${stats(c, u)}</button>`;
  }
  function hero(seat, p, aim) {
    const id = `h${seat}`;
    const who = seat === YOU ? "You" : "The crab";
    return `<button type="button" class="hero-badge${aim.has(id) ? " aim" : ""}${hint?.marks.has(id) ? " hinted" : ""}" data-id="${id}"
      aria-label="${who}, ${p.health} health${p.armor ? `, ${p.armor} armor` : ""}">
      <span class="portrait crew-${lib.decks[p.deck].id}">${seat === YOU ? glyph("captain") : `<img src="${crabArt}" alt="">`}</span>
      <span class="life">${icon("health")}${Math.max(0, p.health)}</span>${p.armor ? `<span class="armor">${p.armor}</span>` : ""}
      <span class="who">${who}<small>${escapeHtml(lib.decks[p.deck].name)}</small></span></button>`;
  }
  const mana = (p) => {
    const total = Math.max(p.crystals, p.mana);
    return `<span class="mana" aria-label="${p.mana} of ${p.crystals} mana">${Array.from({ length: total }, (_, i) => `<i${i < p.mana ? ' class="full"' : ""}></i>`).join("")}<b>${p.mana}/${p.crystals}</b></span>`;
  };

  function middle(yours) {
    const { phase, outcome } = view;
    if (phase === "over") {
      const won = outcome.won === YOU;
      const head = outcome === "draw" ? "A draw" : won ? "You win" : "The crab wins";
      const line =
        outcome === "draw"
          ? "You went down together."
          : won
            ? "The crab demands a rematch."
            : "It is already telling its friends.";
      return `<div class="talk"><h2>${head}</h2><p>${line} Turn ${view.turn}.</p><div class="buttons">
        <button type="button" class="on-felt" data-do="review">Review my moves</button>
        <button type="button" class="on-felt" data-do="again">Rematch</button>
        <button type="button" class="on-felt" data-do="setup">Change decks</button></div></div>`;
    }
    if (yours && phase === "opening") {
      const n = replacing.size;
      return `<div class="talk"><h2>Your opening hand</h2><p>Select any cards you want to replace. ${view.side === YOU && view.you.hand.length === 3 ? "You go first." : "You go second, with an extra card and a Pearl."}</p>
        <div class="offer">${view.you.hand.map((h, i) => `<button type="button" data-swap="${i}" aria-pressed="${replacing.has(i)}" aria-label="${escapeHtml(spoken(card(h.card)))}">${face(h.card)}</button>`).join("")}</div>
        <div class="buttons"><button type="button" class="on-felt" data-do="keep">${n ? `Replace ${n}` : "Keep them all"}</button></div></div>`;
    }
    if (yours && phase === "choice")
      return `<div class="talk"><h2>Choose one</h2><div class="offer">${view.actions
        .map((a) =>
          a.mode
            ? `<button type="button" class="on-felt mode" data-act="${a.index}">${escapeHtml(a.mode)}<small>${escapeHtml(a.text)}</small></button>`
            : `<button type="button" data-act="${a.index}" aria-label="${escapeHtml(spoken(card(a.card)))}">${face(a.card)}</button>`,
        )
        .join("")}</div></div>`;
    const idle = yours && view.actions.length === 1;
    const say = !yours
      ? '<span class="thinking">The crab is thinking<i></i><i></i><i></i></span>'
      : selected
        ? from(selected)[0].to
          ? `Pick a glowing target.${touch ? "" : " Escape cancels."}`
          : "Tap again to play it."
        : idle
          ? "Nothing left to do this turn."
          : "Your turn";
    return `<div class="status"><span role="status">${say}</span>
      <button type="button" class="on-felt end${idle ? " ready" : ""}" data-do="end"${yours ? "" : " disabled"}>End turn</button></div>`;
  }

  function aside() {
    const about = inspected ?? null;
    let detail =
      '<p class="note">Point at a card to read it here. Drag cards and units, or click them and then a target.</p>';
    if (about) {
      const c = card(about.card);
      const u = about.unit && [...view.you.board, ...view.crab.board].find((x) => x.id === about.unit);
      const keys = new Set(u ? u.keys : c.keys);
      const terms = [...keys].map((k) => [title(k), reminders[k]]);
      for (const [test, name, what] of extras) if (test.test(c.text)) terms.push([name, what]);
      for (const k of Object.keys(reminders))
        if (!keys.has(k) && new RegExp(`\\b${title(k)}\\b`).test(c.text))
          terms.push([title(k), reminders[k]]);
      if (u?.frozen) terms.push(["Frozen", "Misses its next attack."]);
      if (u?.silent) terms.push(["Silenced", "Its text no longer applies."]);
      detail = `${face(about.card, about.cost, u)}<dl>${terms.map(([k, v]) => `<div><dt>${k}</dt><dd>${v}</dd></div>`).join("")}</dl>`;
    }
    const advice = hint
      ? `<div class="advice"><h3>The crab would play</h3><ol>${hint.lines.map((l) => `<li><span>${escapeHtml(phrase(l.action, YOU))}</span><b>${percent(l.value)}</b></li>`).join("")}</ol>
        <p class="note">Its estimate of your chance to win after each move.</p></div>`
      : "";
    return `${advice}<div class="inspect">${detail}</div>
      <div class="log"><h3>What happened</h3><ol>${log
        .map((l) =>
          l.turn
            ? `<li class="turn">${l.text}</li>`
            : `<li class="${l.seat === YOU ? "ours" : ""}">${escapeHtml(l.text)}</li>`,
        )
        .join("")}</ol></div>`;
  }

  function render() {
    view.actions.forEach((a, i) => {
      a.index = i;
    });
    const yours = view.actor === YOU && !busy;
    const can = yours ? sources() : new Set();
    const aim = yours ? aims() : new Set();
    const { you, crab } = view;
    const power = card(you.power);
    const focus = root.contains(document.activeElement)
      ? ["id", "hand", "do", "power"].map((k) => [k, document.activeElement.dataset[k]]).find(([, v]) => v)
      : undefined;
    const opening = view.phase === "opening";
    root.innerHTML = `
      <div class="duel-top"><h1 tabindex="-1">Duel the crab</h1><div class="actions">
        <button type="button" class="link" data-do="hint"${yours && view.phase === "main" ? "" : " disabled"}>Ask the crab</button>
        <button type="button" class="link" data-do="setup">New match</button></div></div>
      <div class="duel-table">
        <div class="felt mat${selected ? " aiming" : ""}">
          <div class="edge">${hero(1, crab, aim)}
            <span class="backs" aria-label="${crab.hand.length} cards in its hand">${crab.hand.map((c) => (c ? `<i class="seen" data-card="${c.card}" title="${escapeHtml(card(c.card).name)}"></i>` : "<i></i>")).join("")}</span>
            ${mana(crab)}<span class="left" title="Cards left in its deck">${icon("cards")}${crab.left}</span></div>
          <div class="shelf" data-row="1">${crab.board.map((u) => unit(u, can, aim)).join("")}</div>
          <div class="middle">${middle(yours)}</div>
          <div class="shelf" data-row="0">${you.board.map((u) => unit(u, can, aim)).join("")}</div>
          <div class="edge">${hero(0, you, aim)}
            <button type="button" class="power${can.has("power") ? " can" : ""}${selected === "power" ? " selected" : ""}${hint?.marks.has("power") ? " hinted" : ""}" data-power="1" data-card="${you.power}"
              aria-label="Hero power: ${escapeHtml(spoken(power))}"${you.powered ? " data-used" : ""}>${glyph(power.art)}<span>${escapeHtml(power.name)}<small>${escapeHtml(power.text)}</small></span><b>${power.cost}</b></button>
            ${mana(you)}<span class="left" title="Cards left in your deck">${icon("cards")}${you.left}</span></div>
          <div class="grip" style="--n:${you.hand.length}">${
            opening
              ? ""
              : you.hand
                  .map((h, i) => {
                    const id = `c${i}`;
                    const mark = [
                      can.has(id) && "can",
                      selected === id && "selected",
                      hint?.marks.has(id) && "hinted",
                    ];
                    return `<button type="button" class="grip-card ${mark.filter(Boolean).join(" ")}" data-hand="${i}" data-card="${h.card}" data-cost="${h.cost}" aria-label="${escapeHtml(spoken(card(h.card), h.cost))}">${face(h.card, h.cost)}</button>`;
                  })
                  .join("")
          }</div>
          <svg class="arrow" aria-hidden="true"><path/></svg>
        </div>
        <aside class="panel">${aside()}</aside>
      </div>
      <section class="panel review" hidden aria-live="polite"></section>`;
    latest();
    if (focus) root.querySelector(`[data-${focus[0]}="${focus[1]}"]`)?.focus({ preventScroll: true });
  }
  function inspect(el) {
    const { card: id, id: uid, cost } = el.dataset;
    if (id === undefined) return;
    const next = { card: Number(id), unit: uid, cost: cost && Number(cost) };
    if (inspected?.card === next.card && inspected.unit === next.unit) return;
    inspected = next;
    const panel = $(".duel-table aside");
    if (panel) panel.innerHTML = aside();
    latest();
  }
  const latest = () => {
    const list = $(".log ol");
    if (list) list.scrollTop = list.scrollHeight;
  };

  // ── Playing ─────────────────────────────────────────────────
  async function show(step) {
    const now = round;
    match.moves.push(step.index);
    record(step);
    selected = hint = undefined;
    if (step.seat === YOU) render();
    save(step.view);
    await playback(root, step, { card, face, glyph });
    if (now === round) view = step.view;
  }
  async function turn() {
    const now = round;
    while (view.actor === 1) {
      wait(true);
      render();
      const step = await ask("duel.respond", { iterations: levels[match.level].iterations });
      if (now !== round) return;
      await show(step);
      if (now !== round) return;
    }
    wait(false);
    render();
  }
  async function act(index) {
    if (busy || view.actor !== YOU) return;
    wait(true);
    const now = round;
    try {
      const step = await ask("duel.act", { index });
      if (now !== round) return;
      await show(step);
      if (now === round) await turn();
    } catch (e) {
      fail(e, now);
    }
  }
  function choose(source) {
    const options = from(source);
    if (!options.length) {
      selected = undefined;
      return render();
    }
    if (selected === source) {
      // A second click plays anything that needs no target.
      selected = undefined;
      return options[0].to ? render() : act(options[0].index);
    }
    // Cards overlap on a phone, so a first tap only lifts one to read it.
    if (!options[0].to && !touch) return act(options[0].index);
    selected = source;
    render();
  }
  function aimAt(id) {
    const action = selected && from(selected).find((a) => a.to?.id === id);
    if (action) act(action.index);
    return Boolean(action);
  }

  async function advise() {
    wait(true);
    const now = round;
    $("[data-do=hint]").textContent = "Thinking…";
    try {
      const lines = await ask("duel.hint", { iterations: 8000 });
      if (now !== round) return;
      const best = lines[0].action;
      const marks = new Set([best.to?.id]);
      if (best.type === "play") marks.add(`c${best.hand}`);
      if (best.type === "attack") marks.add(best.from.id);
      if (best.type === "power") marks.add("power");
      hint = { lines, marks };
      wait(false);
      render();
    } catch (e) {
      fail(e, now);
    }
  }

  async function review() {
    const now = round;
    const panel = $(".review");
    panel.hidden = false;
    panel.innerHTML = `<h2>Your moves</h2><p class="note">The crab is replaying them from your seat…</p><progress max="1" value="0"></progress>`;
    panel.scrollIntoView({ behavior: "smooth", block: "nearest" });
    const steps = await ask("duel.decisions");
    const found = [];
    for (const [i, step] of steps.entries()) {
      const r = await ask("duel.review", { step, iterations: 3000 });
      if (now !== round) return;
      found.push({ ...r, loss: r.best.value - r.played.value });
      panel.querySelector("progress").value = (i + 1) / steps.length;
    }
    // Smaller gaps than this are within the noise of the estimate.
    const worst = found
      .filter((r) => !r.same && r.loss > 0.04)
      .sort((a, b) => b.loss - a.loss)
      .slice(0, 5);
    const agreed = found.filter((r) => r.same || r.loss <= 0.04).length;
    panel.innerHTML = `<h2>Your moves</h2>
      <p>${agreed} of your ${found.length} decisions were as good as the crab’s choice. ${worst.length ? "These cost you the most:" : "It found nothing worth teasing you about."}</p>
      <ol>${worst
        .map(
          (
            r,
          ) => `<li><span class="when">Turn ${r.turn}</span><span>You: ${escapeHtml(phrase(r.played.action, YOU))}<br>
          <b>Crab: ${escapeHtml(phrase(r.best.action, YOU))}</b></span><span class="cost-of">−${Math.round(r.loss * 100)} pts<small>${percent(r.best.value)} → ${percent(r.played.value)}</small></span></li>`,
        )
        .join("")}</ol>
      <p class="note">Points are the drop in your estimated chance to win. The crab judges only what you could see at the time.</p>`;
  }

  // ── Input ───────────────────────────────────────────────────
  const commands = {
    setup() {
      round++;
      wait(false);
      setup();
      $("h1").focus({ preventScroll: true });
    },
    resume: () => begin(saved()),
    again: () => begin({ ...match, seed: Math.floor(Math.random() * 2 ** 32), moves: [] }),
    end: () => act(view.actions.find((a) => a.type === "end").index),
    keep() {
      let mask = 0;
      for (let i = 0; i < view.you.hand.length; i++) if (!replacing.has(i)) mask |= 1 << i;
      act(view.actions.find((a) => a.mask === mask).index);
    },
    hint: advise,
    review() {
      const now = round;
      review().catch((e) => fail(e, now));
    },
  };
  root.onclick = (e) => {
    if (dragged) {
      dragged = false;
      return;
    }
    const el = e.target.closest("button");
    if (!el || el.disabled) return;
    const { do: command, act: index, swap, hand, id, power } = el.dataset;
    if (command) return commands[command]();
    if (busy || !view) return;
    if (index) return act(Number(index));
    if (swap) {
      const i = Number(swap);
      if (!replacing.delete(i)) replacing.add(i);
      return render();
    }
    inspect(el);
    if (view.actor !== YOU || view.phase !== "main") return;
    if (hand) return choose(`c${hand}`);
    if (power) return choose("power");
    if (id && !aimAt(id)) choose(id);
  };
  root.onpointerover = (e) => {
    const el = e.target.closest("[data-card]");
    if (el && view && e.pointerType === "mouse" && !drag) inspect(el);
  };
  root.onfocusin = (e) => {
    if (e.target.dataset?.card && view && e.target.matches(":focus-visible")) inspect(e.target);
  };

  let drag;
  root.onpointerdown = (e) => {
    dragged = false;
    touch = e.pointerType === "touch";
    if (busy || e.button || touch || view?.phase !== "main" || view.actor !== YOU) return;
    const el = e.target.closest("[data-hand],[data-id],[data-power]");
    if (!el) return;
    const source = el.dataset.hand ? `c${el.dataset.hand}` : (el.dataset.id ?? "power");
    const options = from(source);
    if (options.length) drag = { source, x: e.clientX, y: e.clientY, options, live: false };
  };
  function point(e) {
    const { source, options } = drag;
    const at =
      source === "power"
        ? "[data-power]"
        : source[0] === "c"
          ? `[data-hand="${source.slice(1)}"]`
          : `[data-id="${source}"]`;
    const el = $(at);
    if (!options[0].to) {
      el.style.translate = `${e.clientX - drag.x}px ${e.clientY - drag.y}px`;
      return;
    }
    const box = $(".mat").getBoundingClientRect();
    const start = el.getBoundingClientRect();
    const [x, y] = [start.x + start.width / 2 - box.x, start.y + start.height / 3 - box.y];
    const [tx, ty] = [e.clientX - box.x, e.clientY - box.y];
    $(".arrow path").setAttribute("d", `M${x} ${y}Q${(x + tx) / 2} ${Math.min(y, ty) - 30} ${tx} ${ty}`);
  }
  root.onpointermove = (e) => {
    if (!drag) return;
    if (!drag.live) {
      if (Math.hypot(e.clientX - drag.x, e.clientY - drag.y) < 8) return;
      drag.live = true;
      selected = drag.options[0].to ? drag.source : undefined;
      render();
    }
    point(e);
  };
  const drop = (e) => {
    const { live, options, y } = drag ?? {};
    drag = undefined;
    if (!live) return;
    dragged = true;
    setTimeout(() => {
      dragged = false;
    });
    const id = document.elementFromPoint(e.clientX, e.clientY)?.closest?.("[data-id]")?.dataset.id;
    if (options[0].to ? id && aimAt(id) : y - e.clientY > 70) {
      if (!options[0].to) act(options[0].index);
      return;
    }
    selected = undefined;
    render();
  };
  const key = (e) => {
    if (e.key !== "Escape" || !(selected || drag)) return;
    selected = drag = undefined;
    render();
  };
  document.addEventListener("pointerup", drop);
  document.addEventListener("keydown", key);

  root.innerHTML = '<h1 tabindex="-1">Duel the crab</h1><p class="note">Shuffling…</p>';
  ask("duel.library")
    .then((loaded) => {
      if (round) return;
      lib = loaded;
      setup();
    })
    .catch(fail);

  return {
    unmount() {
      round++;
      root.removeAttribute("aria-busy");
      document.removeEventListener("pointerup", drop);
      document.removeEventListener("keydown", key);
    },
  };
}
