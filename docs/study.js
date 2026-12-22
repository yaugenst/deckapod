// The screen for single decisions: a table, its settings and the analysis.
import { analysis } from "./analysis.js";
import { icon } from "./art.js";
import {
  base,
  cancel,
  drawMatchup,
  drawTable,
  sayLine,
  setTable,
  showLine,
  stopWatching,
  watch,
} from "./board.js";
import { games, picker, renderDeal, renderHand } from "./classic.js";
import { editor } from "./editor.js";
import { library, restore } from "./library.js";
import { parlor } from "./parlor.js";
import { heroName } from "./pool.js";
import { moveName, ranking, situation, standing } from "./results.js";
import { number, t } from "./text.js";
import { $, ask, message } from "./ui.js";

const settings = $("settings");
const classic = (id) => Object.hasOwn(games, id);
const randomSeed = () => Math.floor(Math.random() * 1e8);
let mode, study, position, current, picked, drawn;
let latest = 0;
let labMode = "position";
let mine = [];
let onTable;
const hands = Object.fromEntries(
  Object.entries(games).map(([id, { hand, dealer }]) => [id, { hand, dealer }]),
);
const horizons = { position: 5, selfplay: 20 };

const crab = parlor($("booth"));
const panel = analysis($("analysis"), {
  foot: `<button type="button" class="link" id="download" disabled>${icon("download")}${t`Export JSON`}</button>`,
});

// Editors take the table's place on the page and hand it back when done.
let place;
function swap(id) {
  if (id !== "table") stopWatching();
  const from = place;
  place = id;
  for (const el of ["table", "picker", "editor"]) $(el).hidden = el !== id;
  $("library").hidden = id !== "library";
  $("workbench").hidden = id === "library";
  $("edit").ariaExpanded = String(id !== "table");
  if ($(id).getBoundingClientRect().top < 0) scrollTo(0, 0);
  if (id !== "table") $(id).querySelector("h2").focus({ preventScroll: true });
  else if (from && from !== "table") $("edit").focus();
}

function configure(id) {
  mode = id;
  current = picked = undefined;
  panel.clear();
  if (!$("seed").validity.valid) $("seed").value = 1967;
  const lab = !classic(id);
  const self = id === "selfplay";
  if (lab) labMode = id;
  place = undefined;
  swap("table");
  $("hand-actions").hidden = false;
  for (const b of $("custom-modes").children) b.ariaPressed = String(b.id === id);
  $("title").textContent = lab ? "Hearthstone" : games[id].title;
  $("decks").hidden = $("custom-modes").hidden = $("rounds").hidden = $("opponent-label").hidden = !lab;
  $("style-label").hidden = id !== "position";
  $("seat-label").hidden = !self;
  $("matchup-label").hidden = !self || study.info.opponents === 1;
  $("horizon-label").textContent = self ? t`Rounds at most` : t`Rounds to play on`;
  $("horizon").min = self ? 1 : 0;
  $("horizon").max = self ? 100 : 30;
  $("horizon").value = horizons[id] ?? 5;
  $("exact-label").hidden = $("crib-rule").hidden = id !== "cribbage";
  $("dealer-rule").hidden = id !== "blackjack";
  $("rule").textContent = !lab
    ? ""
    : self
      ? t`Play your deck three ways against the same opening hands, and see which one wins more.`
      : t`Play one turn. The simulator tries it, and every other opening move, against the same hidden cards.`;
  $("house-rules").textContent = lab ? "" : games[id].rule;
  $("edit").textContent = lab ? t`Edit board` : t`Set hand`;
  $("edit").hidden = self;
  $("reset").hidden = self;
  exactMode();
}
function exactMode() {
  const exact = mode === "cribbage" && $("exact").checked;
  $("trials").closest("fieldset").hidden = $("seed-label").hidden = exact;
  $("seed").disabled = exact;
}

