// What the tables of all duels against the crab have in common: how a side and
// its cards are drawn, how a match is kept, and how it is set up and ends.
import { critter } from "../crab.js";
import { play } from "../sound.js";
import { t } from "../text.js";
import { escapeHtml } from "../ui.js";
import { sea } from "../water.js";

/** Your seat. The crab has the other one. */
export const YOU = 0;

export const levels = [
  {
    name: t`Relaxed`,
    note: t`Plays on instinct. A good way to learn the cards.`,
    iterations: 40,
    nerve: 1.5, // How much its feelings may cost it.
    mood: "sleepy",
  },
  { name: t`Sharp`, note: t`Looks a few turns ahead.`, iterations: 1500, nerve: 1, mood: "smug" },
  {
    name: t`Ruthless`,
    note: t`Thinks as long as it can. Expect to lose some.`,
    iterations: 20000,
    nerve: 0.4,
    mood: "angry",
  },
];
/** How long the moves of one decision are compared. */
export const effort = { iterations: 1000, within: 800 };
/** Smaller gaps than this are within the noise of the estimate. */
export const noise = 0.04;

// ── Keeping a match ───────────────────────────────────────────
/**
 * A place for one match. Only choices are stored, and the engine replays them.
 * A match from another set of cards, as `set` describes it, does not come back.
 */
export function keep(store, set) {
  let print;
  const fingerprint = () => {
    if (print !== undefined) return print;
    print = 7;
    for (const c of JSON.stringify(set())) print = (Math.imul(print, 31) + c.charCodeAt(0)) | 0;
    return print;
  };
  // Private windows can refuse storage. The match still works.
  const attempt = (f) => {
    try {
      return f();
    } catch {
      return undefined;
    }
  };
  return {
    put: (match) =>
      attempt(() => localStorage.setItem(store, JSON.stringify({ ...match, set: fingerprint() }))),
    empty: () => attempt(() => localStorage.removeItem(store)),
    get: () =>
      attempt(() => {
        const old = JSON.parse(localStorage.getItem(store));
        return old?.set === fingerprint() ? old : undefined;
      }),
  };
}

// ── Setting up ────────────────────────────────────────────────
export const surprise = { name: t`Surprise me`, blurb: t`The crab picks in secret.` };
/** A deck to choose. Its `art` is markup, and its name and blurb are translated. */
export const deckTile = (group, { crew, art, name, blurb, past }, value, checked) =>
  `<label class="deck crew-${crew}"${past ? " hidden" : ""}>
      <input type="radio" name="${group}" value="${value}"${checked ? " checked" : ""}>
      <span class="deck-art">${art}</span><b>${escapeHtml(name)}</b><small>${escapeHtml(blurb)}</small></label>`;
/** A crab to choose, in its mood or its style. */
export const posing = (group, { name, note, mood = "smug", key = "" }, value, checked) =>
  `<label class="deck level"><input type="radio" name="${group}" value="${value}"${checked ? " checked" : ""}><span class="level-crab" data-mood="${mood}" data-style="${key}"></span><b>${name}</b><small>${note}</small></label>`;
/** Draw the crab of the setup page and the ones that pose for a choice. */
export const posers = (root) => [
  critter(root.querySelector(".lounge-crab"), { cards: 3 }),
  ...[...root.querySelectorAll(".level-crab")].map((el) => {
    const crab = critter(el, { cards: 0, mood: el.dataset.mood });
    crab.temper(el.dataset.style);
    return crab;
  }),
];
export const tally = (you, crab) =>
  you + crab
    ? `<p class="record">${t`You ${you}, the crab ${crab}`}<small>${t`The crab disputes this.`}</small></p>`
    : "";

