import { icon, waves } from "./art.js";
import { $, ask, count, escapeHtml, message } from "./ui.js";

const classes = [
  "Death Knight",
  "Demon Hunter",
  "Druid",
  "Hunter",
  "Mage",
  "Paladin",
  "Priest",
  "Rogue",
  "Shaman",
  "Warlock",
  "Warrior",
];
for (const id of ["us", "them"]) $(id).replaceChildren(...classes.map((c) => new Option(c, c)));

let file;
function select(f) {
  file = f;
  $("filename").textContent = f?.name || "Choose a JSON file or drop it here";
  $("build").value = f?.name.match(/(?:^|[._-])(\d+)(?:[._-]|$)/)?.[1] || "";
  message("file-error");
}
$("file").onchange = () => select($("file").files[0]);
$("drop").ondragover = (event) => {
  event.preventDefault();
  $("drop").classList.add("over");
};
$("drop").ondragleave = () => $("drop").classList.remove("over");
$("drop").ondrop = (event) => {
  event.preventDefault();
  $("drop").classList.remove("over");
  select(event.dataTransfer.files[0]);
};
function step(decks) {
  message("file-error");
  $("file-step").hidden = decks;
  $("decks-step").hidden = !decks;
}
$("back").onclick = () => step(false);
$("advanced").onchange = () => {
  $("lists").hidden = $("list-help").hidden = $("advanced").checked;
  $("list-file-label").hidden = !$("advanced").checked;
};

$("file-step").onsubmit = async (event) => {
  event.preventDefault();
  if (!file) return message("file-error", "Choose a card database first.");
  $("inspect").disabled = true;
  $("inspect").textContent = "Reading…";
  try {
    const data = await ask("stage", { file, build: Number($("build").value) });
    $("status").textContent = `Build ${data.build} · ${count(data.count)} collectible cards · Local file`;
    $("us").value = "Hunter";
    $("them").value = "Warrior";
    $("our-list").value = data.us;
    $("their-list").value = data.them;
    $("advanced").checked = false;
    $("advanced").onchange();
    $("list-file").value = "";
    step(true);
  } catch (e) {
    message("file-error", e.message);
  } finally {
    $("inspect").disabled = false;
    $("inspect").textContent = "Read file";
  }
};

export function library(onStudy, edit = false) {
  step(edit);
  message("file-error");
  $("library").showModal();
  $("decks-step").onsubmit = async (event) => {
    event.preventDefault();
    const button = $("decks-step").querySelector("button[type=submit]");
    button.disabled = true;
    try {
      let spec;
      if ($("advanced").checked) {
        const bundle = $("list-file").files[0];
        if (!bundle) throw Error("Choose a JSON file containing your decks and profiles.");
        spec = { lists: JSON.parse(await bundle.text()) };
      } else {
        spec = {
          us: { hero: $("us").value, text: $("our-list").value },
          them: { hero: $("them").value, text: $("their-list").value },
        };
      }
      const study = await ask("activate", spec);
      study.cards = new Map(study.cards.map((c) => [c.id, c]));
      $("library").close();
      onStudy(study);
    } catch (e) {
      message("file-error", e.message);
    } finally {
      button.disabled = false;
    }
  };
}

export function editor(pos, submit) {
  const { self, life, turn, mana, vs, next, n, lines, ...rest } = pos;
  $("vs").value = vs;
  $("foe-hand").value = n;
  $("foe-next").value = next;
  $("hp").value = self;
  $("foe-hp").value = life;
  $("turn").value = turn;
  $("mana").value = mana;
  $("lines").value = (lines || []).join("\n");
  $("rest").value = JSON.stringify(rest, null, 2);
  message("edit-error");
  $("editor").showModal();
  $("edit-form").onsubmit = async (event) => {
    event.preventDefault();
    const button = $("edit-form").querySelector("button[type=submit]");
    button.disabled = true;
    try {
      const lines = $("lines")
        .value.split("\n")
        .map((x) => x.trim())
        .filter(Boolean);
      const fields = JSON.parse($("rest").value);
      if (
        !fields ||
        typeof fields !== "object" ||
        Array.isArray(fields) ||
        "game" in fields ||
        "selfplay" in fields
      )
        throw Error("Provide the remaining position fields as a JSON object.");
      const next = {
        ...fields,
        self: +$("hp").value,
        life: +$("foe-hp").value,
        vs: $("vs").value,
        n: +$("foe-hand").value,
        next: +$("foe-next").value,
        turn: +$("turn").value,
        mana: +$("mana").value,
        lines: lines.length ? lines : undefined,
      };
      await submit(next);
      $("editor").close();
    } catch (e) {
      message("edit-error", e.message);
    } finally {
      button.disabled = false;
    }
  };
}