function request(input = {}) {
  const common = {
    trials: Number(settings.elements.trials.value),
    seed: Number($("seed").value),
    trace: true,
  };
  if (classic(mode)) {
    const q = { game: mode, ...common, ...(input.hand || hands[mode]) };
    if (mode === "blackjack") q.hitSoft17 = $("soft").value === "hit";
    if (mode === "cribbage") {
      q.own = $("own").value === "ours";
      q.exact = $("exact").checked;
    }
    return q;
  }
  const lab = { ...common, horizon: Number($("horizon").value), opponent: $("opponent").value };
  if (mode === "selfplay") {
    const option = $("matchup").selectedOptions[0];
    return {
      ...lab,
      selfplay: true,
      vs: option.dataset.hero,
      family: option.dataset.family,
      first: $("seat").value === "both" ? undefined : $("seat").value === "us",
    };
  }
  // Your own turns join the opening moves that the engine suggests.
  const from = input.position || position;
  const own = [...(from.lines || []), ...mine];
  const lines = own.length ? [...new Set([...own, ...base().suggested])].slice(0, 16) : undefined;
  return { ...from, ...lab, style: $("style").value, lines, lenient: true };
}

// The Hearthstone screens name cards and lines instead of using their codes.
const words = () => ({
  name: (id) => study.pool.get(id).name,
  line: (line) => sayLine(study.pool, base(), line),
});

// Links in an open row of the ranking.
const find = (line) => current.report.rows.find((row) => row.line === line);
const acts = {
  play: { label: t`Play this`, before: true, run: (line) => choose(line) },
  show: {
    label: t`Show on the table`,
    run(line) {
      if (picked) panel.undo();
      picked = undefined;
      swap("table");
      onTable = undefined;
      showLine(line);
      $("table").scrollIntoView({ block: "nearest" });
    },
  },
  watch: { label: t`Watch a game`, run: (line) => watchGame(find(line)) },
};
const actsFor = {
  position: { show: acts.show, watch: acts.watch },
  selfplay: { watch: acts.watch },
};

// Watch one of the simulated games. The first is the one behind the first trial.
async function watchGame(row, offset = 0) {
  const { q } = current;
  const from = current;
  const seed = (q.seed + offset) % 4294967296;
  const once = { ...q, seed, trials: 1, trace: true, frames: true };
  if (mode === "selfplay") {
    const [style, keep] = row.line.split("/");
    Object.assign(once, { strategies: [{ style, keep }], first: q.first ?? offset % 2 === 0 });
  } else once.lines = [row.line];
  try {
    const { report } = await ask("run", { q: once });
    if (from !== current) return;
    onTable = "game";
    const hero = report.opponent || q.vs || study.lists.opponents[0].hero;
    const title = mode === "selfplay" ? moveName(current.report, row) : words().line(row.line).text;
    const played = { heroes: [study.info.hero, hero], row: report.rows[0], title, turn: q.turn };
    watch(study, played, {
      next: () => watchGame(row, offset + 1),
      leave: () => {
        onTable = undefined;
        show();
      },
    });
    if ($("table").getBoundingClientRect().top < 0) $("table").scrollIntoView();
  } catch (e) {
    message("error", e.message);
  }
}

// What the table asks for: compare this turn, take it back, or deal a new board.
async function onTurn(act, line) {
  if (act === "next") return deal();
  if (act === "again") return choose();
  if (!mine.includes(line) && !base().suggested.includes(line)) mine.push(line);
  if (current && !find(line)) await run();
  if (current && find(line)) choose(line);
}