// ── The table ─────────────────────────────────────────────────
// Reuse what is already on the table, so that nothing flickers or loses the
// pointer. Each item has a key and its markup.
export function lay(row, items) {
  const old = new Map([...row.children].map((el) => [el.dataset.key, el]));
  items.forEach(({ key, html }, i) => {
    let el = old.get(key);
    old.delete(key);
    if (!el) {
      el = document.createElement("span");
      el.className = "seat";
      el.dataset.key = key;
    }
    fill(el, html);
    if (row.children[i] !== el) row.insertBefore(el, row.children[i] ?? null);
  });
  for (const el of old.values()) el.remove();
}
export function fill(el, html) {
  if (el.drawn === html) return;
  el.innerHTML = html;
  el.drawn = html;
}
/** The stagehand changes the table by hand, so everything is drawn again after it. */
export function forget(scene) {
  for (const el of scene.querySelectorAll(".seat, [data-life]")) el.drawn = undefined;
}
/** Spread the hand. The cards know their place by number. */
export function fan(grip) {
  const cards = [...grip.querySelectorAll("[data-hand]")];
  cards.forEach((el, i) => {
    el.dataset.hand = i;
    el.parentElement.style.setProperty("--o", i - (cards.length - 1) / 2);
  });
  grip.style.setProperty("--n", cards.length);
}

export const heart = (health, frozen) =>
  `<span class="heart${frozen ? " frozen" : ""}"><svg viewBox="0 0 64 60" aria-hidden="true"><path d="M32 56 8 33C-4 20 4 4 18 4c7 0 12 4 14 9 2-5 7-9 14-9 14 0 22 16 10 29Z"/></svg><b>${Math.max(0, health)}</b></span>`;
export const pile = (n) =>
  `<span class="stack" style="--deep:${Math.min(8, Math.ceil(n / 3))}">${n ? "<i></i>" : ""}</span><small>${t`${n} left`}</small>`;

export const arrow =
  '<svg class="arrow" aria-hidden="true"><path class="shaft"/><path class="head" d="M0-15 26 0 0 15 6 0Z"/></svg>';
/** Bend an arrow from one point of the screen to another. */
export function bend(svg, scene, from, to) {
  const box = scene.getBoundingClientRect();
  const [x, y, tx, ty] = [from.x - box.x, from.y - box.y, to.x - box.x, to.y - box.y];
  const [mx, my] = [(x + tx) / 2, Math.min(y, ty) - 40];
  svg.querySelector(".shaft").setAttribute("d", `M${x} ${y}Q${mx} ${my} ${tx} ${ty}`);
  const angle = (Math.atan2(ty - my, tx - mx) * 180) / Math.PI;
  svg
    .querySelector(".head")
    .setAttribute("transform", `translate(${tx} ${ty}) rotate(${angle}) translate(-18 0)`);
}
/** Show `box` next to what it explains, and above it if that lies in the hand. */
export function beside(box, el, scene, inHand) {
  box.hidden = false;
  const [a, b] = [el.getBoundingClientRect(), scene.getBoundingClientRect()];
  const [w, h] = [box.offsetWidth, box.offsetHeight];
  const gap = inHand ? 54 : 14;
  const right = a.right - b.x + gap;
  box.style.left = `${right + w < b.width ? right : Math.max(0, a.x - b.x - w - gap)}px`;
  box.style.top = `${Math.max(0, Math.min(b.height - h - 4, a.y - b.y + a.height / 2 - h / (inHand ? 1 : 2)))}px`;
}

// ── The end ───────────────────────────────────────────────────
/** "you", "crab" or nothing. */
export const winnerOf = (outcome) => (outcome === "draw" ? "" : outcome.won === 0 ? "you" : "crab");
/** `gone` are the names of the crab's dead. */
export function finale(outcome, gone, change) {
  const winner = winnerOf(outcome);
  const head = winner === "you" ? t`You win!` : winner ? t`The House wins` : t`A draw`;
  const last = gone.slice(-6);
  const rest = gone.length - last.length;
  return `<div class="finale ${winner === "you" ? "won" : "lost"}"><h2>${head}</h2>
        ${gone.length ? `<p class="grave">${t`In loving memory of`} <b>${escapeHtml(last.join(", "))}</b>${rest ? ` ${t`and ${rest} more`}` : ""}</p>` : ""}
        <div class="buttons"><button type="button" class="primary" data-do="again">${t`Rematch`}</button>
        <button type="button" class="btn" data-do="setup">${change}</button></div></div>`;
}
export function celebrate(winner) {
  play(winner === "you" ? "win" : "lose");
  if (winner === "you") {
    sea.tint("victory");
    sea.confetti();
    setTimeout(sea.confetti, 900);
  } else if (winner) {
    sea.tint("danger");
    sea.rain("♦", "#ff4b33");
  }
}
