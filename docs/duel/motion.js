// Play back what a move did, over the table as it looked before. The caller
// draws the final position afterwards, so nothing here has to be exact.
import { play } from "../sound.js";
import { t } from "../text.js";
import { calm, sea } from "../water.js";

const YOU = 0;
export const hues = {
  claw: ["#ff4b33", "#ffb199", "#feead1"],
  storm: ["#8fd8ff", "#ffffff", "#5b8df0"],
  deep: ["#3fd6a8", "#d7ffe9", "#1b8a78"],
  ghost: ["#c3a6ff", "#eafff6", "#7d63c4"],
  neutral: ["#ffd35a", "#fff3c9", "#e59a3c"],
  deathknight: ["#7fc4d9", "#e2fbff", "#3f6f8f"],
  demonhunter: ["#7be08a", "#e6ffd9", "#2f8f5a"],
  druid: ["#e39a54", "#ffe9c9", "#8f5a2b"],
  hunter: ["#6fc65f", "#e4ffd3", "#3d8a35"],
  mage: ["#6fb7ff", "#e3f4ff", "#3a6fd0"],
  paladin: ["#ffd76a", "#fffbe0", "#d19a2a"],
  priest: ["#e8ecf5", "#ffffff", "#9aa6c2"],
  rogue: ["#8f97a8", "#e3e8f2", "#4a5164"],
  shaman: ["#5a86e8", "#dbe6ff", "#2c4fa8"],
  warlock: ["#b57be8", "#f0dcff", "#6f3da8"],
  warrior: ["#e0564a", "#ffd9cf", "#96281f"],
};
const signed = (n) => (n < 0 ? `−${-n}` : `+${n}`);
export const middle = (el) => {
  const box = el.getBoundingClientRect();
  return { x: box.x + box.width / 2, y: box.y + box.height / 2 };
};

/**
 * `scene` holds the table. `make.card(id)` and `make.unit(unit)` return markup,
 * `rig` is the crab, `lib(id)` looks a card up and `cocky()` tells whether the
 * crab is winning and slams its cards down. `palette` has the colors of each
 * crew. A game with events of its own brings the `more` it takes to show them.
 */
