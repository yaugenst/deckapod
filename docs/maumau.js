// The Mau-Mau table. The engine replays a round from its seed and moves, so
// this module keeps nothing else and a round survives a visit to another tab.
import { analysis, estimates } from "./analysis.js";
import { back, face, icon, mini, crab as portrait, spoken, waves } from "./art.js";
import { t } from "./text.js";
import { escapeHtml } from "./ui.js";

const PAUSE = 950; // Long enough to follow each of the crab's moves.
const EFFORT = 2000; // Rounds played out for each move in the analysis.
const suits = { C: ["♣", t`clubs`], D: ["♦", t`diamonds`], S: ["♠", t`spades`], H: ["♥", t`hearts`] };
const ranks = {
  7: t`a seven`,
  8: t`an eight`,
  9: t`a nine`,
  T: t`a ten`,
  J: t`a jack`,
  Q: t`a queen`,
  K: t`a king`,
  A: t`an ace`,
};
const order = Object.keys(suits).join("");
const isJack = (card) => card[0] === "J";
const suitName = (s) => suits[s][1];
const sentence = (text) => text[0].toUpperCase() + text.slice(1);
const cards = (n) => (n === 1 ? t`one card` : t`${n} cards`);

const tally = { you: 0, crab: 0 };
let round = deal("you");

function deal(first) {
  return { seed: Math.floor(Math.random() * 2 ** 32), first, moves: [], counted: false };
}

// Name a move for the analysis.
function named(move, drew) {
  if (move === "pass") return t`Keep the drawn card`;
  if (move === "draw") return drew > 1 ? t`Draw ${drew}` : t`Draw`;
  const wish = move.split(":")[1];
  return wish ? t`${mini(move)}, wants ${suitName(wish)}` : mini(move);
}

// What the crab says about its own last move.
function remark({ log, crab, owed, turn, winner }) {
  const last = log.findLast((event) => event.by === "crab");
  if (!last) return "";
  const { move, drew } = last;
  if (crab === 0) return t`Mau-Mau!`;
  if (winner) return t`Well played.`;
  if (move === "pass") return t`I’ll keep that.`;
  if (move === "draw") return drew ? t`I’ll take ${cards(drew)}.` : t`Nothing left to draw.`;
  const words = [];
  if (crab === 1) words.push(t`Mau!`);
  if (isJack(move)) words.push(t`${sentence(suitName(move.at(-1)))}, please.`);
  if (move[0] === "7" && owed) words.push(t`Take ${owed}.`);
  if (move[0] === "8" && turn) words.push(t`You sit this one out.`);
  return words.join(" ");
}

// What you can do now.
function prompt(report) {
  const { turn, winner, legal, owed, top, suit, log, hand } = report;
  if (winner) return winner === "you" ? t`Mau-Mau! You’re out first.` : t`The crab is out first.`;
  if (turn === "crab") return t`The crab is thinking.`;
  const last = log.at(-1);
  if (legal.includes("pass")) return t`You drew the ${spoken(last.cards[0])}. Play it or keep it.`;
  const plays = legal.filter((move) => move !== "draw");
  if (owed)
    return plays.length
      ? t`Answer with a seven, or draw ${owed}.`
      : t`No seven to answer with. Draw ${owed}.`;
  const follow = isJack(top) ? suitName(suit) : t`${suitName(suit)} or ${ranks[top[0]]}`;
  if (!plays.length) return t`Nothing fits ${follow}. Draw a card.`;
  if (hand.length === 1) return t`Mau! One card left, and it fits.`;
  return t`Your turn. Follow ${follow}.`;
}

function seat(report) {
  const { crab, winner, left } = report;
  const says = remark(report);
  const held = left?.length
    ? left.map((card) => `<span class="card" role="img" aria-label="${spoken(card)}">${face(card)}</span>`)
    : Array(crab).fill(`<span class="card" aria-hidden="true">${back}</span>`);
  return `<div class="mm-crab">
    <img class="crab" src="${portrait}" width="96" height="65" alt="">
    <div class="mm-says">${says && `<p>${escapeHtml(says)}</p>`}
      <span class="table-title"><span>${winner && !crab ? t`Out` : cards(crab)}</span></span></div>
    <div class="mm-held${left?.length ? " shown" : ""}">${held.map((card) => `<span>${card}</span>`).join("")}</div></div>`;
}

