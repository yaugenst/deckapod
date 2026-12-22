// Turn the report of a comparison into what the analysis panel shows.
import { mini } from "./art.js";
import { count, escapeHtml, signed } from "./ui.js";

const pct = (n) => `${(n * 100).toFixed(1)}%`;
const points = (n) => signed((n > 0 ? "+" : "") + n.toFixed(2));
const gap = (n, crib) => signed(crib ? n.toFixed(2) : (100 * n).toFixed(1));
const list = (items) =>
  items.length > 1 ? `${items.slice(0, -1).join(", ")} and ${items.at(-1)}` : items.join("");

/** Name a line as markup, for the ranking and the list of your moves. */
export function moveName(report, row, names) {
  if (row.line.startsWith("discard ") && report.hand)
    return `Discard ${row.line.split(" ").slice(1).map(mini).join("")}`;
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
    return row.vs_best?.gap ? `${place}. “${moveName(report, best, names)}” ${says(best)}.` : `${place}.`;
  if (row === best) return `${place}, the best of ${report.rows.length}.`;
  if (!row.vs_best.gap) return `${place}, level with the best.`;
  const name = moveName(report, best).replace(/^\w/, (c) => c.toLowerCase());
  return `${place}, #${report.rows.indexOf(row) + 1} of ${report.rows.length}. The best, ${name}, ${says(best)}.`;
}

/** Recall the position of a study once the table has moved on. */
export function situation(report, vs) {
  const cards = report.hand?.map(mini).join("");
  if (!cards) return escapeHtml(`Turn ${report.turn} against ${vs}`);
  return report.dealer ? `${cards} against ${mini(report.dealer)}` : cards;
}

/** The ranking of a study. `names` names cards and lines for Hearthstone. */
export function ranking({ report, ms }, names) {
  const { mode, rows, trials, exact } = report;
  const crib = mode === "cribbage";
  const lab = !report.hand;
  const duration = ms >= 1000 ? `${(ms / 1000).toFixed(2)} s` : `${ms < 1 ? "<1" : Math.round(ms)} ms`;
  const kind = mode === "selfplay" ? "strategies" : "moves";
  return {
    meta: `${rows.length} ${kind} on the same ${count(trials)} ${exact ? "combinations" : "deals"} · ${duration}`,
    notice: lab ? warnings(report, names) : "",
    legend: crib ? [] : ["Win", lab ? "Draw or open" : mode === "blackjack" ? "Push" : "Tie", "Loss"],
    hint: crib
      ? "Average net points. The crib and heels count against you when the crib is theirs."
      : lab
        ? `The share of games won. Draws and unfinished games count as half. The computer plays ${mode === "position" ? "both sides after your turn" : "both decks"}.`
        : "The share of deals won. A tie counts as half.",
    lost: (sum) => `${crib ? sum.toFixed(2) : (100 * sum).toFixed(1)} points`,
    rows: rows.map((row) => {
      const vs = row.vs_best;
      return {
        id: row.line,
        label: moveName(report, row, names),
        value: crib ? signed(row.score.toFixed(2)) : pct(row.score),
        bar: crib ? undefined : [row.wins, row.draws + row.open, row.losses].map((n) => n / trials),
        title: `${row.wins} wins, ${row.draws + row.open} ties or open, ${row.losses} losses`,
        values:
          crib &&
          `Hand&nbsp;${row.hand.toFixed(2)} · Crib&nbsp;${points(row.crib)} · Heels&nbsp;${points(row.heels)}`,
        cost: Math.abs(vs?.gap || 0),
        close: Boolean(vs && !exact && Math.abs(vs.gap) <= vs.margin),
        gap: vs?.gap ? gap(vs.gap, crib) : "Best",
        detail: detail(report, row, names),
      };
    }),
  };
}

// Cards that random effects bring in now and then would drown the rest.
function warnings({ mode, rows, trials, warnings: said }, names) {
  const often = rows.flatMap((row) => row.gaps).filter((g) => g.kind === "omitted" && g.count >= trials / 10);
  const ignored = [...new Set(often.map((g) => names.name(g.card)))];
  const all = mode === "position" ? [...said] : [];
  if (ignored.length) {
    const some = ignored.slice(0, 4);
    if (ignored.length > 4) some.push(`${ignored.length - 4} more`);
    all.push(`The simulator skips the text of ${list(some)}.`);
  }
  return all.join(" ");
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
    ? `<p>${gap(vs.gap, crib)}${exact ? "" : ` ± ${gap(vs.margin, crib)}`} points compared with <b>${moveName(report, rows[0], names)}</b>. Outcomes differed on ${count(vs.changes)} of ${count(trials)} deals.</p>`
    : "<p>The highest average with these settings.</p>";
  const uncertainty =
    vs && !exact && Math.abs(vs.gap) <= vs.margin
      ? "<p>The approximate 95% interval includes zero. A larger sample may help distinguish these choices.</p>"
      : "";
  if (report.hand) return summary + leader + uncertainty + sample;
  let lab = "";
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
