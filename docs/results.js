// Turn the report of a comparison into what the analysis panel shows.
import { mini } from "./art.js";
import { heroName } from "./pool.js";
import { number, percent, t, translate } from "./text.js";
import { escapeHtml } from "./ui.js";

const pct = (n) => percent(n, 1);
const digits = (n) => ({ minimumFractionDigits: n, maximumFractionDigits: n });
const average = (n) => number(n, digits(2));
const points = (n) => number(n, { ...digits(2), signDisplay: "exceptZero" });
const gap = (n, crib) => (crib ? average(n) : number(100 * n, digits(1)));
const list = (items) =>
  items.length > 1 ? t`${items.slice(0, -1).join(", ")} and ${items.at(-1)}` : items.join("");
const styles = { balanced: t`Balanced`, control: t`Control`, pressure: t`Pressure` };

/** Name a line as markup, for the ranking and the list of your moves. */
export function moveName(report, row, names) {
  if (row.line.startsWith("discard ") && report.hand)
    return t`Discard ${row.line.split(" ").slice(1).map(mini).join("")}`;
  if (report.mode === "position") return escapeHtml(names.line(row.line).text);
  if (report.mode === "selfplay") return styles[row.line.split("/")[0]];
  return escapeHtml(translate(row.label));
}

// Say how a move did, for the table after you play it.
export function standing(report, row, names) {
  const { mode, rows } = report;
  const [best] = rows;
  const [score, top] = [row, best].map((r) =>
    mode === "cribbage" ? t`${points(r.score)} points` : pct(r.score),
  );
  const name = moveName(report, best, names);
  // The Hearthstone table gives the place in its title.
  if (names)
    return row.vs_best?.gap
      ? t`Your turn scores ${score}. “${name}” scores ${top}.`
      : t`Your turn scores ${score}.`;
  if (row === best) return t`Your move scores ${score}, the best of ${rows.length}.`;
  if (!row.vs_best.gap) return t`Your move scores ${score}, level with the best.`;
  return t`Your move scores ${score}, #${rows.indexOf(row) + 1} of ${rows.length}. The best is “${name}” with ${top}.`;
}

/** Recall the position of a study once the table has moved on. */
export function situation(report, vs) {
  const cards = report.hand?.map(mini).join("");
  if (!cards) return escapeHtml(t`Turn ${report.turn} against ${heroName(vs)}`);
  return report.dealer ? t`${cards} against ${mini(report.dealer)}` : cards;
}

/** The ranking of a study. `names` names cards and lines for Hearthstone. */
export function ranking({ report, ms }, names) {
  const { mode, rows, trials, exact } = report;
  const crib = mode === "cribbage";
  const lab = !report.hand;
  const duration = ms >= 1000 ? `${average(ms / 1000)} s` : `${ms < 1 ? "<1" : Math.round(ms)} ms`;
  const sample = exact
    ? t`${rows.length} moves on the same ${trials} combinations`
    : mode === "selfplay"
      ? t`${rows.length} strategies on the same ${trials} deals`
      : t`${rows.length} moves on the same ${trials} deals`;
  return {
    meta: `${sample} · ${duration}`,
    notice: lab ? warnings(report, names) : "",
    legend: crib ? [] : [t`Win`, lab ? t`Draw or open` : mode === "blackjack" ? t`Push` : t`Tie`, t`Loss`],
    hint: crib
      ? t`Average net points. The crib and heels count against you when the crib is theirs.`
      : lab
        ? `${t`The share of games won. Draws and unfinished games count as half.`} ${mode === "position" ? t`The computer plays both sides after your turn.` : t`The computer plays both decks.`}`
        : t`The share of deals won. A tie counts as half.`,
    lost: (sum) => t`${gap(sum, crib)} points`,
    rows: rows.map((row) => {
      const vs = row.vs_best;
      return {
        id: row.line,
        label: moveName(report, row, names),
        value: crib ? average(row.score) : pct(row.score),
        bar: crib ? undefined : [row.wins, row.draws + row.open, row.losses].map((n) => n / trials),
        title: t`${row.wins} wins, ${row.draws + row.open} ties or open, ${row.losses} losses`,
        values:
          crib &&
          t`Hand&nbsp;${average(row.hand)} · Crib&nbsp;${points(row.crib)} · Heels&nbsp;${points(row.heels)}`,
        cost: Math.abs(vs?.gap || 0),
        close: Boolean(vs && !exact && Math.abs(vs.gap) <= vs.margin),
        gap: vs?.gap ? gap(vs.gap, crib) : t`Best`,
        detail: detail(report, row, names),
      };
    }),
  };
}

