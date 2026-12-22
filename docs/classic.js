import { back, face, icon, mini, spoken, waves } from "./art.js";
import { standing } from "./results.js";
import { t, translate } from "./text.js";
import { $, escapeHtml, signed } from "./ui.js";

const playingCard = (card, fresh) =>
  `<span class="card${fresh ? " fresh" : ""}" role="img" aria-label="${spoken(card)}">${face(card)}</span>`;
const title = (text, badge = "") =>
  `<div class="table-title">${text}${badge ? `<span>${escapeHtml(badge)}</span>` : ""}</div>`;
const handSize = { draw: 5, blackjack: 3, cribbage: 6 };

export const games = {
  draw: {
    title: t`Five-card draw`,
    description: t`Throw up to three cards, draw again and show down against the crab.`,
    cards: ["9S", "TD", "JH", "QS", "QC"],
    raised: [2],
    hand: ["9S", "TD", "JH", "QS", "QC"],
    rule: t`One draw, one showdown, no betting. You draw first. The crab keeps pairs and chases straights and flushes.`,
  },
  blackjack: {
    title: t`Blackjack`,
    description: t`Stand, take one card or keep hitting against a single-deck dealer.`,
    cards: ["AH", "KS"],
    hand: ["9C", "7H"],
    dealer: "TS",
    rule: t`Single deck, one hidden dealer card, no peek. A natural beats an ordinary 21.`,
  },
  cribbage: {
    title: t`Cribbage`,
    description: t`Send two of your six cards to the crib, yours or theirs.`,
    cards: ["5C", "5D", "6H", "7S", "8D", "JC"],
    raised: [4, 5],
    hand: ["5C", "5D", "6H", "7S", "8D", "JC"],
    rule: t`Your hand plus or minus the crib and heels. The other player discards two random cards. No pegging.`,
  },
};

// The hand before you act. `play` receives the chosen line.
export function renderHand(report, play) {
  const { mode, hand } = report;
  const table = $("table");
  if (mode === "blackjack") {
    const choices = { stand: t`Stand`, hit: t`Hit once`, hit17: t`Hit to ${17}`, hit19: t`Hit to ${19}` };
    table.innerHTML =
      waves() +
      `<div class="blackjack">
      <div>${title(t`Your hand`, report.total === 21 ? t`Natural` : String(report.total))}
        <div class="dealt">${hand.map((card) => playingCard(card)).join("")}</div></div>
      <div>${title(t`Dealer`, report.hitSoft17 ? t`Hits soft 17` : t`Stands on 17`)}
        <div class="dealt">${playingCard(report.dealer)}<span class="card">${back}</span></div></div>
      </div>
      <div class="decisions">${Object.entries(choices)
        .filter(([id]) => report.rows.some((r) => r.line === id))
        .map(([id, name]) => `<button type="button" data-plan="${id}" class="on-felt">${name}</button>`)
        .join("")}</div>`;
    for (const b of table.querySelectorAll("button")) b.onclick = () => play(b.dataset.plan);
    return;
  }
  const crib = mode === "cribbage";
  const max = crib ? 2 : 3;
  const description = crib ? (report.own ? t`Your crib` : t`Their crib`) : translate(report.category);
  table.innerHTML =
    waves() +
    `<div class="spread">
    ${title(t`Your hand`, description)}
    <div class="hidden-cards" aria-hidden="true">${back.repeat(crib ? 6 : 5)}</div>
    </div>
    <div class="dealt" style="--cards:${hand.length}">${hand
      .map((card, i) => {
        const d = i - (hand.length - 1) / 2;
        return `<button type="button" aria-label="${t`Discard ${spoken(card)}`}" aria-pressed="false" class="card" style="--angle:${d * 2.7}deg;--drop:${d * d * 2.5}px">
        ${face(card)}<span class="tick">${icon("check")}</span></button>`;
      })
      .join("")}</div>
    <div class="spread decision">
      <span>${crib ? t`Choose two cards for the crib.` : t`Pick up to three cards to throw away.`}</span>
      <button type="button" id="take" class="on-felt"></button>
    </div>`;
  const cards = [...table.querySelectorAll(".card")];
  const drops = () => hand.filter((_, i) => cards[i].ariaPressed === "true");
  function update() {
    const n = drops().length;
    for (const c of cards) c.disabled = n === max && c.ariaPressed !== "true";
    $("take").disabled = crib && n < 2;
    const action = crib ? t`Send to crib (${n}/2)` : n ? t`Draw ${n}` : t`Stand pat`;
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

// The same table after you act: the first simulated deal, played to the end.
export function renderDeal(report, row, { undo, next }) {
  const { mode, hand, exact, trials } = report;
  const { piles, result } = row.deal;
  const owner = {
    you: mode === "cribbage" ? t`You keep` : t`You`,
    them: mode === "blackjack" ? t`Dealer` : t`The crab`,
    starter: t`Starter`,
    crib: report.own ? t`Your crib` : t`Their crib`,
  };
  const pile = ({ name, cards, note }) => `<div class="hand" style="--cards:${Math.max(cards.length, 2)}">
    ${title(owner[name], signed(translate(note)))}
    <div class="dealt">${cards.map((c) => playingCard(c, name === "you" && !hand.includes(c))).join("")}${
      // The dealer never turns the hole card over once you bust.
      name === "them" && cards.length === 1 ? `<span class="card">${back}</span>` : ""
    }</div></div>`;
  $("table").innerHTML =
    waves() +
    `<div class="showdown ${mode}">${piles.map(pile).join("")}</div>
    <div class="verdict" tabindex="-1">
      <div><small>${exact ? t`One of ${trials} deals` : t`The first of ${trials} deals`}</small>
        <strong>${signed(escapeHtml(translate(result)))}</strong>
        <p>${standing(report, row)}</p></div>
      <div class="actions">
        <button type="button" class="link" id="undo">${t`Try another move`}</button>
        <button type="button" class="primary" id="next">${t`Next hand`}</button>
      </div>
    </div>`;
  $("undo").onclick = undo;
  $("next").onclick = next;
}

export function picker(game, chosen, submit) {
  const need = handSize[game];
  const deck = [..."SHDC"].flatMap((s) => [..."A23456789TJQK"].map((r) => r + s));
  $("deck").innerHTML = deck
    .map((c) => `<button type="button" aria-label="${spoken(c)}">${mini(c)}</button>`)
    .join("");
  const buttons = [...$("deck").children];
  function update() {
    $("selection").innerHTML = Array.from(
      { length: need },
      (_, i) =>
        (game === "blackjack" && i === 2 ? `<small>${t`Dealer`}</small>` : "") +
        (chosen[i]
          ? `<button type="button" aria-label="${t`Remove ${spoken(chosen[i])}`}" data-id="${chosen[i]}">${mini(chosen[i])}</button>`
          : "<span></span>"),
    ).join("");
    for (const b of $("selection").querySelectorAll("button")) b.onclick = () => toggle(b.dataset.id);
    buttons.forEach((b, i) => {
      const selected = chosen.includes(deck[i]);
      b.ariaPressed = String(selected);
      b.disabled = !selected && chosen.length === need;
    });
    const left = need - chosen.length;
    $("pick-help").textContent = !left
      ? t`Take a card out to change it.`
      : game === "blackjack" && left === 1
        ? t`Choose the dealer’s card.`
        : t`Choose ${left} more.`;
    $("apply-hand").disabled = left > 0;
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
  $("apply-hand").onclick = () =>
    submit(game === "blackjack" ? { hand: chosen.slice(0, 2), dealer: chosen[2] } : { hand: chosen });
  update();
}
