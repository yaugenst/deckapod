import { icon, mini } from "./art.js";
import { $, count, escapeHtml, message, signed } from "./ui.js";

const pct = (n) => `${(n * 100).toFixed(1)}%`;
const points = (n) => signed((n > 0 ? "+" : "") + n.toFixed(2));
const score = (r, crib) => (crib ? signed(r.score.toFixed(2)) : pct(r.score));
const gap = (n, crib) => signed(crib ? n.toFixed(2) : `${(100 * n).toFixed(1)} pp`);
function decision(row, report, names) {
  if (row.line.startsWith("discard ") && report.hand) {
    return `Discard ${row.line.split(" ").slice(1).map(mini).join("")}`;
  }
  if (report.mode === "position") return escapeHtml(names.line(row.line).text);
  return escapeHtml(row.label.replace(" · Curve keep", ""));
}

// Say how a move did, for the table after you play it.
export function standing(report, row, names) {
  const crib = report.mode === "cribbage";
  const [best] = report.rows;
  const says = (r) => (crib ? `averages ${points(r.score)} points` : `scores ${pct(r.score)}`);
  const place = `Your ${names ? "turn" : "move"} ${says(row)}`;
  // The Hearthstone table gives the place in its title.
  if (names)
    return row.vs_best?.gap ? `${place}. “${decision(best, report, names)}” ${says(best)}.` : `${place}.`;
  if (row === best) return `${place}, the best of ${report.rows.length}.`;
  if (!row.vs_best.gap) return `${place}, level with the best.`;
  const name = decision(best, report).replace(/^\w/, (c) => c.toLowerCase());
  return `${place}, #${report.rows.indexOf(row) + 1} of ${report.rows.length}. The best, ${name}, ${says(best)}.`;
}

const list = (items) =>
  items.length > 1 ? `${items.slice(0, -1).join(", ")} and ${items.at(-1)}` : items.join("");

let opened;
export function results({ report, ms, memory }, names, all, picked) {
  const { mode, rows, trials, seed, exact } = report;
  const crib = mode === "cribbage";
  const lab = !report.hand;
  $("results").classList.toggle("points", crib);
  const duration = ms >= 1000 ? `${(ms / 1000).toFixed(2)} s` : `${ms < 1 ? "<1" : Math.round(ms)} ms`;
  $("meta").textContent =
    `${count(trials)} ${exact ? "combinations" : "deals"} · ${rows.length} ${rows.length === 1 ? "line" : "lines"} · ${duration}`;
  $("memory").textContent = `Seed ${seed} · ${(memory / 1048576).toFixed(1)} MiB WASM memory`;
  $("hint").textContent = crib
    ? "Average net points. The crib and heels count against you when the crib is theirs."
    : lab
      ? `The share of games won. Draws and unfinished games count as half. The computer plays ${mode === "position" ? "both sides after your turn" : "both decks"}.`
      : "A win scores 1 and a tie scores ½. Gaps are in percentage points.";
  const legend = ["Win", lab ? "Draw or open" : mode === "blackjack" ? "Push" : "Tie", "Loss"];
  document.querySelector(".legend").innerHTML = legend.map((s) => `<span>${s}</span>`).join("");
  const warnings = mode === "position" ? [...report.warnings] : [];
  if (lab) {
    // Cards that random effects bring in now and then would drown the rest.
    const often = rows
      .flatMap((row) => row.gaps)
      .filter((g) => g.kind === "omitted" && g.count >= trials / 10);
    const ignored = [...new Set(often.map((g) => names.name(g.card)))];
    if (ignored.length) {
      const some = ignored.slice(0, 4);
      if (ignored.length > 4) some.push(`${ignored.length - 4} more`);
      warnings.push(`The simulator skips the text of ${list(some)}.`);
    }
  }
  message("notice", warnings.join(" "));
  const shown = all ? rows : rows.slice(0, 5);
  const selected = rows.find((row) => row.line === picked);
  if (selected && !shown.includes(selected)) shown.push(selected);
  if (!shown.some((row) => row.line === opened)) opened = undefined;
  $("rows").replaceChildren(
    ...shown.map((row) => {
      const i = rows.indexOf(row);
      const el = document.createElement("div");
      el.className = `row${i ? "" : " winner"}`;
      const values = crib
        ? `<span class="values">Hand&nbsp;${row.hand.toFixed(2)} · Crib&nbsp;${points(row.crib)} · Heels&nbsp;${points(row.heels)}</span>`
        : `<span class="bar" title="${row.wins} wins · ${row.draws} ties · ${row.open} open · ${row.losses} losses">
       ${[row.wins, row.draws + row.open, row.losses].map((n) => `<i style="width:${(n * 100) / trials}%"></i>`).join("")}</span>`;
      el.innerHTML = `<button type="button" aria-expanded="false">
      <span class="place">${i + 1}</span>
      <span class="result-label">${decision(row, report, names)}${picked === row.line ? '<small class="mine">You</small>' : ""}</span>
      <strong>${score(row, crib)}</strong>
      ${values}
      <span class="gap">${row.vs_best?.gap ? gap(row.vs_best.gap, crib) : "Best"}</span>
      ${icon("arrow")}</button>`;
      const button = el.firstElementChild;
      const toggle = (open) => {
        button.ariaExpanded = String(open);
        if (open)
          el.insertAdjacentHTML("beforeend", `<div class="detail">${detail(report, row, names)}</div>`);
        else el.querySelector(".detail")?.remove();
        for (const act of ["show", "watch"]) {
          const link = el.querySelector(`[data-${act}]`);
          if (link) link.onclick = () => names[act](row);
        }
      };
      button.onclick = () => {
        const open = button.ariaExpanded !== "true";
        // One row at a time keeps the ranking readable.
        if (open) $("rows").querySelector("[aria-expanded=true]")?.click();
        opened = open ? row.line : undefined;
        toggle(open);
      };
      if (row.line === opened) toggle(true);
      return el;
    }),
  );
  $("toggle-rows").hidden = rows.length <= 5;
  $("toggle-rows").textContent = all ? "Show top 5" : `Show all ${rows.length} lines`;
}