function piles({ start, log, top, suit, stock, owed, legal, winner }, wishing) {
  const played = [{ card: start }];
  for (const { by, move } of log)
    if (move !== "draw" && move !== "pass") played.push({ by, card: move.slice(0, 2) });
  const shown = played.slice(-4);
  const first = played.length - shown.length;
  const pile = shown
    .map(({ by, card }, i) => {
      const n = first + i;
      const angle = n ? ((n * 47) % 23) - 11 : 0;
      const fresh = i === shown.length - 1 && by && log.at(-1).move.startsWith(card) ? ` from-${by}` : "";
      const label =
        card === top && i === shown.length - 1
          ? `role="img" aria-label="${t`On the pile: ${spoken(card)}`}"`
          : 'aria-hidden="true"';
      return `<span class="card${fresh}" ${label} style="--angle:${angle}deg">${face(card)}</span>`;
    })
    .join("");
  const draw = legal.includes("draw");
  const wish = isJack(top) && !wishing;
  return `<div class="mm-piles">
    <div class="mm-stock"><button type="button" class="card" data-move="draw" ${draw ? "" : "disabled"}
      aria-label="${t`Draw ${cards(owed || 1)}`}">${back}</button>
      <small>${owed && !winner ? t`Draw ${owed}` : t`${stock} left`}</small></div>
    <div class="mm-pile">${pile}</div>
    <div class="mm-wish">${wish ? `<span class="${"HD".includes(suit) ? "red" : "black"}" aria-hidden="true">${suits[suit][0]}︎</span><small>${t`${sentence(suitName(suit))} wanted`}</small>` : ""}</div></div>`;
}

function hand({ hand, legal, log, turn }, wishing) {
  const mine = log.findLast((event) => event.by === "you");
  const sorted = [...hand].sort((a, b) => order.indexOf(a[1]) - order.indexOf(b[1]));
  return `<div class="mm-hand" style="--cards:${hand.length}">${sorted
    .map((card) => {
      const fits = legal.some((move) => move.startsWith(card));
      const state = turn === "you" ? (fits ? " fits" : " idle") : "";
      const fresh = mine?.cards.includes(card) ? " fresh" : "";
      const pressed = isJack(card) && fits ? `aria-pressed="${wishing === card}"` : "";
      return `<span><button type="button" class="card${state}${fresh}" data-card="${card}" ${pressed}
        aria-label="${t`Play ${spoken(card)}`}" ${fits ? "" : "disabled"}>${face(card)}</button></span>`;
    })
    .join("")}</div>`;
}

function controls({ winner, legal }, wishing) {
  if (winner)
    return `<button type="button" class="primary" data-next>${t`Next round`}${icon("arrow")}</button>`;
  if (wishing)
    return `<span class="mm-suits">${Object.entries(suits)
      .map(
        ([s, [symbol, name]]) =>
          `<button type="button" class="${"HD".includes(s) ? "red" : "black"}" data-move="${wishing}:${s}" aria-label="${sentence(name)}">${symbol}︎</button>`,
      )
      .join("")}</span>`;
  if (legal.includes("pass"))
    return `<button type="button" class="on-felt" data-move="pass">${t`Keep it`}</button>`;
  return "";
}

const rules = [
  t`Get rid of your cards first. Match the suit or the rank on the pile, or draw.`,
  t`A 7 makes the other player draw two unless they answer with a 7, and then it adds up.`,
  t`An 8 skips them. A Jack goes on anything but a Jack, and you pick the suit.`,
];

