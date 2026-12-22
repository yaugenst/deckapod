// The analysis panel beside every table. The game says which decision is up and
// what you played. The panel shows how the moves compare, before or after you
// move, and lists your moves with what each one cost.
import { back, icon } from "./art.js";
import { number, percent, t } from "./text.js";
import { escapeHtml } from "./ui.js";

// One choice for all games, kept between visits where the browser allows it.
const store = "deckapod.early";
let early = false;
try {
  early = localStorage.getItem(store) === "yes";
} catch {
  // Private windows can refuse storage. The choice then lasts for this visit.
}

/**
 * Turn values from playing moves out into a ranking. `label` names a move as
 * markup. Gaps count as even up to `noise`, or within the moves' own margins
 * where they have some.
 */
export function estimates(moves, { label, noise = 0 }) {
  const top = moves[0]?.value ?? 0;
  return {
    soft: true,
    meta: moves.length === 1 ? t`Estimate for your only move` : t`Estimates for ${moves.length} moves`,
    legend: [t`Win`, "", t`Loss`],
    hint: `${t`Your estimated chance to win if both sides play on like the crab. It knows only the cards you can see.`} ${noise ? t`Gaps up to ${Math.round(noise * 100)} points mean nothing.` : t`Gaps in grey are too close to call.`}`,
    lost: (sum) => t`${Math.round(100 * sum)} points`,
    rows: moves.map((move) => {
      const cost = top - move.value;
      const points = Math.round(100 * cost);
      return {
        move,
        id: String(move.id),
        label: label(move),
        value: percent(move.value),
        bar: [move.value, 0, 1 - move.value],
        cost,
        close: cost <= (noise || Math.hypot(moves[0].margin, move.margin)),
        gap: points ? number(-points) : t`Best`,
      };
    }),
  };
}

/**
 * `flow` is for games where the next decision follows at once. The panel then
 * stays covered between moves instead of turning over after each one. `shown`
 * gets the ranking in view before a move, `peeked` hears that it was asked for,
 * and `judged` what a played move cost next to the best one.
 */