function show() {
  if (!current) return;
  const { report } = current;
  const row = find(picked);
  if (!classic(mode)) {
    drawn = undefined;
    if (onTable === "game") return;
    if (mode === "selfplay") return drawMatchup({ study, ...current }, () => watchGame(report.rows[0]));
    const verdict = row
      ? {
          title:
            report.rows[0] === row
              ? t`The best of ${report.rows.length}`
              : !row.vs_best.gap
                ? t`Level with the best`
                : t`#${report.rows.indexOf(row) + 1} of ${report.rows.length}`,
          text: standing(report, row, words()),
        }
      : null;
    return drawTable(verdict);
  }
  if (row) {
    drawn = undefined;
    return renderDeal(report, row, { undo: () => choose(), next: deal });
  }
  // New settings leave a half-chosen discard alone.
  const { hand, dealer, own, hitSoft17 } = report;
  const same = JSON.stringify([mode, hand, dealer, own, hitSoft17]);
  if (same !== drawn) {
    renderHand(report, choose);
    crab.dealt();
  }
  drawn = same;
}
// The points a move clearly gave away, or nothing if it was close to the best.
function waste({ vs_best: vs }) {
  const crib = mode === "cribbage";
  const gap = Math.abs(vs?.gap || 0);
  if (gap <= (current.report.exact ? 0 : vs?.margin || 0) || gap < (crib ? 2.5 : 0.08)) return 0;
  return Math.round(crib ? gap : 100 * gap);
}
// Play a line on the table, or take the last one back.
function choose(line) {
  if (!current) return;
  if (line) panel.played(line, moveName(current.report, find(line), classic(mode) ? undefined : words()));
  else panel.undo();
  picked = line;
  show();
  if (line && classic(mode)) crab.over(find(line), waste(find(line)));
  $("table")
    .querySelector(line ? ".verdict" : "button")
    ?.focus({ preventScroll: !classic(mode) });
}
async function deal() {
  swap("table");
  $("seed").value = randomSeed();
  const again = picked;
  if (!classic(mode)) return run({ deal: true });
  await run({ hand: {} });
  if (again) $("table").querySelector("button")?.focus();
}

async function run(input = {}) {
  message("error");
  const wrong = settings.querySelector("input:invalid");
  if (wrong) {
    const name = wrong.closest("label").firstChild.textContent.trim() || $("horizon-label").textContent;
    return message("error", `${name}: ${wrong.validationMessage}`);
  }
  const turn = ++latest;
  $("workbench").ariaBusy = "true";
  // Quick runs finish before the status could be read.
  const slow = setTimeout(() => {
    panel.status(t`Simulating…`);
  }, 200);
  try {
    if (input.deal) {
      const seed = Number($("seed").value);
      const { report } = await ask("run", { q: { scenario: true, seed } });
      input = { position: report.position };
    }
    // Show the new board at once. The comparison takes a little longer.
    if (input.position) {
      await setTable(study, input.position, Number($("seed").value), onTurn);
      if (turn !== latest) return;
      position = input.position;
      mine = [];
      current = picked = onTable = undefined;
      if (place !== "editor") drawTable();
    }
    const q = request(input);
    const out = await ask("run", { q });
    if (turn !== latest) return;
    const { report } = out;
    if (classic(mode)) {
      hands[mode] = { hand: report.hand, dealer: report.dealer };
      Object.assign(q, hands[mode]);
    } else horizons[mode] = q.horizon;
    // The same hand with new settings keeps its place in the analysis.
    const fresh = !current || input.hand || mode === "selfplay";
    if (input.hand) picked = undefined;
    current = { ...out, q };
    const ranked = ranking(out, classic(mode) ? undefined : words());
    if (fresh)
      panel.decide({
        ranking: ranked,
        title: situation({ ...report, turn: q.turn }, q.vs),
        acts: actsFor[mode] || { play: acts.play },
        always: mode === "selfplay",
      });
    else panel.update(ranked);
    $("memory").textContent =
      t`Seed ${String(report.seed)} · ${number(out.memory / 1048576, { maximumFractionDigits: 1 })} MiB WASM memory`;
    $("download").disabled = false;
    show();
  } catch (e) {
    if (turn !== latest) return;
    if (input.position && place === "editor") throw e;
    message("error", e.message);
    $("table").textContent = t`Adjust the settings to run this again.`;
    onTable = undefined;
    panel.clear();
    $("download").disabled = true;
    drawn = current = undefined;
  } finally {
    clearTimeout(slow);
    if (turn === latest) $("workbench").ariaBusy = "false";
  }
}

