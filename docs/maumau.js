// The Mau-Mau table. The engine replays a round from its seed and moves, so
// this module keeps nothing else and a round survives a visit to another tab.
import { analysis, estimates } from "./analysis.js";
import { back, face, icon, mini, spoken, waves } from "./art.js";
import { seat } from "./croupier.js";
import { play as sound } from "./sound.js";
import { t } from "./text.js";
import { calm, sea } from "./water.js";

const PAUSE = 950; // Long enough to follow each of the crab's moves.
const SPEECH = 1100; // A little more when it has just said something.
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

// What the crab still held when you went out.
const leftovers = ({ left }) =>
  left?.length
    ? `<div class="mm-held">${left.map((card) => `<span><span class="card" role="img" aria-label="${spoken(card)}">${face(card)}</span></span>`).join("")}</div>`
    : "";

function piles({ start, log, top, suit, stock, owed, legal, winner }, wishing) {
  const played = [start];
  for (const { move } of log) if (move !== "draw" && move !== "pass") played.push(move.slice(0, 2));
  const shown = played.slice(-4);
  const first = played.length - shown.length;
  const pile = shown
    .map((card, i) => {
      const n = first + i;
      const angle = n ? ((n * 47) % 23) - 11 : 0;
      const label =
        card === top && i === shown.length - 1
          ? `role="img" aria-label="${t`On the pile: ${spoken(card)}`}"`
          : 'aria-hidden="true"';
      return `<span class="card" ${label} style="--angle:${angle}deg">${face(card)}</span>`;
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

function hand({ hand, legal, turn }, wishing) {
  const sorted = [...hand].sort((a, b) => order.indexOf(a[1]) - order.indexOf(b[1]));
  return `<div class="mm-hand" style="--cards:${hand.length}">${sorted
    .map((card) => {
      const fits = legal.some((move) => move.startsWith(card));
      const state = turn === "you" ? (fits ? " fits" : " idle") : "";
      const pressed = isJack(card) && fits ? `aria-pressed="${wishing === card}"` : "";
      return `<span><button type="button" class="card${state}" data-card="${card}" ${pressed}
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

// The crab across the table, with cat ears. It speaks when the numbers get
// silly, when somebody is down to one card, and to wish for a suit.
let greeted = false;
function opponent(el) {
  const crab = seat(el, { hat: "cat", cards: 5 });
  let quiet = 0; // Moves since its last remark.
  let fenced = false;
  let missed; // The card you should have played, until you do.
  const say = (occasion, words, force) => {
    if (!force && quiet < 3) return false;
    if (!crab.say(occasion, words, { force: true })) return false;
    quiet = 0;
    return true;
  };
  if (!greeted) {
    crab.feel("happy", "bow");
    say("mauHello", {}, true);
  }
  greeted = true;

  // For what just happened: its face, its claws and maybe its words.
  function take(report) {
    const { log, crab: mine, hand, owed, winner } = report;
    const [{ by, move, drew }, before] = [log.at(-1), log.at(-2)];
    const wish = isJack(move) && suitName(move.at(-1));
    const suit = wish && { suit: wish, Suit: sentence(wish) };
    const eight = move[0] === "8";
    const again = eight && before?.move[0] === "8";
    if (winner === "crab") {
      crab.feel("gloating", "dance", 5000);
      return say("mauWon", { left: hand.length > 1 ? hand.length : undefined, won: tally.crab }, true);
    }
    if (winner) {
      crab.feel("sad", "faint", 5000);
      return say("mauLost", { left: mine > 1 ? mine : undefined, card: spoken(move) }, true);
    }
    if (by === "crab") {
      if (mine === 1 && move !== "draw" && move !== "pass") {
        crab.feel("gloating", "dance");
        return say("mauOne", {}, true) || true;
      }
      if (suit) {
        crab.feel("smug", "play");
        return say("mauWish", suit, true);
      }
      if (move[0] === "7") {
        crab.feel("happy", owed > 2 ? "slam" : "clack");
        return owed > 2 && say("mauTake", { n: owed }, true);
      }
      if (again) {
        crab.feel("gloating", "clack");
        return say("mauSkips");
      }
      if (drew > 1) {
        crab.feel("angry", "hurt");
        return drew > 2 && say("mauPaid", { n: drew }, true);
      }
      if (move === "draw") return crab.feel("suspicious", "shrug", 1300);
      return crab.rig.gesture("play");
    }
    const late = missed && spoken(move) === missed;
    if (late) missed = undefined;
    if (hand.length === 1 && move !== "draw" && move !== "pass") {
      crab.feel("shocked", "jump");
      return say("mauYourOne", { n: mine > 1 ? mine : undefined }, true);
    }
    if (late) {
      crab.feel("suspicious", "roll");
      return say("mauMissed", { card: spoken(move) });
    }
    if (move[0] === "7") {
      crab.feel(owed > 2 ? "shocked" : "worried", owed > 2 ? "cover" : "hurt");
      return owed > 2 && say("mauStacked", { n: owed }, true);
    }
    if (eight) {
      crab.feel("angry", "slam");
      return again && say("mauYouSkip");
    }
    if (suit) {
      crab.feel("suspicious", "roll");
      return say("mauYourWish", suit);
    }
    if (hand.length > 8 && !fenced) {
      fenced = say("mauFence", { n: hand.length });
      return fenced;
    }
    if (drew > 1) crab.feel("gloating", "clack");
    else crab.relax();
    return false;
  }
  let counts = {}; // How many cards each side holds.
  crab.about = () => [
    ["pokeCat", {}],
    ["pokeCards", counts],
  ];
  return {
    el,
    feel: crab.feel,
    remove: crab.remove,
    /** Answers whether it said something. `news` counts the moves since the last look. */
    react(report, news) {
      const { crab: mine, hand, turn, winner } = report;
      crab.wake();
      counts = { mine, n: hand.length };
      crab.rig.hold(winner ? 0 : mine);
      crab.base =
        mine === 1
          ? "gloating"
          : hand.length === 1
            ? "worried"
            : hand.length + 3 < mine
              ? "angry"
              : mine + 3 < hand.length
                ? "smug"
                : "calm";
      sea.tint(winner === "you" ? "victory" : winner || hand.length === 1 || mine === 1 ? "danger" : "sea");
      quiet += news;
      // One move is news. More means that you came back to a round.
      const spoke = news === 1 && take(report);
      if (winner && news === 1) {
        sound(winner === "you" ? "win" : "lose");
        if (winner === "you") sea.confetti();
      }
      if (turn === "you") crab.wait();
      else if (turn) crab.stay("thinking");
      return Boolean(spoke);
    },
    judged(cost, move) {
      if (cost > 0.12 && /^[2-9TJQKA][CDHS]/.test(move)) missed = spoken(move);
    },
    fresh() {
      fenced = false;
      quiet = 0;
      missed = undefined;
      crab.hush();
      crab.feel("happy", "nod", 1200);
    },
  };
}

// Everything on the table moves from where it was: your cards from hand to
// pile, new ones from the stock, and the crab's to and from its claws.
function glide(table, booth, { log }) {
  if (calm.matches) return () => {};
  const box = (el) => el?.getBoundingClientRect();
  const was = new Map([...table.querySelectorAll("[data-card]")].map((el) => [el.dataset.card, box(el)]));
  const stock = box(table.querySelector(".mm-stock .card"));
  const known = Number(table.dataset.log ?? -1);
  table.dataset.log = log.length;
  const last = log.length === known + 1 ? log.at(-1) : undefined;
  return () => {
    const from = stock ?? box(table.querySelector(".mm-stock .card"));
    const fly = (el, a, options) => {
      const b = box(el);
      if (!a || !b.width) return;
      const [x, y] = [a.x + a.width / 2 - b.x - b.width / 2, a.y + a.height / 2 - b.y - b.height / 2];
      if (Math.hypot(x, y) < 2) return;
      el.parentElement.style.zIndex = 5;
      const move = el.animate(
        [
          { translate: `${x}px ${y}px`, scale: a.width / b.width, ...options?.start },
          { translate: "0 0", scale: 1, rotate: "0deg" },
        ],
        { duration: 330, easing: "cubic-bezier(.3,.8,.3,1)", fill: "backwards", ...options },
      );
      move.onfinish = () => {
        el.parentElement.style.zIndex = "";
      };
      return move;
    };
    const claws = booth.querySelector(".rig").getBoundingClientRect();
    const held = {
      x: claws.x + claws.width * 0.4,
      y: claws.y + claws.height * 0.55,
      width: claws.width * 0.2,
      height: 40,
    };
    let news = 0;
    for (const el of table.querySelectorAll(".mm-hand [data-card]")) {
      const old = was.get(el.dataset.card);
      if (old) fly(el, old, { duration: 220 });
      else fly(el, from, { delay: 70 * news++, start: { rotate: "-14deg" } });
    }
    if (!last) return;
    if (last.move !== "draw" && last.move !== "pass") {
      const top = table.querySelector(".mm-pile .card:last-child");
      const old = last.by === "you" ? was.get(last.move.slice(0, 2)) : held;
      const landing = fly(top, old, { start: { rotate: last.by === "you" ? "-8deg" : "24deg" } });
      landing?.finished.then(
        () => {
          const at = box(top);
          const [x, y] = [at.x + at.width / 2, at.y + at.height / 2];
          sound("card", last.move[0] === "7" ? 5 : 1);
          if (last.move[0] === "7") sea.hit(x, y, 1);
          if (isJack(last.move)) sea.glitter(x, y);
        },
        () => {},
      );
    } else if (last.by === "crab" && last.drew) {
      // Its new cards leave the stock face down.
      for (let i = 0; i < last.drew; i++) {
        const card = document.createElement("span");
        card.className = "card mm-gift";
        card.innerHTML = back;
        table.querySelector(".mm-stock").append(card);
        const at = box(card);
        card.animate(
          [
            { translate: "0 0", scale: 1 },
            {
              translate: `${held.x + held.width / 2 - at.x - at.width / 2}px ${held.y - at.y - at.height / 2}px`,
              scale: 0.4,
              rotate: "20deg",
            },
          ],
          { duration: 420, delay: i * 110, easing: "ease-in", fill: "both" },
        ).onfinish = () => card.remove();
      }
      sound("card");
    }
  };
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
    <div class="workbench"><div class="play"><div class="booth"></div><div class="felt mm-table"></div>
    <p class="note house-rules">${rules.join(" ")} <a href="#about/playing">${t`All the details`}</a></p></div><section aria-label="${t`Analysis`}"></section></div>`;
  const table = root.querySelector(".mm-table");
  const problem = root.querySelector(".error");
  const crab = opponent(root.querySelector(".booth"));
  let timer;
  let adrift = false; // The focus was here, but the crab's turn left it nowhere to go.
  let turn = 0; // Replies to an older request are dropped.
  let shown = 0; // How much of the round the analysis lists already.
  let best; // The move to point out, while the analysis shows it.
  const panel = analysis(root.querySelector("section"), {
    flow: true,
    peeked: () => crab.feel("suspicious", "roll"),
    judged: ({ cost, best: { move } }) => crab.judged(cost, move.move),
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
    const settle = wishing === undefined ? glide(table, crab.el, report) : () => {};
    table.innerHTML = `${waves()}${leftovers(report)}${piles(report, wishing)}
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
    settle();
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
      const news = report.log.length - shown;
      draw(report);
      const spoke = crab.react(report, news);
      analyse(report);
      if (report.reply) timer = setTimeout(play, PAUSE + (spoke ? SPEECH : 0), report.reply);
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
    crab.fresh();
    problem.hidden = true;
    advance();
  }
  root.querySelector(".heading [data-next]").onclick = next;
  advance();
  return {
    unmount() {
      clearTimeout(timer);
      crab.remove();
      sea.tint("sea");
      turn++;
    },
  };
}