export function stagehand(scene, { make, rig, lib, cocky, palette = hues, more }) {
  let hurry = 1; // A click during the crab's turn speeds things up.
  const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms / hurry));
  const mat = scene.querySelector(".mat");
  const find = (id) => scene.querySelector(`[data-id="${id}"]`);
  const spot = (id) => {
    const el = find(id);
    return el && middle(id === "h1" ? (el.querySelector(".critter") ?? el) : el);
  };
  const hue = (id) => (id !== undefined && id !== null && palette[lib(id).crew]) || hues.neutral;

  function shake(power) {
    if (calm.matches || power < 0.15) return;
    const d = Math.min(16, 3 + power * 10);
    const frames = Array.from({ length: 7 }, (_, i) => ({
      transform:
        i === 6
          ? "none"
          : `translate(${(i % 2 ? -d : d) * (1 - i / 7)}px, ${(i % 3 ? d : -d) * 0.6 * (1 - i / 7)}px) rotate(${(i % 2 ? -1 : 1) * power * 0.35 * (1 - i / 7)}deg)`,
    }));
    scene.animate(frames, { duration: 240 + power * 120, easing: "ease-out" });
  }
  function float(id, text, kind) {
    const el = find(id);
    if (!el) return;
    const at = spot(id);
    const base = scene.getBoundingClientRect();
    const pop = document.createElement("span");
    pop.className = `pop ${kind}`;
    pop.textContent = text;
    pop.style.left = `${at.x - base.x}px`;
    pop.style.top = `${at.y - base.y}px`;
    scene.append(pop);
    setTimeout(() => pop.remove(), 1100);
  }
  function flash(el, name, ms = 400) {
    el?.classList.remove(name);
    void el?.offsetWidth;
    el?.classList.add(name);
    setTimeout(() => el?.classList.remove(name), ms);
  }
  // Keep the printed numbers right until the final drawing.
  function adjust(id, n) {
    if (id[0] === "u") {
      const stat = find(id)?.querySelector(".health");
      if (stat) stat.textContent = Number(stat.textContent) + n;
      return;
    }
    const life = scene.querySelector(`[data-life="${id[1]}"]`);
    if (!life) return;
    const armor = life.querySelector(".armor b");
    let left = n;
    if (n < 0 && armor) {
      const soaked = Math.min(Number(armor.textContent), -n);
      armor.textContent = Number(armor.textContent) - soaked;
      left += soaked;
    }
    const health = life.querySelector(".heart b");
    health.textContent = Math.max(0, Number(health.textContent) + left);
    flash(life, n < 0 ? "hurting" : "healing", 600);
  }

  // A card in the air above the table, at the same size as it was in the hand.
  function lift(markup, from, className = "") {
    const base = scene.getBoundingClientRect();
    const fly = document.createElement("div");
    fly.className = `fly ${className}`;
    fly.innerHTML = markup;
    fly.style.left = `${from.x - base.x}px`;
    fly.style.top = `${from.y - base.y}px`;
    scene.append(fly);
    return fly;
  }
  const move = (el, frames, ms, easing = "cubic-bezier(.3,.7,.3,1)") => {
    if (calm.matches) return Promise.resolve();
    const run = el.animate(frames, { duration: ms / hurry, easing, fill: "forwards" });
    return run.finished.catch(() => {});
  };

  let cause; // Where the effects that follow come from.

  async function impact(e, from) {
    const to = e.unit ?? e.to;
    const at = spot(to);
    if (at && from) await sea.throw(from.at, at, from.colors, 300 / hurry);
  }
  function hurt({ to, n }) {
    const at = spot(to);
    if (!at) return;
    const force = Math.min(1.6, n / 6);
    float(to, `−${n}`, "bad");
    adjust(to, -n);
    play("hit", n);
    sea.sparks(at.x, at.y, force);
    sea.hit(at.x, at.y, force);
    shake(force * (to[0] === "h" ? 1 : 0.6));
    if (to === "h0") flash(scene, "struck-you", 500);
    else if (to === "h1") rig.gesture("hurt");
    else flash(find(to), "struck");
  }

  async function reveal(card, seat, ms = 1000) {
    const from = seat === YOU ? undefined : spot("h1");
    if (!from) return;
    rig.gesture(cocky() ? "slam" : "play");
    const base = scene.getBoundingClientRect();
    const goal = middle(mat);
    const fly = lift(make.card(card), from, "shown");
    const [x, y] = [goal.x - from.x, goal.y - from.y - base.height * 0.03];
    await move(
      fly,
      [
        { transform: "translate(-50%,-50%) scale(.3) rotateY(180deg) rotate(20deg)" },
        { transform: `translate(calc(-50% + ${x}px), calc(-50% + ${y}px)) scale(1) rotateY(0) rotate(0)` },
      ],
      420,
    );
    fly.style.transform = `translate(calc(-50% + ${x}px), calc(-50% + ${y}px))`;
    await wait(calm.matches ? ms * 0.9 : ms);
    return { fly, x, y };
  }

  // A card leaves the hand or the deck for good.
  async function lose(from, id) {
    const fly = lift(make.card(id), from, "shown");
    const goal = middle(mat);
    const at = `translate(calc(-50% + ${(goal.x - from.x) * 0.6}px), calc(-50% + ${(goal.y - from.y) * 0.6}px)) scale(.8)`;
    await move(fly, [{ transform: "translate(-50%,-50%) scale(.3)" }, { transform: at }], 300);
    await wait(650);
    const { x, y } = middle(fly);
    fly.remove();
    sea.shatter(x, y, ["#ff8a4a", "#3a2a20", "#feead1"]);
    await wait(250);
  }
  const arms = (seat) => scene.querySelector(`[data-life="${seat}"] .arms`);

  const steps = {
    async play({ seat, card, target }, next) {
      // The crab lays its secrets face down.
      const c = card === null ? { kind: "spell" } : lib(card);
      const unit = c.kind === "unit";
      let held;
      if (seat === YOU) {
        const el = scene.querySelector(".grip .leaving-hand .dcard");
        if (el) {
          const from = middle(el);
          el.style.visibility = "hidden";
          const row = scene.querySelector('.shelf[data-row="0"]');
          const goal = middle(unit ? (row.lastElementChild ?? row) : mat);
          if (unit && row.lastElementChild) goal.x += row.lastElementChild.offsetWidth;
          const fly = lift(make.card(card), from, "yours");
          const [x, y] = [goal.x - from.x, goal.y - from.y];
          await move(
            fly,
            [
              { transform: "translate(-50%,-50%) scale(1)" },
              {
                transform: `translate(calc(-50% + ${x * 0.6}px), calc(-50% + ${y - 40}px)) scale(1.15) rotate(-3deg)`,
                offset: 0.55,
              },
              {
                transform: `translate(calc(-50% + ${x}px), calc(-50% + ${y}px)) scale(${unit ? 0.75 : 1.1})`,
              },
            ],
            unit ? 300 : 340,
          );
          held = { fly, x, y };
        }
      } else {
        if (target) find(target)?.classList.add("aim");
        held = await reveal(card, seat);
      }
      if (unit) {
        held?.fly.remove();
        cause = undefined;
        // The summon that follows brings it down onto the table.
        if (next?.event === "summon") next.landing = c.cost || 1;
        return;
      }
      const at = held ? middle(held.fly) : middle(mat);
      cause = { at, colors: hue(card) };
      sea.glitter(at.x, at.y, hue(card), 26);
      if (held) {
        await move(
          held.fly,
          [
            { opacity: 1, filter: "brightness(1)" },
            { opacity: 0, filter: "brightness(3)" },
          ],
          220,
        );
        held.fly.remove();
      }
    },
    async power({ seat, card, target }) {
      if (seat === YOU) flash(scene.querySelector("[data-power]"), "stirred");
      else {
        if (target) find(target)?.classList.add("aim");
        const held = await reveal(card, seat);
        held?.fly.remove();
      }
      const at = seat === YOU ? middle(scene.querySelector("[data-power]")) : spot("h1");
      cause = { at, colors: hue(card) };
    },
    async attack({ from, to }) {
      cause = undefined;
      const [a, b] = [find(from), find(to)];
      if (!a || !b) return;
      const [p, q] = [spot(from), spot(to)];
      if (calm.matches) {
        b.classList.add("aim");
        return wait(300);
      }
      rig.watch(q);
      const [x, y] = [(q.x - p.x) * 0.82, (q.y - p.y) * 0.82];
      const lean = Math.max(-14, Math.min(14, x / 24));
      a.style.zIndex = 6;
      await move(
        a,
        [
          { transform: "none" },
          { transform: `translate(${-x * 0.1}px, ${-y * 0.12}px) scale(1.14) rotate(${-lean * 0.5}deg)` },
        ],
        170,
        "ease-out",
      );
      await move(
        a,
        [
          { transform: `translate(${-x * 0.1}px, ${-y * 0.12}px) scale(1.14) rotate(${-lean * 0.5}deg)` },
          { transform: `translate(${x}px, ${y}px) scale(1.06) rotate(${lean}deg)` },
        ],
        110,
        "cubic-bezier(.6,0,1,.6)",
      );
      // The blow lands here. The way back runs while the numbers fly.
      setTimeout(() => {
        a.animate(
          [{ transform: `translate(${x}px, ${y}px) scale(1.06) rotate(${lean}deg)` }, { transform: "none" }],
          { duration: 300 / hurry, easing: "cubic-bezier(.2,.8,.3,1.2)", fill: "forwards" },
        );
      }, 70 / hurry);
    },
    trigger({ unit }) {
      const at = spot(unit);
      if (!at) return;
      flash(find(unit), "stirred");
      cause = { at, colors: hue(Number(find(unit).dataset.card)) };
      return wait(200);
    },
    async summon({ seat, unit, card: id, slot, landing }) {
      if (find(unit)) return;
      const c = lib(id);
      const row = scene.querySelector(`.shelf[data-row="${seat}"]`);
      const seatEl = document.createElement("span");
      seatEl.className = "seat";
      seatEl.dataset.key = unit;
      seatEl.innerHTML = make.unit({
        id: unit,
        card: id,
        attack: c.attack,
        health: c.health,
        max: c.health,
        keys: c.keys,
        charms: [],
        asleep: true,
      });
      // Make room first, so that the others slide aside.
      const others = [...row.children].map((el) => [el, el.getBoundingClientRect().x]);
      // The dead keep their place until the table is drawn again.
      const living = others
        .map(([el]) => el)
        .filter((el) => el.firstElementChild?.style.visibility !== "hidden");
      row.insertBefore(seatEl, living[slot] ?? null);
      for (const [el, x] of others) {
        const dx = x - el.getBoundingClientRect().x;
        if (dx && !calm.matches)
          el.animate([{ transform: `translateX(${dx}px)` }, { transform: "none" }], {
            duration: 220,
            easing: "ease-out",
          });
      }
      const at = middle(seatEl);
      if (landing) {
        await move(
          seatEl.firstElementChild,
          [
            { transform: "translateY(-46px) scale(1.5)", opacity: 0.6 },
            { transform: "none", opacity: 1 },
          ],
          170,
          "cubic-bezier(.7,0,1,.5)",
        );
        play("card", landing);
        sea.dust(at.x, at.y + seatEl.offsetHeight / 2, seatEl.offsetWidth);
        sea.hit(at.x, at.y, 0.3 + landing / 9);
        shake(landing / 9);
        flash(seatEl.firstElementChild, "landed", 300);
        if (landing >= 7) sea.glitter(at.x, at.y, hue(id), 40);
        cause = { at, colors: hue(id) };
        return wait(140);
      }
      sea.bubbles(at.x, at.y, 7);
      await move(
        seatEl.firstElementChild,
        [{ transform: "scale(0)" }, { transform: "scale(1.15)", offset: 0.7 }, { transform: "none" }],
        260,
      );
    },
    async damage(e) {
      await impact(e, cause);
      hurt(e);
    },
    async heal(e) {
      await impact(e, cause);
      const at = spot(e.to);
      float(e.to, `+${e.n}`, "good");
      adjust(e.to, e.n);
      if (at) sea.glitter(at.x, at.y, ["#9df0b9", "#e6ffe9"]);
    },
    armor({ seat, n }) {
      float(`h${seat}`, t`+${n} armor`, "good");
      return wait(200);
    },
    shell({ unit }) {
      const at = spot(unit);
      find(unit)?.classList.remove("shell");
      if (at) sea.shatter(at.x, at.y, ["#ffe078", "#fff6d0", "#e8b83c"]);
      return wait(160);
    },
    async buff(e) {
      await impact(
        e,
        cause?.at && spot(e.unit) && Math.hypot(cause.at.x - spot(e.unit).x, cause.at.y - spot(e.unit).y) > 40
          ? cause
          : undefined,
      );
      const { unit, attack, health } = e;
      const kind = attack < 0 || health < 0 ? "bad" : "good";
      if (attack || health)
        float(unit, health ? `${signed(attack)}/${signed(health)}` : signed(attack), kind);
      flash(find(unit), "stirred");
    },
    async freeze(e) {
      await impact(e, cause);
      const at = spot(e.unit);
      find(e.unit)?.classList.add("frozen");
      if (at) sea.ice(at.x, at.y);
    },
    silence({ unit }) {
      find(unit)?.classList.add("silent");
      return wait(200);
    },
    async return({ unit }) {
      const el = find(unit);
      if (!el) return;
      const up = el.closest(".shelf").dataset.row === "1" ? -1 : 1;
      await move(
        el,
        [
          { transform: "none", opacity: 1 },
          { transform: `translateY(${up * 160}px) scale(.5) rotate(20deg)`, opacity: 0 },
        ],
        300,
        "ease-in",
      );
    },
    async death({ unit, card: id }) {
      const el = find(unit);
      const at = spot(unit);
      if (!el || !at) return;
      await move(
        el,
        [
          { transform: "none", filter: "none" },
          { transform: "scale(1.12) rotate(3deg)", filter: "brightness(1.8) saturate(.4)" },
        ],
        130,
      );
      sea.shatter(at.x, at.y, [...hue(id).slice(0, 2), "#feead1"]);
      sea.hit(at.x, at.y, 0.5);
      el.style.visibility = "hidden";
    },
    fatigue({ seat }) {
      float(`h${seat}`, t`Deck empty`, "bad");
      return wait(500);
    },
    async burn({ seat, card: id }) {
      if (id === null || id === undefined) return;
      await lose(middle(scene.querySelector(`.pile[data-pile="${seat}"]`)), id);
    },
    discard: ({ seat, card: id }) =>
      lose(seat === YOU ? middle(scene.querySelector(".grip")) : spot("h1"), id),
    async equip({ seat, card: id }) {
      const at = middle(arms(seat));
      play("card", 3);
      sea.glitter(at.x, at.y, hue(id), 20);
      flash(arms(seat), "stirred");
      await wait(220);
    },
    async sharpen({ seat }) {
      flash(arms(seat), "stirred");
      await wait(180);
    },
    async break({ seat }) {
      const weapon = arms(seat).querySelector(".weapon");
      if (!weapon) return;
      const at = middle(weapon);
      weapon.style.visibility = "hidden";
      sea.shatter(at.x, at.y, ["#cfe3e6", "#ffffff", "#6c7a74"]);
      await wait(200);
    },
    async hide({ seat }) {
      const at = middle(arms(seat));
      sea.glitter(at.x, at.y, ["#ffd35a", "#c3a6ff"], 22);
      await wait(260);
    },
    // A secret shows itself in the middle of the table, whoever laid it.
    async reveal({ seat, card: id }) {
      const from = middle(arms(seat));
      const goal = middle(mat);
      const fly = lift(make.card(id), from, "shown");
      const to = `translate(calc(-50% + ${goal.x - from.x}px), calc(-50% + ${goal.y - from.y}px))`;
      play("card", 6);
      await move(
        fly,
        [
          { transform: "translate(-50%,-50%) scale(.2) rotateY(180deg)" },
          { transform: `${to} scale(1.1) rotateY(0)` },
        ],
        380,
      );
      fly.style.transform = `${to} scale(1.1)`;
      await wait(1100);
      cause = { at: goal, colors: hue(id) };
      sea.glitter(goal.x, goal.y, hue(id), 30);
      fly.remove();
    },
    // What it turns into is summoned right after, in its place.
    async transform({ unit }) {
      const at = spot(unit);
      if (!at) return;
      sea.glitter(at.x, at.y, ["#c3a6ff", "#eafff6", "#ffd35a"], 30);
      find(unit).closest(".seat").remove();
      await wait(120);
    },
    async steal({ seat, unit }) {
      const el = find(unit)?.closest(".seat");
      if (!el) return;
      const was = el.getBoundingClientRect();
      scene.querySelector(`.shelf[data-row="${seat}"]`).append(el);
      const now = el.getBoundingClientRect();
      await move(
        el,
        [{ transform: `translate(${was.x - now.x}px, ${was.y - now.y}px)` }, { transform: "none" }],
        420,
      );
    },
    draw() {},
    async turn({ seat }) {
      cause = undefined;
      if (seat !== YOU) return;
      const base = scene.getBoundingClientRect();
      const flag = document.createElement("div");
      flag.className = "banner";
      flag.innerHTML = `<span>${t`Your turn`}</span>`;
      flag.style.top = `${middle(mat).y - base.y}px`;
      scene.append(flag);
      setTimeout(() => flag.remove(), 1300);
      play("turn");
      await wait(520);
    },
  };

  // Effects of one kind that follow each other happen together.
  const together = new Set(["damage", "heal", "buff", "freeze", "death", "summon", "tap", "exile"]);
  const tools = { find, spot, middle, wait, move, lift, flash, float, shake, hurt, hue, reveal, mat };
  Object.assign(
    steps,
    more?.({
      ...tools,
      steps: { ...steps },
      set cause(from) {
        cause = from;
      },
    }),
  );

  return {
    hasten() {
      hurry = 2.6;
    },
    shake,
    async perform({ events }) {
      hurry = 1;
      cause = undefined;
      const script = events.map((e) => ({ ...e }));
      let loud = false;
      for (let i = 0; i < script.length; ) {
        const e = script[i];
        const group = [e];
        while (together.has(e.event) && !e.landing && script[i + group.length]?.event === e.event)
          group.push(script[i + group.length]);
        i += group.length;
        const hit = ["damage", "death", "heal", "attack"].includes(e.event);
        loud ||= hit;
        await Promise.all(
          group.map(async (one, k) => {
            if (k) await wait(k * 70);
            await steps[one.event]?.(one, script[i]);
          }),
        );
        if (hit && e.event !== "attack") await wait(calm.matches ? 260 : 190);
      }
      if (loud) await wait(240);
      rig.watch();
      for (const el of scene.querySelectorAll(".fly")) el.remove();
    },
  };
}