const eventLine = (text) => escapeHtml(text).replace(/\b[A2-9TJQK][CDHS]\b/g, (c) => mini(c));

function detail(report, row, names) {
  const { rows, trials, mode, seed, exact } = report;
  const crib = mode === "cribbage";
  const vs = row.vs_best;
  const sample =
    report.hand && row.trace?.length
      ? `<h3>${exact ? "One possible deal" : `First trial · Seed ${seed}`}</h3>
    <ol class="trace">${row.trace.map((e) => `<li>${eventLine(e)}</li>`).join("")}</ol>`
      : "";
  const summary = crib
    ? ""
    : `<p>${count(row.wins)} wins · ` +
      (report.hand || row.draws ? `${count(row.draws)} ${report.hand ? "ties" : "draws"} · ` : "") +
      `${count(row.losses)} losses${row.open ? ` · ${count(row.open)} unfinished` : ""}</p>`;
  const leader = vs
    ? `<p>${gap(vs.gap, crib)}${exact ? "" : ` ± ${gap(vs.margin, crib)}`} compared with <b>${decision(rows[0], report, names)}</b>. Outcomes differed on ${count(vs.changes)} of ${count(trials)} deals.</p>`
    : "<p>The highest average with these settings.</p>";
  const uncertainty =
    vs && !exact && Math.abs(vs.gap) <= vs.margin
      ? "<p>The approximate 95% interval includes zero. A larger sample may help distinguish these choices.</p>"
      : "";
  if (report.hand) return summary + leader + uncertainty + sample;
  let lab = `<p class="actions">${
    mode === "position" ? '<button type="button" class="link" data-show>Show on the table</button>' : ""
  }<button type="button" class="link" data-watch>Watch a game</button></p>`;
  if (mode === "position") {
    const f = row.first;
    const often = [
      [f.win_now, "wins this turn"],
      [report.horizon && f.win_by_next, "wins by your next turn"],
      [report.horizon && f.dead_on_reply, "dies to the reply"],
      [report.horizon && f.cleared, "loses its whole board to the reply"],
    ].filter(([n]) => n);
    if (often.length)
      lab += `<p>This turn ${list(often.map(([n, what]) => `${what} in ${pct(n / trials)}`))} of games.</p>`;
    if (row.replies.length)
      lab += `<p>The opponent’s most common answers: ${row.replies
        .slice(0, 4)
        .map((r) => `${escapeHtml(names.name(r.card))} (${pct(r.count / trials)})`)
        .join(", ")}.</p>`;
    if (report.watch.length)
      lab += `<p>In hand now, and after a draw: ${report.watch
        .map((r) => `${escapeHtml(names.name(r.card))} ${pct(r.hand)}, ${pct(r.after_draw)}`)
        .join("; ")}.</p>`;
    const families = Object.entries(report.families);
    if (families.length > 1)
      lab += `<p>Likely decks: ${families.map(([name, n]) => `${escapeHtml(name)} ${pct(n)}`).join(", ")}.</p>`;
  }
  for (const [kind, title] of [
    ["omitted", "Text skipped"],
    ["estimated", "Played roughly"],
  ]) {
    const cards = row.gaps.filter((g) => g.kind === kind);
    if (!cards.length) continue;
    const some = cards
      .slice(0, 20)
      .map((g) => `${escapeHtml(names.name(g.card))} (${pct(g.count / trials)})`);
    if (cards.length > 20) some.push(`${count(cards.length - 20)} more that came up less often`);
    lab += `<details><summary>${title}: ${count(cards.length)} cards</summary><p>${list(some)}</p></details>`;
  }
  return summary + leader + uncertainty + lab;
}
