// Getting cards and decks in: drop a card file once, then build two decks by
// name or paste a deck code.
import { hasCode, readDeck } from "./deckcode.js";
import {
  cardSearch,
  classes,
  className,
  coverDot,
  createPool,
  describe,
  forget,
  heroName,
  keep,
  recall,
} from "./pool.js";
import { t } from "./text.js";
import { $, ask, escapeHtml, message } from "./ui.js";

let pool;
let lists;
let done;
const drafts = {};

const sampleLists = () => ({
  us: { hero: "Hunter", cards: pool.sample("Hunter") },
  opponents: [{ name: "Warrior", hero: "Warrior", cards: pool.sample("Warrior") }],
});

async function read(file, saved) {
  const build = Number(file.name?.match(/(?:^|[._-])(\d{4,10})(?:[._-]|$)/)?.[1]) || undefined;
  pool = createPool(await ask("stage", { file, build }));
  pool.file = file.name;
  if (saved) return;
  await keep("cards", { name: file.name, file: new Blob([file]) });
}

async function start(next) {
  const { info } = await ask("activate", { lists: next });
  lists = next;
  keep("decks", lists);
  return { info, lists, pool };
}

/** Bring back the file and decks of the last visit, if this browser kept them. */
export async function restore() {
  const saved = await recall("cards");
  if (!saved) return;
  try {
    await read(new File([saved.file], saved.name), true);
    const decks = await recall("decks");
    return await start(decks || sampleLists());
  } catch {
    pool = undefined;
  }
}

async function load(file) {
  if (!file) return;
  message("file-error");
  $("drop").classList.add("busy");
  $("filename").textContent = t`Reading ${file.name}…`;
  try {
    await read(file);
    lists = undefined;
    const sample = sampleLists();
    const ready = [sample.us, ...sample.opponents].every((deck) => deck.cards.length >= 8);
    if (ready) done(await start(sample));
    else decks(sample);
  } catch (e) {
    message("file-error", e.message);
  } finally {
    $("drop").classList.remove("busy");
    $("filename").textContent = t`Drop your card file here, or choose it`;
    $("file").value = "";
  }
}
$("file").onchange = () => load($("file").files[0]);
$("drop").ondragover = (event) => {
  event.preventDefault();
  $("drop").classList.add("over");
};
$("drop").ondragleave = () => $("drop").classList.remove("over");
$("drop").ondrop = (event) => {
  event.preventDefault();
  $("drop").classList.remove("over");
  load(event.dataTransfer.files[0]);
};

function step(id) {
  message("file-error");
  $("file-step").hidden = id !== "file-step";
  $("decks-step").hidden = id !== "decks-step";
  $("setup-title").textContent = id === "file-step" ? t`Bring your own cards` : t`Choose the decks`;
}

