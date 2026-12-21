import { face, icon, mini, spoken, waves } from "./art.js";
import { $ } from "./ui.js";

const back = '<span class="back" aria-hidden="true"><i>♦</i></span>';
const playingCard = (card) =>
  `<span class="card" role="img" aria-label="${spoken(card)}">${face(card)}</span>`;
const handSize = { draw: 5, blackjack: 3, cribbage: 6 };

export const games = {
  draw: {
    title: "Five-card draw",
    note: "One draw · Two players",
    suit: "♠",
    description: "Poker · Choose up to three discards",
    hand: ["9S", "TD", "JH", "QS", "QC"],
    rule: "One showdown, no betting. You draw first. The crab keeps pairs and chases straights and flushes.",
  },
  blackjack: {
    title: "Blackjack",
    note: "Single deck · No peek",
    suit: "♥",
    description: "Hit or stand against the dealer",
    hand: ["9C", "7H"],
    dealer: "TS",
    rule: "One hidden dealer card. Compare standing with three hit policies. A natural beats an ordinary 21.",
  },
  cribbage: {
    title: "Cribbage",
    note: "Six cards · Discard decision",
    suit: "♣",
    description: "Find the best pair to put in the crib",
    hand: ["5C", "5D", "6H", "7S", "8D", "JC"],
    rule: "Your hand plus or minus the crib and heels. The other player discards two random cards. No pegging.",
  },
};

export function renderHand(report, play) {
  const { mode, hand } = report;
  const table = $("table");
  const title = (text, badge = "") =>
    `<div class="table-title">${text}${badge ? `<span>${badge}</span>` : ""}</div>`;
  if (mode === "blackjack") {
    const choices = { stand: "Stand", hit: "Hit once", hit17: "Hit to 17", hit19: "Hit to 19" };
    table.innerHTML =
      waves() +
      `<div class="blackjack">
      <div>${title("Your hand", report.total === 21 ? "Natural" : report.total)}
        <div class="dealt">${hand.map(playingCard).join("")}</div></div>
      <div>${title("Dealer", report.hitSoft17 ? "Hits soft 17" : "Stands on 17")}
        <div class="dealt">${playingCard(report.dealer)}<span class="card">${back}</span></div></div>
      </div>
      <div class="decisions">${Object.entries(choices)
        .filter(([id]) => report.rows.some((r) => r.line === id))
        .map(([id, name]) => `<button data-plan="${id}" class="on-felt">${name}</button>`)
        .join("")}</div>`;
    for (const b of table.querySelectorAll("button")) b.onclick = () => play(b.dataset.plan);
    return;
  }
  const crib = mode === "cribbage";
  const max = crib ? 2 : 3;
  const description = crib ? (report.own ? "Your crib" : "Opponent’s crib") : report.category;
  table.innerHTML =
    waves() +
    `<div class="spread">
    ${title("Your hand", description)}
    <div class="hidden-cards" aria-label="${crib ? 6 : 5} hidden cards">${back.repeat(crib ? 6 : 5)}</div>
    </div>
    <div class="dealt" style="--cards:${hand.length}">${hand
      .map((card, i) => {
        const d = i - (hand.length - 1) / 2;
        return `<button aria-label="Discard ${spoken(card)}" aria-pressed="false" class="card" style="--angle:${d * 2.7}deg;--drop:${d * d * 2.5}px">
        ${face(card)}<span class="tick">${icon("check")}</span></button>`;
      })
      .join("")}</div>
    <div class="spread decision">
      <span>${crib ? "Choose two cards for the crib." : "Select up to three cards to discard."}</span>
      <button id="take" class="on-felt"></button>
    </div>`;
  const cards = [...table.querySelectorAll(".card")];
  const drops = () => hand.filter((_, i) => cards[i].ariaPressed === "true");
  function update() {
    const n = drops().length;
    for (const c of cards) c.disabled = n === max && c.ariaPressed !== "true";
    $("take").disabled = crib && n < 2;
    const action = crib ? `Send to crib (${n}/2)` : n ? `Draw ${n}` : "Stand pat";
    $("take").innerHTML = action + icon("arrow");
  }
  for (const button of cards)
    button.onclick = () => {
      button.ariaPressed = button.ariaPressed === "true" ? "false" : "true";
      update();
    };
  $("take").onclick = () => play(drops().length ? `discard ${drops().join(" ")}` : "stand");
  update();
}

export function picker(game, chosen, submit) {
  const need = handSize[game];
  $("pick-help").textContent =
    game === "blackjack"
      ? "Pick your two cards, then the dealer’s upcard. Select a card again to remove it."
      : `Choose ${need} cards. Select a card again to remove it.`;
  const deck = [..."SHDC"].flatMap((s) => [..."A23456789TJQK"].map((r) => r + s));
  $("deck").innerHTML = deck.map((c) => `<button aria-label="${spoken(c)}">${mini(c)}</button>`).join("");
  const buttons = [...$("deck").children];
  function update() {
    $("selection").innerHTML = Array.from(
      { length: need },
      (_, i) =>
        (game === "blackjack" && i === 2 ? "<small>Dealer</small>" : "") +
        (chosen[i]
          ? `<button aria-label="Remove ${spoken(chosen[i])}" data-id="${chosen[i]}">${mini(chosen[i])}</button>`
          : "<span></span>"),
    ).join("");
    for (const b of $("selection").querySelectorAll("button")) b.onclick = () => toggle(b.dataset.id);
    buttons.forEach((b, i) => {
      const selected = chosen.includes(deck[i]);
      b.ariaPressed = String(selected);
      b.disabled = !selected && chosen.length === need;
    });
    $("apply-hand").disabled = chosen.length !== need;
  }
  function toggle(card) {
    if (chosen.includes(card)) chosen.splice(chosen.indexOf(card), 1);
    else chosen.push(card);
    update();
  }
  buttons.forEach((b, i) => {
    b.onclick = () => toggle(deck[i]);
  });
  $("clear").onclick = () => {
    chosen = [];
    update();
  };
  $("apply-hand").onclick = () => {
    $("picker").close();
    submit(game === "blackjack" ? { hand: chosen.slice(0, 2), dealer: chosen[2] } : { hand: chosen });
  };
  update();
  $("picker").showModal();
}
