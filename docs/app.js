import { waves } from "./art.js";
import { chooseGame } from "./catalog.js";
import { games, picker, renderHand } from "./classic.js";
import { editor, library, renderLab } from "./lab.js";
import { detail, results } from "./results.js";
import { $, ask, count, label, message } from "./ui.js";

const settings = $("settings");
const classic = (id) => Object.hasOwn(games, id);
const gameId = () => (classic(mode) ? mode : "hearthstone");
const randomSeed = () => Math.floor(Math.random() * 1e8);
let mode, study, position, current, picked, all;
let labMode = "selfplay";
const hands = Object.fromEntries(
  Object.entries(games).map(([id, { hand, dealer }]) => [id, { hand, dealer }]),
);
const horizons = { position: 5, selfplay: 20 };

function configure(id) {
  mode = id;
  if (!$("seed").validity.valid) $("seed").value = 1967;
  const lab = !classic(id);
  const self = id === "selfplay";
  if (lab) labMode = id;
  document.title = `${lab ? "Hearthstone" : games[id].title} · Deckapod`;
  $("starter").hidden = true;
  $("hand-actions").hidden = $("workbench").hidden = false;
  $("import").hidden = !lab;
  for (const b of $("custom-modes").children) b.ariaPressed = String(b.id === id);
  $("title").textContent = lab ? "Hearthstone" : games[id].title;
  $("eyebrow").textContent = lab ? `Local database · ${count(study.info.cards)} cards` : games[id].note;
  $("custom-modes").hidden = $("rounds").hidden = $("policies").hidden = !lab;
  $("style-label").hidden = self;
  $("seat-label").hidden = !self;
  $("matchup-label").hidden = !self || study.info.opponents === 1;
  $("horizon-label").textContent = self ? "Max rounds" : "Reply rounds";
  $("horizon").min = self ? 1 : 0;
  $("horizon").max = self ? 100 : 30;
  $("horizon").value = horizons[id] ?? 5;
  $("practice-label").hidden = lab;
  $("exact-label").hidden = $("crib-rule").hidden = id !== "cribbage";
  $("dealer-rule").hidden = id !== "blackjack";
  $("draw-rule").hidden = id !== "draw";
  $("rule").textContent = lab
    ? self
      ? "Each strategy faces the same opposing deck, seat and opening draw per trial."
      : "Start from a visible position. Each reply round adds an opponent turn and your next turn."
    : games[id].rule;
  label("edit", "pencil", !lab ? "Set hand" : self ? "Edit decks" : "Edit position");
  label(
    "reset",
    !lab ? "cards" : self ? "shuffle" : "reset",
    !lab ? "Deal again" : self ? "New seed" : "Reset position",
  );
  all = id === "draw" && $("scope").value === "all";
  exactMode();
}
function exactMode() {
  const exact = mode === "cribbage" && $("exact").checked;
  $("trials").closest("fieldset").hidden = $("seed-label").hidden = exact;
  $("seed").disabled = exact;
  $("crib-rule").style.gridColumn = exact ? "1 / -1" : "";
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
  $("results").hidden = classic(mode) && $("practice").checked && !picked;
  results(current, study?.cards, all, picked);
}
async function play(line) {
  if (!current) await run();
  if (!current) return;
  picked = line;
  show();
  const report = current.report;
  detail(
    report,
    report.rows.find((row) => row.line === line),
    study?.cards,
    true,
  );
}

function busy(active) {
  for (const el of [
    settings,
    $("table"),
    $("results"),
    $("games"),
    document.querySelector(".heading"),
    $("import"),
  ])
    el.inert = active;
  $("run").disabled = active;
  label("run", "play", active ? "Simulating…" : "Run simulation");
  $("table").ariaBusy = String(active);
}

async function run(input = {}) {
  if (!settings.reportValidity()) return;
  busy(true);
  message("error");
  try {
    const q = request(input);
    const out = await ask("run", { q });
    const report = out.report;
    if (classic(mode)) {
      hands[mode] = { hand: report.hand, dealer: report.dealer };
      Object.assign(q, hands[mode]);
      renderHand(report, play);
    } else {
      if (input.position) position = input.position;
      horizons[mode] = q.horizon;
      renderLab(study, q, report);
    }
    picked = null;
    current = { ...out, q };
    $("download").disabled = false;
    show();
  } catch (e) {
    if (input.position && $("editor").open) throw e;
    message("error", e.message);
    $("results").hidden = true;
    if (current?.report.mode !== mode) $("table").textContent = "Adjust the settings and run again.";
    current = null;
  } finally {
    busy(false);
  }
}

function change(id) {
  if (id === mode) return;
  configure(id);
  run();
}
function load(edit = false) {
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
function openGame(id) {
  if (!classic(id) && id !== "hearthstone") id = "draw";
  history.replaceState(null, "", `#${id}`);
  if (classic(id)) return change(id);
  if (study) return change(labMode);
  mode = "hearthstone";
  document.title = "Hearthstone · Deckapod";
  $("title").textContent = "Hearthstone";
  $("eyebrow").textContent = "Offline simulation · Experimental";
  $("starter").hidden = false;
  $("workbench").hidden = $("results").hidden = $("hand-actions").hidden = true;
  $("memory").textContent = "";
  message("error");
}
$("starter").querySelector(".felt").insertAdjacentHTML("afterbegin", waves());
$("games").onclick = () => chooseGame(gameId(), study?.info.build, openGame);
for (const id of ["position", "selfplay"]) $(id).onclick = () => change(id);
$("start").onclick = () => load();
$("import").onclick = () => load();
$("help").onclick = $("method").onclick = () => $("about").showModal();

$("edit").onclick = () => {
  if (!settings.reportValidity()) return;
  if (mode === "position") return editor(position, (next) => run({ position: next }));
  if (mode === "selfplay") return load(true);
  const { hand, dealer } = hands[mode];
  picker(mode, dealer ? [...hand, dealer] : [...hand], (h) => run({ hand: h }));
};
$("reset").onclick = () => {
  if (mode === "position") return run({ position: study.position });
  $("seed").value = randomSeed();
  run({ hand: {} });
};
$("toggle-rows").onclick = () => {
  all = !all;
  if (mode === "draw") $("scope").value = all ? "all" : "best";
  show();
};
$("scope").onchange = () => {
  all = $("scope").value === "all";
  show();
};
$("practice").onchange = () => {
  picked = null;
  show();
};
$("shuffle").onclick = () => {
  $("seed").value = randomSeed();
  run();
};
$("less").onclick = () => {
  $("horizon").stepDown();
  settingsChanged();
};
$("more").onclick = () => {
  $("horizon").stepUp();
  settingsChanged();
};
$("exact").onchange = () => {
  exactMode();
  run();
};
$("own").onchange = $("soft").onchange = () => run();
function settingsChanged() {
  current = null;
  message("error");
  $("results").hidden = true;
  $("memory").textContent = "";
  label("run", "play", "Update results");
}
settings.oninput = (event) => {
  if (!["practice", "scope"].includes(event.target.id)) settingsChanged();
};
settings.onsubmit = (event) => {
  event.preventDefault();
  run();
};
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
openGame(location.hash.slice(1));