export function renderLab(study, q, report) {
  const { lists, cards, info } = study;
  const name = (key) => escapeHtml(cards.get(key)?.name || (key === "_token" ? "Unit" : key));
  const title = `<div class="spread">
    <div class="table-title">${q.selfplay ? "Matchup" : `Turn ${q.turn}`}<span>Build ${info.build}</span></div>
    <span class="available">${q.selfplay ? `${count(info.cards)} cards in pool` : `${icon("mana")} ${q.mana} mana`}</span>
  </div>`;
  function pile(deck, label) {
    const buckets = Array(8).fill(0);
    for (const id of deck.cards) buckets[Math.min(cards.get(id).cost, 7)]++;
    return `<div class="pile">
      <small>${label}</small><strong>${escapeHtml(deck.hero)}</strong><span>${deck.cards.length} cards</span>
      <div class="curve" aria-label="Cards by mana cost">${buckets
        .map(
          (n, i) => `<div title="${n} cards at ${i}${i === 7 ? "+" : ""} mana">
        <b style="height:${(n * 58) / Math.max(...buckets)}px"></b>${i}${i === 7 ? "+" : ""}</div>`,
        )
        .join("")}</div>
    </div>`;
  }
  if (q.selfplay) {
    const opponents = lists.opponents.filter(
      (d) => (!q.vs || d.hero === q.vs) && (!q.family || d.name === q.family),
    );
    const other =
      report.opponents === 1
        ? pile(opponents[0], escapeHtml(q.family || "Opponent"))
        : `<div class="pile"><small>Opponent pool</small><strong>${report.opponents} lists</strong>
        <span>One per trial</span><p>${q.family ? escapeHtml(q.family) : [...new Set(opponents.map((c) => escapeHtml(c.hero)))].join(" · ")}</p></div>`;
    $("table").innerHTML =
      waves() +
      title +
      `<div class="matchup">${pile(lists.us, "You")}<i>vs</i>${other}</div>
      <div class="lab-foot">Compare Balanced, Control and Pressure from the opening draw.</div>`;
    return;
  }
  const lane = (p, hero) => `<div class="lane">
    <div><b>${escapeHtml(hero)}</b><span>${icon("health")} ${p.hp}${p.armor ? ` + ${p.armor}` : ""}</span>
      <small>${p.side === "them" ? q.n + Number(q.coin || 0) + (q.generatedWeapons || 0) : p.hand} in hand</small></div>
    <div class="units">${
      p.board
        .map(
          (u, i) => `<div class="unit" title="${escapeHtml(u.tags.join(", "))}">
      <small>#${i + 1} ${name(u.card)}</small><b>${u.attack} / ${u.hp}</b>${u.tags.length ? `<small>${escapeHtml(u.tags.join(", ").toLowerCase().replaceAll("_", " "))}</small>` : ""}</div>`,
        )
        .join("") || "Empty board"
    }</div>
  </div>`;
  const hand = report.held
    .map((c, i) => {
      const [resource, cost] = Object.entries(c.cost)[0];
      const stats =
        c.type === "MINION" || c.type === "WEAPON" ? `${c.attack} / ${c.health}` : c.type.toLowerCase();
      return `<div class="held ${c.playable ? "" : "unavailable"}" title="${escapeHtml([c.card, ...c.tags].join(" · "))}">
      <span>#${i + 1} · ${cost} ${resource}</span><b>${name(c.card)}</b>
      <small>${stats}${c.playable ? "" : " · Unavailable"}</small></div>`;
    })
    .join("");
  $("table").innerHTML =
    waves() +
    title +
    `<div class="board">${lane(report.before[1], q.vs)}${lane(report.before[0], info.hero)}</div>
    <div class="held-cards">${hand || "Empty hand"}</div>`;
}
