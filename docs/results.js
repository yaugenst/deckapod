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
  if (report.mode === "position") {
    const text = row.label.replace(/\b[A-Za-z0-9_]+(?= \(hand #)/g, (id) => names.get(id)?.name || id);
    return `<span class="line-name">${escapeHtml(text)}</span>`;
  }
  return escapeHtml(row.label);
}

// Say how a move did, for the table after you play it.
export function standing(report, row) {
  const crib = report.mode === "cribbage";
  const [best] = report.rows;
  const says = (r) => (crib ? `averages ${points(r.score)} points` : `scores ${pct(r.score)}`);
  const place = `Your move ${says(row)}`;
  if (row === best) return `${place}, the best of ${report.rows.length}.`;
  if (!row.vs_best.gap) return `${place}, level with the best.`;
  const name = decision(best, report).replace(/^\w/, (c) => c.toLowerCase());
  return `${place}, #${report.rows.indexOf(row) + 1} of ${report.rows.length}. The best, ${name}, ${says(best)}.`;
}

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
      ? "A win scores 1. Draws and unfinished games score ½. Gaps are in percentage points."
      : "A win scores 1 and a tie scores ½. Gaps are in percentage points.";
  const legend = ["Win", lab ? "Draw or open" : mode === "blackjack" ? "Push" : "Tie", "Loss"];
  document.querySelector(".legend").innerHTML = legend.map((s) => `<span>${s}</span>`).join("");
  const warnings = mode === "position" ? [...report.warnings] : [];
  if (lab) {
    const best = rows[0];
    if (best.estimated || best.omitted)
      warnings.push(
        `For the leading line, ${count(best.estimated)} trials used estimates and ${count(best.omitted)} skipped effects.`,
      );
    warnings.push("Rules coverage is partial. Open a row for details.");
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

function eventLine(e, names) {
  if (typeof e === "string") return escapeHtml(e).replace(/\b[A2-9TJQK][CDHS]\b/g, (c) => mini(c));
  const owner = (s) => (s === "us" ? "You" : "Opponent");
  const ref = (x) => (x.hero ? owner(x.hero) : `Unit #${x.minion}`);
  const side = owner(e.side);
  const card = names.get(e.card)?.name || e.card;
  switch (e.event) {
    case "start":
      return `<b>${side} · Turn ${e.turn}</b>`;
    case "play":
      return `${side} · Play ${escapeHtml(card)}`;
    case "summon":
      return `${side} · Summon ${escapeHtml(card)} #${e.unit} (${e.attack}/${e.health})`;
    case "strike":
      return `${ref(e.attacker)} → ${ref(e.target)} (${e.attack} attack)`;
    case "hit":
      return `${ref(e.target)} · ${e.amount} damage · ${e.remaining} health left`;
    case "steal":
      return `${ref(e.target)} · ${e.amount} health stolen`;
    case "power":
      return `${side} · Hero power`;
    case "break":
      return `${side} · Weapon breaks`;
    case "revive":
      return `${side} · Revive at ${e.remaining} health`;
    case "death":
      return `Unit #${e.unit} dies`;
    case "reborn":
      return `Unit #${e.old} returns as #${e.new}`;
    case "end":
      return `${side} · End turn`;
  }
}

function detail(report, row, names) {
  const { rows, trials, mode, seed, exact } = report;
  const crib = mode === "cribbage";
  const vs = row.vs_best;
  const sample = row.trace?.length
    ? `<h3>${exact ? "One possible deal" : `First trial · Seed ${seed}`}</h3>
    <ol class="trace">${row.trace.map((e) => `<li>${eventLine(e, names)}</li>`).join("")}</ol>`
    : "";
  const summary = crib
    ? ""
    : `<p>${count(row.wins)} wins · ${count(row.draws)} ties · ${count(row.losses)} losses` +
      (report.hand ? "" : ` · ${count(row.open)} unfinished`) +
      "</p>";
  const leader = vs
    ? `<p>${gap(vs.gap, crib)}${exact ? "" : ` ± ${gap(vs.margin, crib)}`} compared with <b>${decision(rows[0], report, names)}</b>. Outcomes differed on ${count(vs.changes)} of ${count(trials)} deals.</p>`
    : "<p>The highest average with these settings.</p>";
  const uncertainty =
    vs && !exact && Math.abs(vs.gap) <= vs.margin
      ? "<p>The approximate 95% interval includes zero. A larger sample may help distinguish these choices.</p>"
      : "";
  let lab = "";
  if (mode === "selfplay") lab = `<p>${report.warnings.map(escapeHtml).join(" ")}</p>`;
  if (mode === "position") {
    const f = row.first;
    lab += `<h3>Immediate outcomes</h3><p>${pct(f.win_now / trials)} win now.`;
    if (report.horizon)
      lab += ` ${pct(f.win_by_next / trials)} win by your next turn. ${pct(f.dead_on_reply / trials)} die on the reply. ${pct(f.cleared / trials)} lose their whole board on the reply.`;
    lab += `</p><p>Line <code>${escapeHtml(row.line)}</code></p>`;
    if (row.replies.length)
      lab +=
        "<p>Frequent replies · " +
        row.replies.map((r) => `${escapeHtml(names.get(r.card)?.name || r.card)} × ${r.count}`).join(", ") +
        "</p>";
    if (report.watch.length)
      lab +=
        "<p>In hand / after draw · " +
        report.watch.map((r) => `${escapeHtml(r.card)} ${pct(r.hand)} / ${pct(r.after_draw)}`).join(", ") +
        "</p>";
    lab +=
      "<p>Opponent weights · " +
      Object.entries(report.families)
        .map(([name, n]) => `${escapeHtml(name)} ${pct(n)}`)
        .join(", ") +
      "</p>";
  }
  if (row.gaps) {
    lab += `<h3>Known coverage gaps</h3><p>${count(row.estimated)} trials used estimates. ${count(row.omitted)} trials omitted effects. Some effects may be untracked.</p>`;
    if (row.gaps.length)
      lab +=
        "<p>" +
        row.gaps
          .map((g) => `${escapeHtml(names.get(g.card)?.name || g.card)} · ${g.kind} × ${g.count}`)
          .join("<br>") +
        "</p>";
  }
  return summary + leader + uncertainty + lab + sample;
}
