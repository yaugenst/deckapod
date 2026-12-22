// What the stagehand of the first duel can't show yet: spells that wait on the
// stack, lands, and creatures that attack and block all at once.
import { play } from "../sound.js";
import { t } from "../text.js";
import { sea } from "../water.js";
import { waiting } from "./cards.js";

const YOU = 0;

/** `lib(id)` looks a card up. `tie` draws a line from one thing to another. */
export const more =
  (scene, { lib, rig, tie, cocky }) =>
  (stage) => {
    const { find, spot, middle, wait, move, lift, flash, float, shake, hurt, hue, reveal, mat, steps } =
      stage;
    const stack = scene.querySelector(".rt-stack .rt-pile");
    const plaque = (seat) => scene.querySelector(`[data-life="${seat}"] .rt-field`);
    const shift = (from, to, rest = "") =>
      `translate(calc(-50% + ${to.x - from.x}px), calc(-50% + ${to.y - from.y}px)) ${rest}`;
    const start = "translate(-50%,-50%)";

    // Put a spell or an ability where it waits for an answer.
    function queue(e, ability) {
      const el = document.createElement("span");
      el.className = "seat";
      el.dataset.key = e.item;
      el.innerHTML = waiting({ id: e.item, card: e.card, ability, seat: e.seat }, lib(e.card));
      stack.append(el);
      return el;
    }
    const aim = (e) => {
      for (const id of e.aims) if (id) tie(e.item, id, "rt-aims");
    };
    const untie = (id) => {
      for (const line of scene.querySelectorAll(`.rt-ties [data-from="${id}"]`)) line.remove();
    };
    // Your card leaves the hand for wherever it goes.
    async function throwOut(goal, scale, ms = 340) {
      const el = scene.querySelector(".grip .leaving-hand .dcard");
      if (!el) return;
      const from = middle(el);
      el.style.visibility = "hidden";
      const fly = lift(el.outerHTML.replace("visibility: hidden", ""), from, "yours");
      await move(
        fly,
        [{ transform: start }, { transform: shift(from, goal, `scale(${scale})`) }],
        ms,
        "cubic-bezier(.4,.1,.3,1)",
      );
      fly.remove();
    }

    return {
      async cast(e) {
        const el = queue(e);
        const goal = middle(el);
        el.style.visibility = "hidden";
        if (e.seat === YOU) await throwOut(goal, 1);
        else {
          for (const id of e.aims) find(id)?.classList.add("aim");
          const held = await reveal(e.card, e.seat, 850);
          if (held) {
            const from = middle(held.fly);
            const at = held.fly.style.transform;
            await move(
              held.fly,
              [
                { transform: at },
                { transform: `${at} translate(${goal.x - from.x}px, ${goal.y - from.y}px) scale(.6)` },
              ],
              260,
            );
            held.fly.remove();
          }
        }
        el.style.visibility = "";
        play("card", 2);
        sea.glitter(goal.x, goal.y, hue(e.card), 18);
        aim(e);
        // If you can answer, the match waits here by itself.
        await wait(e.seat !== YOU && e.aims.some(Boolean) ? 420 : 140);
      },
      async trigger(e) {
        const at = spot(e.unit);
        flash(find(e.unit), "stirred");
        const el = queue(e, true);
        const goal = middle(el);
        if (at)
          await move(
            el,
            [
              { transform: `translate(${at.x - goal.x}px, ${at.y - goal.y}px) scale(.3)`, opacity: 0.3 },
              { transform: "none", opacity: 1 },
            ],
            280,
          );
        aim(e);
        await wait(160);
      },
      // What was waiting happens now.
      async resolve(e, next) {
        const el = find(e.item);
        const c = lib(e.card);
        const from = el ? middle(el) : middle(mat);
        untie(e.item);
        stage.cause = { at: from, colors: hue(e.card) };
        if (next?.event === "summon" && next.card === e.card && c.unit) next.landing = c.cost || 1;
        if (el) {
          sea.glitter(from.x, from.y, hue(e.card), 24);
          await move(
            el,
            [
              { transform: "none", filter: "none", opacity: 1 },
              { transform: "scale(1.16)", filter: "brightness(1.5)", opacity: 1, offset: 0.5 },
              { transform: c.unit ? "translateX(90px) scale(.7)" : "scale(1.3)", opacity: 0 },
            ],
            260,
          );
          el.closest(".seat").remove();
        }
      },
      async counter(e) {
        const el = find(e.item);
        if (!el) return;
        const at = middle(el);
        untie(e.item);
        play("hit", 6);
        await move(
          el,
          [
            { transform: "none", filter: "none" },
            { transform: "scale(.9) rotate(-8deg)", filter: "grayscale(1) brightness(1.4)" },
          ],
          200,
        );
        float(e.item, t`Countered`, "bad rt-word");
        sea.shatter(at.x, at.y, [...hue(e.card), "#feead1"]);
        sea.hit(at.x, at.y, 1);
        shake(0.7);
        el.closest(".seat").remove();
        await wait(420);
      },
      // Its target is gone.
      async fizzle(e) {
        const el = find(e.item);
        if (!el) return;
        const at = middle(el);
        untie(e.item);
        float(e.item, t`No target left`, "bad rt-word");
        sea.bubbles(at.x, at.y, 14);
        await move(
          el,
          [
            { transform: "none", opacity: 1 },
            { transform: "translateY(40px) rotate(9deg) scale(.8)", opacity: 0 },
          ],
          420,
        );
        el.closest(".seat").remove();
        await wait(200);
      },
      async paid({ seat, n }) {
        float(`h${seat}`, t`Pays ${n}`, "good rt-word");
        await wait(420);
      },
      async land({ seat, card }) {
        const goal = middle(plaque(seat));
        if (seat === YOU) await throwOut(goal, 0.2, 300);
        else {
          const from = spot("h1");
          const fly = lift(`<span class="rt-tile crew-${lib(card).crew}"></span>`, from);
          await move(
            fly,
            [
              { transform: `${start} scale(1.6) rotate(-40deg)` },
              { transform: shift(from, goal, "scale(1)") },
            ],
            280,
          );
          fly.remove();
        }
        play("card", 1);
        sea.glitter(goal.x, goal.y, hue(card), 14);
        flash(plaque(seat), "stirred");
        await wait(120);
      },
      async summon(e, next) {
        if (lib(e.card).unit) return steps.summon(e, next);
        const goal = middle(scene.querySelector(`.shelf[data-row="${e.seat}"]`));
        sea.glitter(goal.x, goal.y, hue(e.card), 40);
        play("card", 4);
        await wait(240);
      },
      async attack({ units }) {
        play("turn");
        for (const id of units) {
          const el = find(id);
          el?.classList.add("attacking");
          if (el) sea.dust(middle(el).x, middle(el).y + el.offsetHeight / 2, el.offsetWidth);
          await wait(90);
        }
        await wait(360);
      },
      async block({ pairs }) {
        for (const [blocker, attacker] of pairs) {
          flash(find(blocker), "stirred");
          tie(blocker, attacker, "rt-blocks");
          play("card", 3);
          await wait(170);
        }
        await wait(420);
      },
      // Both sides strike at once. Only the attackers have to run for it.
      async damage(e) {
        const el = e.combat && find(e.from);
        if (!el) return steps.damage(e);
        const [p, q] = [spot(e.from), spot(e.to)];
        if (!p || !q) return hurt(e);
        const runs = el.classList.contains("attacking");
        const reach = runs ? 0.8 : 0.16;
        const there = `translate(${(q.x - p.x) * reach}px, ${(q.y - p.y) * reach}px) scale(1.06)`;
        el.style.zIndex = 6;
        await move(el, [{ transform: "none" }, { transform: there }], 170, "cubic-bezier(.6,0,1,.6)");
        el.animate([{ transform: there }, { transform: "none" }], {
          duration: 320,
          easing: "cubic-bezier(.2,.8,.3,1.2)",
          fill: "forwards",
        });
        hurt(e);
        await wait(120);
      },
      lose: hurt,
      tap({ unit }) {
        find(unit)?.classList.add("rt-tapped");
        return wait(200);
      },
      async exile({ unit }) {
        const el = find(unit);
        if (!el) return;
        const at = middle(el);
        sea.bubbles(at.x, at.y, 16);
        sea.glitter(at.x, at.y, ["#ffffff", "#ffd76a"], 26);
        await move(
          el,
          [
            { transform: "none", opacity: 1, filter: "none" },
            { transform: "translateY(-70px) scale(1.1)", opacity: 0, filter: "brightness(2.4)" },
          ],
          520,
        );
        el.style.visibility = "hidden";
      },
      async fog() {
        const at = middle(mat);
        for (const dx of [-260, -90, 90, 260]) sea.bubbles(at.x + dx, at.y, 12);
        mat.classList.add("rt-fog");
        await wait(500);
      },
      async settle({ seat }) {
        const at = middle(plaque(seat));
        sea.glitter(at.x, at.y, ["#63cf7c", "#e0ffd9"], 20);
        await wait(200);
      },
      async salvage({ seat }) {
        const at = middle(scene.querySelector(`.pile[data-pile="${seat}"]`));
        sea.bubbles(at.x, at.y, 12);
        await wait(260);
      },
      scry({ seat, sunk }) {
        if (seat === YOU) return;
        rig.gesture("peek");
        float("h1", sunk ? t`To the bottom` : t`Stays on top`, "good rt-word");
        return wait(500);
      },
      // The crab enjoys this.
      shuffle({ seat }) {
        if (seat !== YOU) rig.gesture(cocky() ? "slam" : "shrug");
      },
    };
  };
