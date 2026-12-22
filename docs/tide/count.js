// What a hand is worth, counted out one card and one shell at a time. The
// engine says what happened, with running totals. This shows it, faster the
// more there is to show.
import { play as sound } from "../sound.js";
import { number, t } from "../text.js";
import { calm, sea } from "../water.js";

const decimals = { maximumFractionDigits: 1 };
/** Large scores in a form that fits their box. */
export const big = (n) =>
  n >= 1e7 ? number(n, { notation: "compact", maximumFractionDigits: 2 }) : number(n, decimals);

const middle = (el) => {
  const { x, y, width, height } = el.getBoundingClientRect();
  return [x + width / 2, y + height / 2];
};
const signs = {
  points: (n) => `+${big(n)}`,
  mult: (n) => `+${big(n)}`,
  times: (n) => `×${number(n, { maximumFractionDigits: 2 })}`,
  pearls: (n) => `+${n}`,
  again: () => t`Again!`,
  grow: () => t`It grows`,
};

/**
 * `at` finds things on the table: `card(id)`, `shell(place)`, and by name
 * `points`, `mult`, `sum`, `total`, `gauge` and `pearls`. `rise(score)` lifts
 * the sand. `rushed` answers whether somebody is impatient, and `gone` whether
 * the table has been left.
 */
export function counter({ at, rise, rushed, gone }) {
  const wait = (ms) =>
    new Promise((resolve) => setTimeout(resolve, rushed() || document.hidden ? ms / 6 : ms));

  function bump(el, tilt = 5) {
    if (!el || calm.matches) return;
    el.animate(
      [
        { transform: "none" },
        { transform: `scale(1.16) rotate(${Math.random() < 0.5 ? -tilt : tilt}deg)`, offset: 0.3 },
        { transform: "none" },
      ],
      { duration: 260, easing: "ease-out", composite: "add" },
    );
  }
  function pop(el, text, kind) {
    if (!el || calm.matches) return;
    const [x, y] = middle(el);
    const chip = document.createElement("span");
    chip.className = `ht-pop ${kind}`;
    chip.textContent = text;
    chip.style.left = `${x}px`;
    chip.style.top = `${y - el.offsetHeight / 2}px`;
    document.body.append(chip);
    chip.animate(
      [
        { opacity: 0, transform: "translate(-50%, -20%) scale(.5)" },
        { opacity: 1, transform: "translate(-50%, -100%) scale(1.15)", offset: 0.2 },
        { opacity: 1, transform: "translate(-50%, -110%) scale(1)", offset: 0.7 },
        { opacity: 0, transform: "translate(-50%, -170%) scale(.9)" },
      ],
      { duration: 820, easing: "ease-out" },
    ).onfinish = () => chip.remove();
  }
  const show = ({ points, mult }) => {
    at.points.textContent = big(points);
    at.mult.textContent = big(mult);
  };

  // The sum closes up into one number, which then falls on the sand.
  async function add({ total, score }, before, target) {
    const force = Math.min(1.6, total / target);
    at.total.textContent = big(total);
    at.sum.classList.add("closed");
    sound("splash", force);
    if (!calm.matches) {
      at.total.animate(
        [{ transform: "scale(.4)" }, { transform: `scale(${1.1 + force * 0.35})` }, { transform: "none" }],
        { duration: 380, easing: "ease-out" },
      );
      const [x, y] = middle(at.total);
      if (force > 0.5) sea.sparks(x, y, force);
      await wait(520);
      if (gone()) return;
      const [gx, gy] = middle(at.gauge);
      await sea.throw({ x, y }, { x: gx, y: gy }, ["#f3cf8e", "#ffe7b5", "#d9a45c"], rushed() ? 80 : 300);
      if (gone()) return;
      sea.hit(gx, gy, 0.4 + force);
    } else await wait(900);
    rise(score, before);
    await wait(420);
  }

  /** Show what a hand did. `before` is the score it started from. */
  return async function count(events, { before, target }) {
    const gains = events.filter((e) => e.what === "gain").length;
    // About four seconds for the longest chain, and never a rush for a short one.
    const pace = Math.max(60, Math.min(330, 3900 / Math.max(1, gains)));
    let n = 0;
    for (const e of events) {
      if (gone()) return;
      if (e.what === "hand") {
        show(e);
        await wait(calm.matches ? 0 : 430);
      } else if (e.what === "gain") {
        if (["points", "mult", "times"].includes(e.act)) show(e);
        if (calm.matches) continue;
        const [card, shell] = [at.card(e.on), at.shell(e.shell)];
        bump(card);
        bump(shell, 8);
        pop(shell ?? card, signs[e.act](e.n), e.act);
        bump(e.act === "points" ? at.points : e.act === "pearls" ? at.pearls : at.mult, 2);
        sound("count", n++, e.act);
        // Things get going, but the last ones may be savored.
        await wait(n > gains - 2 ? Math.max(pace, 190) : pace * (n < 4 ? 1.15 : 1));
      } else if (e.what === "stale") {
        at.sum.classList.add("stale");
        pop(at.sum, t`Seen it before`, "bad");
        await wait(500);
      } else if (e.what === "score") {
        await add(e, before, target);
      } else if (e.what === "shatter") {
        const card = at.card(e.card);
        if (!card || calm.matches) continue;
        sea.shatter(...middle(card), ["#7fe0c0", "#d9fff2", "#4fb89a"]);
        sound("hit", 5);
        card.style.visibility = "hidden";
        await wait(300);
      } else if (e.what === "toll") {
        pop(at.pearls, `−${e.pearls}`, "bad");
      } else if (e.what === "stolen") {
        for (const id of e.cards) {
          const card = at.card(id);
          if (!card || calm.matches) continue;
          card.animate([{}, { translate: "30vw -90vh", rotate: "60deg" }], {
            duration: 700,
            easing: "ease-in",
            fill: "forwards",
          });
          await wait(120);
        }
        await wait(420);
      }
    }
  };
}
