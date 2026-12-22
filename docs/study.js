// The comparison screen: a table, its settings and a live ranking beside it.
import { games, picker, renderDeal, renderHand } from "./classic.js";
import { editor, library, renderLab } from "./lab.js";
import { results } from "./results.js";
import { $, ask, message } from "./ui.js";

const settings = $("settings");
const classic = (id) => Object.hasOwn(games, id);
const randomSeed = () => Math.floor(Math.random() * 1e8);
let mode, study, position, current, picked, all, drawn;
let latest = 0;
let labMode = "selfplay";
const hands = Object.fromEntries(
  Object.entries(games).map(([id, { hand, dealer }]) => [id, { hand, dealer }]),
);
const horizons = { position: 5, selfplay: 20 };

// Editors take the table's place on the page and hand it back when done.
let place;
function swap(id) {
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
  all = false;
  if (!$("seed").validity.valid) $("seed").value = 1967;
  const lab = !classic(id);
  const self = id === "selfplay";
  if (lab) labMode = id;
  place = undefined;
  swap("table");
  $("hand-actions").hidden = false;
  for (const b of $("custom-modes").children) b.ariaPressed = String(b.id === id);
  $("title").textContent = lab ? "Hearthstone" : games[id].title;
  $("import").hidden = $("custom-modes").hidden = $("rounds").hidden = $("opponent-label").hidden = !lab;
  $("style-label").hidden = id !== "position";
  $("seat-label").hidden = !self;
  $("matchup-label").hidden = !self || study.info.opponents === 1;
  $("horizon-label").textContent = self ? "Max rounds" : "Reply rounds";
  $("horizon").min = self ? 1 : 0;
  $("horizon").max = self ? 100 : 30;
  $("horizon").value = horizons[id] ?? 5;
  $("practice-label").hidden = lab;
  $("exact-label").hidden = $("crib-rule").hidden = id !== "cribbage";
  $("dealer-rule").hidden = id !== "blackjack";
  $("rule").textContent = lab
    ? self
      ? "Each strategy faces the same opposing deck, seat and opening draw in every trial."
      : "Start from a visible position. Each reply round adds an opponent turn and your next turn."
    : games[id].rule;
  $("edit").textContent = !lab ? "Set hand" : self ? "Edit decks" : "Edit position";
  $("reset").textContent = !lab ? "Deal again" : "Reset position";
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
  return { ...(input.position || position), ...lab, style: $("style").value };
}

function show() {
  if (!current) return;
  const { report } = current;
  const covered = classic(mode) && $("practice").checked && !picked;
  $("covered").hidden = !covered;
  $("ranking").hidden = covered;
  results(current, study?.cards, all, picked);
  if (!classic(mode)) {
    drawn = undefined;
    return renderLab(study, current.q, report);
  }
  const row = report.rows.find((row) => row.line === picked);
  if (row) {
    drawn = undefined;
    return renderDeal(report, row, { undo: () => choose(), next: deal });
  }
  // New settings leave a half-chosen discard alone.
  const { hand, dealer, own, hitSoft17 } = report;
  const same = JSON.stringify([mode, hand, dealer, own, hitSoft17]);
  if (same !== drawn) renderHand(report, choose);
  drawn = same;
}
// Play a line on the table, or take the last one back.
function choose(line) {
  if (!current) return;
  picked = line;
  show();
  $("table")
    .querySelector(line ? ".verdict" : "button")
    .focus();
}
async function deal() {
  swap("table");
  $("seed").value = randomSeed();
  const again = picked;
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
    $("meta").textContent = "Simulating…";
  }, 200);
  try {
    const q = request(input);
    const out = await ask("run", { q });
    if (turn !== latest) return;
    const { report } = out;
    if (classic(mode)) {
      hands[mode] = { hand: report.hand, dealer: report.dealer };
      Object.assign(q, hands[mode]);
    } else {
      if (input.position) position = input.position;
      horizons[mode] = q.horizon;
    }
    if (input.hand) picked = undefined;
    current = { ...out, q };
    $("download").disabled = false;
    show();
  } catch (e) {
    if (turn !== latest) return;
    if (input.position && place === "editor") throw e;
    message("error", e.message);
    $("table").textContent = "Adjust the settings to run this again.";
    $("meta").textContent = "No results";
    $("rows").replaceChildren();
    $("download").disabled = true;
    drawn = current = undefined;
  } finally {
    clearTimeout(slow);
    if (turn === latest) $("workbench").ariaBusy = "false";
  }
}

function change(id) {
  if (id === mode) return;
  configure(id);
  run();
}
function load(edit) {
  swap("library");
  for (const b of document.querySelectorAll("#library [data-cancel]")) b.hidden = !study;
  library((next) => {
    study = next;
    position = next.position;
    const lists = study.lists.opponents;
    const heroes = [...new Set(lists.map((d) => d.hero))].sort();
    $("vs").replaceChildren(...heroes.map((hero) => new Option(hero, hero)));
    $("matchup").replaceChildren(new Option(`All ${lists.length} lists`));
    for (const hero of heroes) {
      const byClass = lists.filter((d) => d.hero === hero);
      const group = document.createElement("optgroup");
      group.label = hero;
      const families = [...new Set(byClass.map((d) => d.name))].sort();
      if (families.length > 1) {
        const opt = new Option(`All ${hero} decks`);
        opt.dataset.hero = hero;
        group.append(opt);
      }
      for (const family of families) {
        const opt = new Option(family);
        opt.dataset.hero = hero;
        opt.dataset.family = family;
        group.append(opt);
      }
      $("matchup").append(group);
    }
    configure("selfplay");
    run();
  }, edit);
}
export function openStudy(id) {
  if (classic(id)) return change(id);
  if (study) return change(labMode);
  // Nothing to compare until there are cards.
  latest++;
  mode = undefined;
  $("title").textContent = "Hearthstone";
  $("rule").textContent = "An experimental model of stats, keywords and selected effects.";
  $("hand-actions").hidden = true;
  message("error");
  load(false);
}
for (const id of ["position", "selfplay"]) $(id).onclick = () => change(id);
$("import").onclick = () => load(false);
$("edit").onclick = () => {
  if (place !== "table") return swap("table");
  if (mode === "selfplay") return load(true);
  if (mode === "position") {
    editor(position, async (next) => {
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
  if (event.key === "Escape" && mode && place !== "table") swap("table");
};
$("reset").onclick = () => {
  if (mode !== "position") return deal();
  swap("table");
  run({ position: study.position });
};
$("toggle-rows").onclick = () => {
  all = !all;
  show();
};
$("practice").onchange = show;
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
    [JSON.stringify({ request: q, report, build: classic(mode) ? undefined : study.info.build }, null, 2)],
    { type: "application/json" },
  );
  const link = document.createElement("a");
  link.href = URL.createObjectURL(blob);
  link.download = `deckapod-${mode}-${report.seed}.json`;
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 1000);
};