// Cards that random effects bring in now and then would drown the rest.
function warnings({ mode, rows, trials, warnings: said }, names) {
  const often = rows.flatMap((row) => row.gaps).filter((g) => g.kind === "omitted" && g.count >= trials / 10);
  const ignored = [...new Set(often.map((g) => names.name(g.card)))];
  const all = mode === "position" ? said.map(translate) : [];
  if (ignored.length) {
    const some = ignored.slice(0, 4);
    if (ignored.length > 4) some.push(t`${ignored.length - 4} more`);
    all.push(t`The simulator skips the text of ${list(some)}.`);
  }
  return all.join(" ");
}

const eventLine = (text) => escapeHtml(translate(text)).replace(/\b[A2-9TJQK][CDHS]\b/g, (c) => mini(c));

function detail(report, row, names) {
  const { rows, trials, mode, seed, exact } = report;
  const crib = mode === "cribbage";
  const vs = row.vs_best;
  const sample =
    report.hand && row.trace?.length
      ? `<h3>${exact ? t`One possible deal` : t`First trial · Seed ${String(seed)}`}</h3>
    <ol class="trace">${row.trace.map((e) => `<li>${eventLine(e)}</li>`).join("")}</ol>`
      : "";
  const summary = crib
    ? ""
    : `<p>${[
        t`${row.wins} wins`,
        report.hand ? t`${row.draws} ties` : row.draws && t`${row.draws} draws`,
        t`${row.losses} losses`,
        row.open && t`${row.open} unfinished`,
      ]
        .filter(Boolean)
        .join(" · ")}</p>`;
  const leader = vs
    ? `<p>${t`${gap(vs.gap, crib) + (exact ? "" : ` ± ${gap(vs.margin, crib)}`)} points compared with <b>${moveName(report, rows[0], names)}</b>.`} ${t`Outcomes differed on ${vs.changes} of ${trials} deals.`}</p>`
    : `<p>${t`The highest average with these settings.`}</p>`;
  const uncertainty =
    vs && !exact && Math.abs(vs.gap) <= vs.margin
      ? `<p>${t`The approximate 95% interval includes zero. A larger sample may help distinguish these choices.`}</p>`
      : "";
  if (report.hand) return summary + leader + uncertainty + sample;
  let lab = "";
  if (mode === "position") {
    const f = row.first;
    const share = (n) => pct(n / trials);
    const often = [
      f.win_now && t`Wins this turn in ${share(f.win_now)} of games.`,
      report.horizon && f.win_by_next && t`Wins by your next turn in ${share(f.win_by_next)} of games.`,
      report.horizon && f.dead_on_reply && t`Dies to the reply in ${share(f.dead_on_reply)} of games.`,
      report.horizon && f.cleared && t`Loses its whole board to the reply in ${share(f.cleared)} of games.`,
    ].filter(Boolean);
    if (often.length) lab += `<p>${often.join(" ")}</p>`;
    if (row.replies.length)
      lab += `<p>${t`The opponent’s most common answers: ${row.replies
        .slice(0, 4)
        .map((r) => `${escapeHtml(names.name(r.card))} (${share(r.count)})`)
        .join(", ")}.`}</p>`;
    if (report.watch.length)
      lab += `<p>${t`In hand now, and after a draw: ${report.watch
        .map((r) => `${escapeHtml(names.name(r.card))} ${pct(r.hand)}, ${pct(r.after_draw)}`)
        .join("; ")}.`}</p>`;
    const families = Object.entries(report.families);
    if (families.length > 1)
      lab += `<p>${t`Likely decks: ${families.map(([name, n]) => `${escapeHtml(heroName(name))} ${pct(n)}`).join(", ")}.`}</p>`;
  }
  for (const [kind, title] of [
    ["omitted", (n) => t`Text skipped: ${n} cards`],
    ["estimated", (n) => t`Played roughly: ${n} cards`],
  ]) {
    const cards = row.gaps.filter((g) => g.kind === kind);
    if (!cards.length) continue;
    const some = cards
      .slice(0, 20)
      .map((g) => `${escapeHtml(names.name(g.card))} (${pct(g.count / trials)})`);
    if (cards.length > 20) some.push(t`${cards.length - 20} more that came up less often`);
    lab += `<details><summary>${title(cards.length)}</summary><p>${list(some)}</p></details>`;
  }
  return summary + leader + uncertainty + lab;
}