export function mount(root, { ask }) {
  root.className = "maumau";
  root.innerHTML = `<div class="heading">
      <div><h1 tabindex="-1">${t`Mau-Mau`}</h1><p class="note mm-score"></p></div>
      <button type="button" class="btn" data-next>${t`Deal again`}</button></div>
    <p class="error" role="alert" hidden></p>
    <div class="workbench"><div class="play"><div class="felt mm-table"></div>
    <p class="note mm-rules">${rules.join(" ")} <a href="#about/playing">${t`All the details`}</a></p></div><section aria-label="${t`Analysis`}"></section></div>`;
  const table = root.querySelector(".mm-table");
  const problem = root.querySelector(".error");
  let timer;
  let adrift = false; // The focus was here, but the crab's turn left it nowhere to go.
  let turn = 0; // Replies to an older request are dropped.
  let shown = 0; // How much of the round the analysis lists already.
  let best; // The move to point out, while the analysis shows it.
  const panel = analysis(root.querySelector("section"), {
    flow: true,
    shown(ranking) {
      best = ranking?.rows[0].id;
      point();
    },
  });
  function point() {
    for (const el of table.querySelectorAll(".best")) el.classList.remove("best");
    if (!best) return;
    const [card, wish] = best.split(":");
    for (const at of [
      `[data-card="${card}"]`,
      `[data-move="${best}"]`,
      wish && `[data-move="${card}:${wish}"]`,
    ])
      if (at) table.querySelector(at)?.classList.add("best");
  }

  // List what happened since the last look, and put your next decision up.
  function analyse({ log, turn: actor, winner, legal, owed }) {
    const { seed, first, moves } = round;
    const decide = (n, drew) =>
      panel.decide({
        title: t`Move ${n + 1}`,
        acts: { play: { label: t`Play this`, before: true, run: play } },
        async rank() {
          const q = { game: "maumau", seed, first, moves: moves.slice(0, n), rank: EFFORT };
          const { report } = await ask("run", { q });
          return estimates(
            report.rows.map((move) => ({ ...move, id: move.move })),
            { label: ({ move }) => named(move, report.owed || drew) },
          );
        },
      });
    for (; shown < log.length; shown++) {
      const { by, move, drew } = log[shown];
      if (by === "crab") {
        panel.note(t`The crab: ${named(move, drew)}`);
        continue;
      }
      // After a visit to another tab the panel starts empty.
      if (!panel.deciding) decide(shown);
      panel.played(move, named(move, drew));
    }
    if (winner) panel.finish();
    else if (actor === "you" && legal.length) decide(moves.length, owed);
  }

  function draw(report, wishing) {
    const at = document.activeElement;
    const typing = table.contains(at) || (adrift && at === document.body);
    root.querySelector(".mm-score").innerHTML =
      t`Rounds won: you <b>${tally.you}</b>, crab <b>${tally.crab}</b>`;
    // Choosing a suit redraws the same position, so nothing should move again.
    table.classList.toggle("still", wishing !== undefined);
    table.innerHTML = `${waves()}${seat(report)}${piles(report, wishing)}
      <div class="mm-prompt${report.winner ? " over" : ""}"><p role="status">${wishing ? t`Which suit do you want?` : prompt(report)}</p>
      ${controls(report, wishing)}</div>${hand(report, wishing)}`;
    for (const button of table.querySelectorAll("[data-move]"))
      button.onclick = () => play(button.dataset.move);
    for (const button of table.querySelectorAll("[data-card]"))
      button.onclick = () => {
        const { card } = button.dataset;
        const moves = report.legal.filter((move) => move.startsWith(card));
        if (moves.length === 1) play(moves[0]);
        else draw(report, wishing === card ? "" : card);
      };
    for (const button of table.querySelectorAll("[data-next]")) button.onclick = next;
    table.ariaBusy = "false";
    point();
    // Redrawing drops the focus, so hand it to the next thing to do.
    if (!typing) return;
    const target = [".mm-suits button", ".mm-prompt button", ".fits", ".mm-stock button:enabled"]
      .map((selector) => table.querySelector(selector))
      .find(Boolean);
    target?.focus();
    adrift = !target;
  }
  function play(move) {
    if (table.ariaBusy === "true") return;
    round.moves.push(move);
    advance();
  }
  async function advance() {
    clearTimeout(timer);
    table.ariaBusy = "true";
    const id = ++turn;
    const { seed, first, moves } = round;
    try {
      const { report } = await ask("run", { q: { game: "maumau", seed, first, moves } });
      if (id !== turn) return;
      if (report.winner && !round.counted) {
        round.counted = true;
        tally[report.winner]++;
      }
      draw(report);
      analyse(report);
      if (report.reply) timer = setTimeout(play, PAUSE, report.reply);
    } catch (e) {
      if (id !== turn) return;
      problem.textContent = e.message;
      problem.hidden = false;
    }
  }
  function next() {
    round = deal(round.first === "you" ? "crab" : "you");
    shown = 0;
    panel.clear();
    problem.hidden = true;
    advance();
  }
  root.querySelector(".heading [data-next]").onclick = next;
  advance();
  return {
    unmount() {
      clearTimeout(timer);
      turn++;
    },
  };
}