function change(id) {
  if (id === mode) return;
  onTable = undefined;
  stopWatching();
  configure(id);
  if (id !== "position") return run();
  if (!position) return run({ deal: true });
  run({ position });
}

// New decks: refill the opponent choices and put a fresh board on the table.
function begin(next) {
  study = next;
  position = undefined;
  mode = undefined;
  const lists = study.lists.opponents;
  const heroes = [...new Set(lists.map((d) => d.hero))].sort();
  $("vs").replaceChildren(...heroes.map((hero) => new Option(heroName(hero), hero)));
  $("matchup").replaceChildren(new Option(t`All ${lists.length} lists`));
  for (const hero of heroes) {
    const byClass = lists.filter((d) => d.hero === hero);
    const group = document.createElement("optgroup");
    group.label = heroName(hero);
    const families = [...new Set(byClass.map((d) => d.name))].sort();
    if (families.length > 1) {
      const opt = new Option(t`All ${heroName(hero)} decks`);
      opt.dataset.hero = hero;
      group.append(opt);
    }
    for (const family of families) {
      const opt = new Option(heroName(family));
      opt.dataset.hero = hero;
      opt.dataset.family = family;
      group.append(opt);
    }
    $("matchup").append(group);
  }
  change(labMode);
}
function load() {
  swap("library");
  for (const b of document.querySelectorAll("#library [data-cancel]")) b.hidden = !study;
  library(begin);
}
export function leaveStudy() {
  stopWatching();
  crab.leave();
}
export async function openStudy(id) {
  crab.sit(id);
  if (classic(id)) return change(id);
  if (study) return change(labMode);
  // Nothing to compare until there are cards.
  const turn = ++latest;
  mode = undefined;
  $("title").textContent = "Hearthstone";
  $("rule").textContent = t`Play a turn from a real board, or run two decks against each other.`;
  $("house-rules").textContent = "";
  $("hand-actions").hidden = true;
  message("error");
  swap("table");
  $("workbench").hidden = true;
  const saved = await restore();
  if (turn !== latest) return;
  if (saved) begin(saved);
  else load();
}
for (const id of ["position", "selfplay"]) $(id).onclick = () => change(id);
$("decks").onclick = load;
$("edit").onclick = () => {
  if (place !== "table") return swap("table");
  if (mode === "position") {
    editor(study, position, async (next) => {
      await run({ position: next });
      swap("table");
    });
    return swap("editor");
  }
  const { hand, dealer } = hands[mode];
  picker(mode, dealer ? [...hand, dealer] : [...hand], (h) => {
    swap("table");
    run({ hand: h });
  });
  swap("picker");
};
$("pick-cancel").onclick = () => swap("table");
for (const b of document.querySelectorAll("[data-cancel]")) b.onclick = () => swap("table");
$("study").onkeydown = (event) => {
  if (event.key !== "Escape" || !mode) return;
  if (place !== "table") swap("table");
  else if (mode === "position") cancel();
};
$("reset").onclick = deal;
$("shuffle").onclick = () => {
  $("seed").value = randomSeed();
  run();
};
$("less").onclick = () => {
  $("horizon").stepDown();
  run();
};
$("more").onclick = () => {
  $("horizon").stepUp();
  run();
};
settings.onchange = () => {
  exactMode();
  run();
};
settings.onsubmit = (event) => event.preventDefault();
$("download").onclick = () => {
  const { q, report } = current;
  const blob = new Blob(
    [JSON.stringify({ request: q, report, build: classic(mode) ? undefined : study.pool.build }, null, 2)],
    { type: "application/json" },
  );
  const link = document.createElement("a");
  link.href = URL.createObjectURL(blob);
  link.download = `deckapod-${mode}-${report.seed}.json`;
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 1000);
};