export function analysis(
  el,
  { flow = false, shown = () => {}, peeked = () => {}, judged = () => {}, foot = "" } = {},
) {
  el.classList.add("panel", "analysis");
  el.innerHTML = `<div class="spread"><h2>${t`Analysis`}</h2>
      <label class="inline"><input type="checkbox" data-early> ${t`Show before I move`}</label></div>
    <p class="note meta" role="status"></p>
    <div class="covered" hidden>${back}<div><p></p>
      <button type="button" class="link" data-now>${t`Show it now`}</button></div></div>
    <div class="ranking" hidden>
      <p class="which" hidden><b></b><button type="button" class="link" data-back>${t`Close`}</button></p>
      <p class="notice" hidden></p>
      <div class="legend"></div><div class="rows"></div>
      <button type="button" class="link more" hidden></button>
      <p class="note hint"></p></div>
    <section class="timeline" hidden><h3>${flow ? t`What happened` : t`Your moves`}</h3><p class="note tally"></p><ol></ol></section>
    <div class="results-foot"><a href="#about/scores">${icon("info")}${t`Reading the analysis`}</a>${foot}</div>`;
  const $ = (selector) => el.querySelector(selector);
  let now; // The decision in front of you.
  let live; // The latest decision, also once it is played.
  let past; // An earlier move opened from the list.
  let entries = [];
  let row; // The open row of the ranking.
  let all = false;
  let over = false;
  let idle = "";
  let status = "";
  let marked;

  const open = (d) => d.always || d.open || early;
  function current() {
    if (past) return past.decision;
    if (now) return open(now) ? now : undefined;
    return live?.played !== undefined && (!flow || early) ? live : undefined;
  }
  function load(d) {
    d.loading ??= (async () => {
      try {
        d.ranking ??= await d.rank();
      } catch (e) {
        d.failed = e.message;
      }
      tell(d);
      render();
    })();
  }

  // Let the game know how a move of yours turned out, once per move.
  function tell(d) {
    const { ranking, played, told } = d;
    const mine = ranking?.rows.find((r) => r.id === played);
    if (told || !mine || ranking.rows.length < 2) return;
    d.told = true;
    judged({ cost: mine.close ? 0 : mine.cost, best: ranking.rows[0], mine });
  }

  function rowHtml(r, i, d) {
    const parts = r.bar?.map((n) => `<i style="width:${100 * n}%"></i>`).join("");
    const mine = d.played === r.id ? `<small class="mine">${t`You`}</small>` : "";
    return `<div class="row${i ? "" : " winner"}" data-row="${escapeHtml(r.id)}">
      <button type="button" aria-expanded="${row === r.id}"><span class="place">${i + 1}</span>
        <span class="result-label">${r.label}${mine}</span><strong>${r.value}</strong>
        ${r.values ? `<span class="values">${r.values}</span>` : `<span class="bar"${r.title ? ` title="${r.title}"` : ""}>${parts}</span>`}
        <span class="gap${r.cost && !r.close ? " bad" : ""}">${r.gap}</span>${icon("arrow")}</button>
      ${row === r.id ? `<div class="detail">${detail(r, d)}</div>` : ""}</div>`;
  }
  // Only the latest decision still has its table to act on.
  const detail = (r, d) => {
    const acts = d === live && (d === now || !flow) ? Object.entries(d.acts || {}) : [];
    const links = acts
      .filter(([, act]) => !act.before || d === now)
      .map(([key, { label }]) => `<button type="button" class="link" data-act="${key}">${label}</button>`);
    return `${r.detail || ""}${links.length ? `<p class="actions">${links.join("")}</p>` : ""}`;
  };

  function renderRanking(d) {
    const { ranking } = d;
    $(".which").hidden = !past;
    if (past) $(".which b").innerHTML = d.title || past.text;
    $(".notice").textContent = ranking.notice || "";
    $(".notice").hidden = !ranking.notice;
    $(".legend").innerHTML = ranking.legend.map((name) => `<span>${name}</span>`).join("");
    $(".legend").hidden = !ranking.legend.length;
    $(".hint").textContent = ranking.hint;
    const { rows } = ranking;
    const top = all ? rows : rows.slice(0, 5);
    const yours = rows.find((r) => r.id === d.played);
    if (yours && !top.includes(yours)) top.push(yours);
    if (!top.some((r) => r.id === row)) row = undefined;
    $(".rows").innerHTML = top.map((r) => rowHtml(r, rows.indexOf(r), d)).join("");
    $(".more").hidden = rows.length <= 5;
    $(".more").textContent = all ? t`Show the top 5` : t`Show all ${rows.length} moves`;
  }

  // What a played move cost, once its ranking is in.
  function verdict({ decision: { ranking, played } }) {
    const mine = ranking?.rows.find((r) => r.id === played);
    if (!mine || ranking.rows.length < 2) return;
    return { ...mine, best: ranking.rows[0], good: !mine.cost || mine.close };
  }
  function renderTimeline() {
    const moves = entries.filter((e) => e.decision);
    $(".timeline").hidden = !entries.length;
    const judged = moves.map(verdict).filter(Boolean);
    const good = judged.filter((v) => v.good).length;
    const cost = judged.reduce((sum, v) => sum + (v.good ? 0 : v.cost), 0);
    const { lost } = moves.find((e) => e.decision.ranking)?.decision.ranking || {};
    $(".tally").textContent = !judged.length
      ? ""
      : cost
        ? t`${good} of ${judged.length} best or too close to call, ${lost(cost)} given away.`
        : t`${good} of ${judged.length} best or too close to call.`;
    const items = entries.map((e, i) => {
      if (!e.decision) return `<li class="${e.kind}">${e.text}</li>`;
      const v = verdict(e);
      const chip = v
        ? `<b class="chip-cost ${v.good ? (v.cost ? "" : "good") : "bad"}">${v.gap}</b>`
        : e.decision.loading && !e.decision.ranking && !e.decision.failed
          ? '<b class="chip-cost">…</b>'
          : "";
      const better = v && !v.good ? `<small>${t`Better: ${v.best.label}`}</small>` : "";
      return `<li class="you"><button type="button" data-entry="${i}" aria-pressed="${e === past}">
          <span>${e.text}${better}</span>${chip}</button></li>`;
    });
    // The latest comes first. Where there are turns, each keeps its own order.
    const turns = [[]];
    for (const [i, item] of items.entries()) {
      if (entries[i].kind === "turn") turns.push([]);
      turns.at(-1).push(item);
    }
    $(".timeline ol").innerHTML =
      turns.length > 1 ? turns.reverse().flat().join("") : items.reverse().join("");
  }

  function render() {
    const at = el.contains(document.activeElement) && focusKey(document.activeElement);
    $("[data-early]").checked = early;
    $("[data-early]").parentElement.hidden = Boolean(now?.always);
    const d = current();
    if (d && !d.ranking && !d.failed) load(d);
    const ranking = d?.ranking;
    $(".ranking").hidden = !ranking;
    $(".covered").hidden = Boolean(d) || Boolean(status);
    $(".covered p").textContent = now
      ? t`Make your move, then see how it compares.`
      : over
        ? t`Open one of your moves to see what else you could have played.`
        : idle || t`The crab is moving.`;
    $("[data-now]").hidden = !now;
    $(".meta").textContent = status || d?.failed || ranking?.meta || (d ? t`Comparing the moves…` : "");
    $(".meta").hidden = !$(".meta").textContent;
    el.classList.toggle("soft", Boolean(ranking?.soft));
    if (ranking) renderRanking(d);
    renderTimeline();
    if (at) el.querySelector(at)?.focus({ preventScroll: true });
    const mark = d && d === now ? ranking : undefined;
    if (mark !== marked) {
      marked = mark;
      shown(mark);
    }
  }
  const focusKey = (node) => {
    const id = node.closest("[data-row]")?.dataset.row;
    if (id) return `[data-row="${CSS.escape(id)}"] button`;
    if (node.dataset.entry) return `[data-entry="${node.dataset.entry}"]`;
    return ["early", "now", "back"].map((k) => k in node.dataset && `[data-${k}]`).find(Boolean);
  };

  el.onchange = (event) => {
    if (!("early" in event.target.dataset)) return;
    early = event.target.checked;
    if (!early && now) now.open = false;
    try {
      localStorage.setItem(store, early ? "yes" : "no");
    } catch {
      // See above.
    }
    render();
  };
  el.onclick = (event) => {
    const button = event.target.closest("button");
    if (!button) return;
    const { act, entry } = button.dataset;
    const id = button.closest("[data-row]")?.dataset.row;
    if (act) return live.acts[act].run(id);
    if ("now" in button.dataset) {
      now.open = true;
      peeked();
    } else if ("back" in button.dataset) past = undefined;
    else if (entry) {
      past = entries[entry] === past ? undefined : entries[entry];
      row = undefined;
      all = false;
    } else if (button.classList.contains("more")) all = !all;
    else if (id) row = row === id ? undefined : id;
    else return;
    render();
    if (past && entry) el.scrollIntoView({ block: "nearest" });
  };
  render();

  return {
    /**
     * A new decision is up. `rank` fetches its ranking when it is needed, or
     * `ranking` holds it already. `title` is markup that recalls the position
     * later. `acts` are links in an open row. With `always` there is nothing to
     * play, so the ranking is never covered.
     */
    decide(decision) {
      now = live = decision;
      past = row = undefined;
      all = over = false;
      idle = status = "";
      render();
    },
    /** Nothing to judge for now, for the reason in `text`. */
    pause(text) {
      now = undefined;
      idle = text;
      render();
    },
    /** New numbers for the latest decision, after a change of settings. */
    update(ranking) {
      live.ranking = ranking;
      status = "";
      render();
    },
    /** You played `id`. `text` is markup that names the move in the list. */
    played(id, text) {
      if (!now) return;
      now.played = String(id);
      entries.push({ text, decision: now });
      now = past = row = undefined;
      if (live.ranking) tell(live);
      load(live);
      render();
    },
    /** A move from before a break. It is only judged once you open it. */
    recall(text, decision, id) {
      entries.push({ text, decision: { ...decision, played: String(id), told: true } });
      renderTimeline();
    },
    /** Take the latest move back. What you saw stays visible. */
    undo() {
      if (live?.played === undefined) return;
      entries = entries.filter((e) => e.decision !== live);
      live.played = undefined;
      live.open = true;
      now = live;
      past = undefined;
      render();
    },
    /** Something else worth listing as markup: what the crab did, or a turn. */
    note(text, kind = "crab") {
      entries.push({ text, kind });
      renderTimeline();
    },
    finish() {
      now = undefined;
      over = true;
      render();
    },
    clear() {
      entries = [];
      now = live = past = row = undefined;
      over = false;
      idle = status = "";
      render();
    },
    status(text) {
      status = text;
      render();
    },
    get deciding() {
      return Boolean(now);
    },
  };
}
