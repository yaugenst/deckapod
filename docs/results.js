import { icon, mini } from "./art.js";
import { $, count, escapeHtml, message } from "./ui.js";

const pct = (n) => `${(n * 100).toFixed(1)}%`;
const points = (n) => (n > 0 ? "+" : "") + n.toFixed(2);
const score = (r, crib) => (crib ? r.score.toFixed(2) : pct(r.score));
const gap = (n, crib) => (crib ? n.toFixed(2) : `${(100 * n).toFixed(1)} pp`);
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

export function results({ report, ms, memory }, names, all, picked) {
  const { mode, rows, trials, seed, exact } = report;
  const crib = mode === "cribbage";
  const lab = !report.hand;
  $("results").classList.toggle("points", crib);
  const duration = ms >= 1000 ? `${(ms / 1000).toFixed(2)} s` : `${ms < 1 ? "<1" : Math.round(ms)} ms`;
  $("meta").textContent =
    `${count(trials)} ${exact ? "combinations" : "trials"} · ${rows.length} ${rows.length === 1 ? "line" : "lines"} · ${duration}`;
  $("memory").textContent = `Seed ${seed} · ${(memory / 1048576).toFixed(1)} MiB WASM memory`;
  $("line-label").textContent = mode === "selfplay" ? "Strategy" : "Decision";
  $("score-label").textContent = crib ? "Net pts" : "Score";
  $("hint").textContent = crib
    ? "Hand points plus signed crib and heels. Higher is better."
    : lab
      ? "Wins score 1. Draws and unfinished games score ½. Gaps are in percentage points."
      : "A win scores 1 and a tie scores ½. Gaps are in percentage points.";
  const legend = crib
    ? ["Hand", "Crib", "Heels"]
    : ["Win", lab ? "Draw / open" : mode === "blackjack" ? "Push" : "Tie", "Loss"];
  document.querySelector(".legend").innerHTML = legend.map((s) => `<span>${s}</span>`).join("");
  const warnings = mode === "position" ? [...report.warnings] : [];
  if (lab) {
    const best = rows[0];
    if (best.estimated || best.omitted)
      warnings.push(
        `For the leading line, ${count(best.estimated)} trials used estimates and ${count(best.omitted)} skipped effects.`,
      );
    warnings.push("Rules coverage is partial. Select a row for details.");
  }
  message("notice", warnings.join(" "));
  const wrap = $("rows");
  const shown = all ? rows : rows.slice(0, 5);
  const selected = rows.find((row) => row.line === picked);
  if (selected && !shown.includes(selected)) shown.push(selected);
  wrap.innerHTML = shown
    .map((row) => {
      const i = rows.indexOf(row);
      const yours = picked === row.line;
      const values = crib
        ? `<div class="points-values"><span>${row.hand.toFixed(2)}</span><span>${points(row.crib)}</span><span>${points(row.heels)}</span></div>`
        : `<div class="bar" title="${row.wins} wins · ${row.draws} ties · ${row.open} open · ${row.losses} losses">
       ${[row.wins, row.draws + row.open, row.losses].map((n) => `<span style="width:${(n * 100) / trials}%"></span>`).join("")}</div>`;
      return `<button class="rgrid result-row ${i ? "" : "winner"}" data-index="${i}">
      <span class="result-label"><span class="place">${i + 1}</span>${decision(row, report, names)}${yours ? '<small class="mine">You</small>' : ""}</span>
      ${values}
      <strong>${score(row, crib)}</strong>
      <span class="gap">${i === 0 || !row.vs_best.gap ? '<span class="best">Best</span>' : gap(row.vs_best.gap, crib).replace("-", "−")}</span>
      ${icon("arrow")}</button>`;
    })
    .join("");
  for (const b of wrap.children) b.onclick = () => detail(report, rows[Number(b.dataset.index)], names);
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

export function detail(report, row, names, played = false) {
  const { rows, trials, mode, seed, exact } = report;
  const crib = mode === "cribbage";
  const vs = row.vs_best;
  const rank = rows.indexOf(row) + 1;
  $("detail-title").innerHTML = decision(row, report, names);
  const sample = row.trace?.length
    ? `<h3>${exact ? "One possible deal" : `First trial · Seed ${seed}`}</h3>
    <ol class="trace">${row.trace.map((e) => `<li>${eventLine(e, names)}</li>`).join("")}</ol>`
    : "";
  const summary = crib
    ? `Hand ${row.hand.toFixed(2)} · Crib ${points(row.crib)} · Heels ${points(row.heels)}`
    : `${count(row.wins)} wins · ${count(row.draws)} ties · ${count(row.losses)} losses` +
      (report.hand ? "" : ` · ${count(row.open)} unfinished`);
  const leader = vs
    ? `<p>${gap(vs.gap, crib)}${exact ? "" : ` ± ${gap(vs.margin, crib)}`} compared with <b>${decision(rows[0], report, names)}</b>. Outcomes differed on ${count(vs.changes)} of ${count(trials)} deals.</p>`
    : "<p>Highest average for these settings.</p>";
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
  $("detail-body").innerHTML =
    `<div class="summary"><b>${score(row, crib)}${crib ? " pts" : ""}</b><span>${played ? "Your move · " : ""}#${rank} of ${rows.length}</span></div>
    ${played ? sample : ""}<h3>${count(trials)} ${exact ? "combinations" : "paired trials"}</h3><p>${summary}</p>${leader}${uncertainty}${lab}${played ? "" : sample}`;
  $("detail").showModal();
}