// One deck: a class, a search field that also takes a deck code, and the list.
function builder(side, title, deck) {
  const el = document.createElement("section");
  el.className = "deck-builder";
  el.innerHTML = `<div class="spread"><h3>${title}</h3>
    <select aria-label="${t`${title}: class`}">${classes.map((c) => `<option value="${c}">${heroName(c)}</option>`).join("")}</select></div>
    <p class="note" role="status"></p><ul class="deck-list"></ul>
    <div class="actions"><button type="button" class="link" data-act="sample">${t`Use a sample deck`}</button>
    <button type="button" class="link" data-act="clear">${t`Clear`}</button></div>`;
  const [note, list] = [el.querySelector(".note"), el.querySelector("ul")];
  const hero = el.querySelector("select");
  hero.value = deck.hero;
  const draft = { hero: deck.hero, name: deck.name, cards: [...deck.cards] };
  drafts[side] = draft;
  const draw = (said) => {
    const copies = new Map();
    for (const id of draft.cards) copies.set(id, (copies.get(id) || 0) + 1);
    const cards = [...copies].map(([id, n]) => [pool.get(id), n]);
    cards.sort(([a], [b]) => a.cost - b.cost || a.name.localeCompare(b.name));
    const none = cards.filter(([card]) => card.cover === "none").reduce((sum, [, n]) => sum + n, 0);
    note.textContent = [
      t`${draft.cards.length} cards`,
      none ? t`${none} with text the simulator ignores` : draft.cards.length ? t`all of them play` : "",
      said,
    ]
      .filter(Boolean)
      .join(" · ");
    list.innerHTML = cards
      .map(
        ([card, n]) => `<li title="${escapeHtml(describe(card))}"><span class="cost">${card.cost}</span>
        <span class="name">${escapeHtml(card.name)}</span>${coverDot(card)}
        <button type="button" class="icon" data-less="${card.id}" aria-label="${escapeHtml(t`One ${card.name} fewer`)}">−</button>
        <b>${n}</b>
        <button type="button" class="icon" data-more="${card.id}" aria-label="${escapeHtml(t`One more ${card.name}`)}">+</button></li>`,
      )
      .join("");
  };
  const paste = (text) => {
    if (!hasCode(text) && !/\n\s*\S/.test(text)) return false;
    try {
      const found = readDeck(text, pool);
      if (!found.cards.length) throw Error(t`None of the cards in that list are in your card file.`);
      draft.cards = found.cards;
      draft.name = found.title;
      const named = className(found.hero) || likelyClass(found.cards);
      if (named) draft.hero = hero.value = named;
      const lost = found.missing.length;
      const names = /^#/.test(found.missing[0]) ? "" : `: ${found.missing.join(", ")}`;
      const missed = lost ? `, ${t`${lost} not in your card file`}${names}` : "";
      draw(t`${found.title || t`Deck`} pasted` + missed);
      message("file-error");
    } catch (e) {
      message("file-error", e.message);
    }
    return true;
  };
  note.after(
    cardSearch(pool, {
      label: t`${title}: add a card`,
      placeholder: t`Add a card by name, or paste a deck code`,
      options: () => ({ hero: draft.hero }),
      pick: (card) => {
        draft.cards.push(card.id);
        draw(t`${card.name} added`);
      },
      paste,
    }),
  );
  hero.onchange = () => {
    draft.hero = hero.value;
    draft.name = undefined;
  };
  el.onclick = (event) => {
    const { less, more, act } = event.target.closest("button")?.dataset || {};
    if (less) draft.cards.splice(draft.cards.indexOf(less), 1);
    else if (more) draft.cards.push(more);
    else if (act === "clear") draft.cards = [];
    else if (act === "sample") draft.cards = pool.sample(draft.hero);
    else return;
    draw();
    const again = less || more;
    if (again) el.querySelector(`[data-${less ? "less" : "more"}="${again}"]`)?.focus();
  };
  draw();
  return el;
}

const likelyClass = (cards) => {
  const votes = {};
  for (const id of cards) {
    const own = pool.get(id).classes;
    if (own?.length === 1 && own[0] !== "NEUTRAL") votes[own[0]] = (votes[own[0]] || 0) + 1;
  }
  return className(Object.keys(votes).sort((a, b) => votes[b] - votes[a])[0]);
};

function decks(from = lists) {
  step("decks-step");
  const few = from.us.cards.length ? "" : t`Your file has too few simple cards for a sample.`;
  $("status").textContent = `${t`${pool.count} cards from ${pool.file || t`your file`}.`} ${few}`;
  $("lists").replaceChildren(
    builder("us", t`Your deck`, from.us),
    builder("them", t`Opponent’s deck`, from.opponents[0]),
  );
  const others = from.opponents.length - 1;
  $("more-lists").textContent =
    others > 1
      ? t`Your deck file also has ${others} more opponents. They stay in the pool.`
      : t`Your deck file also has one more opponent, who stays in the pool.`;
  $("more-lists").hidden = !others;
}

async function use(next, button) {
  message("file-error");
  if (button) button.disabled = true;
  try {
    done(await start(next));
  } catch (e) {
    message("file-error", e.message);
  } finally {
    if (button) button.disabled = false;
  }
}
$("decks-step").onsubmit = (event) => {
  event.preventDefault();
  const { us, them } = drafts;
  for (const [deck, short] of [
    [us, t`Your deck needs at least eight cards.`],
    [them, t`The opponent’s deck needs at least eight cards.`],
  ]) {
    if (deck.cards.length < 8) return message("file-error", short);
  }
  const kept = lists || { opponents: [] };
  const opponent = { name: them.name || them.hero, hero: them.hero, cards: them.cards };
  use(
    {
      ...kept,
      us: { hero: us.hero, cards: us.cards },
      opponents: [opponent, ...kept.opponents.slice(1)],
    },
    event.submitter,
  );
};
$("list-file").onchange = async () => {
  const [file] = $("list-file").files;
  $("list-file").value = "";
  if (!file) return;
  try {
    const next = JSON.parse(await file.text());
    if (!next?.us?.cards || !next.opponents?.length) throw Error(t`This file has no decks in it.`);
    await use(next);
  } catch (e) {
    message("file-error", e.message);
  }
};
$("change-file").onclick = () => step("file-step");
$("forget").onclick = async () => {
  await forget();
  location.reload();
};

/** Show the file step, or the decks when there are cards. */
export function library(onStudy) {
  done = onStudy;
  if (pool) decks(lists || sampleLists());
  else step("file-step");
}