/** Redraw with `draw`, then let everything glide from where it was. */
export function glide(scene, draw) {
  if (calm.matches) return draw();
  const seats = () =>
    [...scene.querySelectorAll(".seat")].map((el) => [
      el.closest("[data-row]").dataset.row + el.dataset.key,
      el,
    ]);
  const before = new Map(seats().map(([key, el]) => [key, el.getBoundingClientRect()]));
  draw();
  let fresh = 0;
  for (const [key, el] of seats()) {
    const old = before.get(key);
    const now = el.getBoundingClientRect();
    if (old) {
      const [dx, dy] = [old.x - now.x, old.y - now.y];
      if (Math.abs(dx) + Math.abs(dy) > 2)
        el.animate([{ translate: `${dx}px ${dy}px` }, { translate: "0 0" }], {
          duration: 260,
          easing: "cubic-bezier(.2,.8,.3,1)",
        });
    } else if (key.startsWith("hand")) {
      // New cards come off the pile and turn over on the way.
      const pile = middle(scene.querySelector('.pile[data-pile="0"]'));
      const [dx, dy] = [pile.x - now.x - now.width / 2, pile.y - now.y - now.height / 2];
      el.animate(
        [
          { translate: `${dx}px ${dy}px`, scale: 0.35, rotate: "y 180deg", opacity: 0.4 },
          {
            translate: `${dx * 0.4}px ${dy * 0.4 - 90}px`,
            scale: 1.05,
            rotate: "y 60deg",
            opacity: 1,
            offset: 0.6,
          },
          { translate: "0 0", scale: 1, rotate: "y 0deg" },
        ],
        { duration: 480, delay: fresh * 90, easing: "cubic-bezier(.3,.7,.3,1)", fill: "backwards" },
      );
      fresh++;
    }
  }
}
