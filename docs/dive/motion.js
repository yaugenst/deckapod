// Play back what a move did, over the table as it looked before. The page
// draws the outcome afterwards, so nothing here has to be exact.
import { middle } from "../duel/motion.js";
import { play } from "../sound.js";
import { t } from "../text.js";
import { calm, sea } from "../water.js";
import { glyph, signs } from "./art.js";
import { face, palette } from "./cards.js";

const YOU = 0;

/**
 * `scene` holds the table and `lib` the dressed library. `body(id, body)` draws
 * the health and statuses of somebody, `air(n)` what you have left of it.
 */
export function player(scene, { lib, body, air }) {
  let hurry = 1; // A click while things happen speeds them up.
  let bodies = new Map(); // Everybody as of now.
  let breath = 0;
  let cause; // Where the effects that follow come from.
  let signsUp = 0; // Signs in the air, so that they don't cover each other.
  const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms / hurry));
  const find = (id) => scene.querySelector(id === YOU ? ".dd-you" : `.dd-foe[data-id="${id}"]`);
  const figure = (id) => find(id)?.querySelector(".dd-figure");
  const spot = (id) => {
    const el = figure(id);
    return el && middle(el);
  };
  const heart = () => middle(scene.querySelector(".dd-stage"));
  const inHand = (id) => scene.querySelector(`.grip [data-card="${id}"]`);
  const heap = (name) => scene.querySelector(`[data-heap="${name}"]`);

  function shake(power) {
    if (calm.matches || power < 0.15) return;
    const d = Math.min(14, 2 + power * 9);
    const frames = Array.from({ length: 6 }, (_, i) => ({
      transform:
        i === 5
          ? "none"
          : `translate(${(i % 2 ? -d : d) * (1 - i / 6)}px, ${(i % 3 ? d : -d) * 0.5 * (1 - i / 6)}px)`,
    }));
    scene.animate(frames, { duration: 220 + power * 100, easing: "ease-out" });
  }
  function pop(at, html, kind, ms = 1100) {
    if (!at) return;
    const base = scene.getBoundingClientRect();
    const el = document.createElement("span");
    el.className = `pop ${kind}`;
    el.innerHTML = html;
    el.style.left = `${at.x - base.x}px`;
    el.style.top = `${at.y - base.y}px`;
    scene.append(el);
    setTimeout(() => el.remove(), ms);
  }
  function flash(el, name, ms = 400) {
    el?.classList.remove(name);
    void el?.offsetWidth;
    el?.classList.add(name);
    setTimeout(() => el?.classList.remove(name), ms);
  }
  const move = (el, frames, ms, easing = "cubic-bezier(.3,.7,.3,1)", options = {}) => {
    if (calm.matches || !el) return Promise.resolve();
    return el
      .animate(frames, { duration: ms / hurry, easing, fill: "forwards", ...options })
      .finished.catch(() => {});
  };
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
  const start = "translate(-50%,-50%)";
  const shift = (from, to, rest = "") =>
    `translate(calc(-50% + ${to.x - from.x}px), calc(-50% + ${to.y - from.y}px)) ${rest}`;

  /** Change somebody, and draw what is written next to them. */
  function change(id, change) {
    const b = bodies.get(id);
    if (!b) return;
    change(b);
    body(id, b);
  }
  function hurt(on, lost, kept) {
    const at = spot(on);
    change(on, (b) => {
      b.guard -= kept;
      b.health -= lost;
    });
    if (!at) return;
    if (kept) {
      pop({ x: at.x - (lost ? 38 : 0), y: at.y - 18 }, `${glyph("shield")}<i>${kept}</i>`, "dd-kept", 800);
      play("card", 6);
    }
    if (!lost) return flash(find(on), "dd-held", 300);
    const force = Math.min(1.6, lost / 12);
    pop(at, `−${lost}`, "bad");
    play("hit", lost / 2);
    sea.sparks(at.x, at.y, force * 0.8);
    sea.hit(at.x, at.y, force);
    shake(force * (on === YOU ? 1 : 0.5));
    flash(find(on), "dd-struck");
    if (on === YOU) flash(scene, "struck-you", 500);
  }
  // A card in the air: show it, then let it go where it belongs.
  async function deliver(item, to, from = heart(), ms = 420) {
    const fly = lift(face(lib, item), from, "yours");
    play("card", 2);
    await move(
      fly,
      [{ transform: `${start} scale(.4)`, opacity: 0 }, { transform: `${start} scale(1.1)` }],
      200,
    );
    await wait(ms);
    if (to) {
      const goal = middle(to);
      await move(
        fly,
        [
          { transform: `${start} scale(1.1)` },
          { transform: shift(from, goal, "scale(.15) rotate(30deg)"), opacity: 0.6 },
        ],
        320,
        "cubic-bezier(.5,0,.8,.6)",
      );
      flash(to, "stirred");
    }
    fly.remove();
  }
  async function sinkAway(el) {
    if (!el) return;
    const at = middle(el);
    sea.bubbles(at.x, at.y, 14);
    play("splash", 0.2);
    await move(
      el,
      [
        { translate: "0 0", opacity: 1 },
        { translate: "0 90px", rotate: "12deg", opacity: 0, filter: "brightness(.4)" },
      ],
      380,
      "ease-in",
    );
    el.style.visibility = "hidden";
  }

  const steps = {
    async play({ card, id, at }, { move: made }) {
      const c = lib.cards[card];
      const el = inHand(id);
      const target = made?.on ?? undefined;
      const goal = (target !== undefined && target !== null && spot(target)) || {
        ...heart(),
        ...(c.kind === "attack" ? {} : spot(YOU)),
      };
      cause = { at: goal, colors: palette[c.kind], target: at };
      breath -= made?.cost ?? 0;
      if (!el) return;
      const from = middle(el.querySelector(".dcard"));
      const fly = lift(el.innerHTML, from, "yours");
      el.style.visibility = "hidden";
      play("card", 3);
      await move(
        fly,
        [
          { transform: start },
          { transform: shift(from, goal, `scale(${c.kind === "power" ? 1.2 : 0.62}) rotate(-6deg)`) },
        ],
        c.kind === "power" ? 320 : 210,
        "cubic-bezier(.4,.1,.6,1)",
      );
      sea.glitter(goal.x, goal.y, palette[c.kind], c.kind === "power" ? 40 : 14);
      move(fly, [{ opacity: 1 }, { opacity: 0, filter: "brightness(2.4)" }], 180).then(() => fly.remove());
      if (calm.matches) fly.remove();
      air(Math.max(0, breath));
    },
    async act({ on, plan }) {
      const el = find(on);
      const def = Number(el?.dataset.def);
      if (!el) return;
      cause = undefined;
      const at = middle(el.querySelector(".dd-intent"));
      pop(at, lib.foes[def].moves[plan].name, "dd-says", 900);
      flash(el.querySelector(".dd-intent"), "dd-now", 700);
      await wait(260);
    },
    async hit({ from, on, lost, kept }, { next }) {
      const el = from !== YOU && figure(from);
      if (el && on === YOU) {
        const [p, q] = [spot(from), spot(YOU)];
        const reach = `translate(${(q.x - p.x) * 0.34}px, ${(q.y - p.y) * 0.34 - 14}px) scale(1.12) rotate(-7deg)`;
        await move(el, [{ transform: "none" }, { transform: reach }], 130, "cubic-bezier(.6,0,1,.6)");
        move(el, [{ transform: reach }, { transform: "none" }], 240, "cubic-bezier(.2,.8,.3,1.2)");
      }
      hurt(on, lost, kept);
      // A blow that lands on everybody lands at once.
      const wide = next?.what === "hit" && next.from === from && next.on !== on;
      await wait(wide ? 50 : 190);
    },
    async slip({ on }) {
      change(on, (b) => {
        b.status.slips = (b.status.slips ?? 1) - 1;
        if (!b.status.slips) delete b.status.slips;
      });
      pop(spot(on), t`Missed`, "good dd-word");
      flash(find(on), "dd-dodged");
      play("splash", 0.2);
      await wait(260);
    },
    async ache({ on, lost, status }) {
      const at = spot(on);
      change(on, (b) => {
        b.health -= lost;
        if (status === "venom") {
          b.status.venom -= 1;
          if (!b.status.venom) delete b.status.venom;
        }
      });
      if (!at) return;
      pop(at, `−${lost}`, status === "venom" ? "dd-sick" : "bad");
      play("hit", lost / 3);
      if (status === "venom") sea.glitter(at.x, at.y, ["#7fd04a", "#d9ffb0"], 14);
      else sea.hit(at.x, at.y, 0.6);
      flash(find(on), "dd-struck");
      if (on === YOU) flash(scene, "struck-you", 500);
      await wait(260);
    },
    async heal({ on, n }) {
      if (!n) return;
      change(on, (b) => {
        b.health = Math.min(b.limit, b.health + n);
      });
      const at = spot(on);
      pop(at, `+${n}`, "good");
      if (at) sea.glitter(at.x, at.y, ["#a6ffc4", "#ffffff"], 18);
      await wait(220);
    },
    async guard({ on, n }) {
      if (!n) return;
      change(on, (b) => {
        b.guard += n;
      });
      pop(spot(on), `${glyph("shield")}<i>+${n}</i>`, "dd-kept", 900);
      flash(find(on), "dd-held", 300);
      play("card", 5);
      await wait(170);
    },
    async status({ on, status, n }) {
      change(on, (b) => {
        b.status[status] = (b.status[status] ?? 0) + n;
        if (!b.status[status]) delete b.status[status];
      });
      const at = spot(on);
      const [art, color] = signs[status];
      if (at) {
        const up = signsUp++ % 3;
        setTimeout(() => {
          signsUp = Math.max(0, signsUp - 1);
        }, 700);
        const label = status === "anchored" ? "" : `${n > 0 ? "+" : "−"}${Math.abs(n)} `;
        pop(
          { x: at.x, y: at.y - 44 - up * 30 },
          `<span style="--c:${color}">${glyph(art)}${label}${lib.names[status]}</span>`,
          "dd-status",
          1200,
        );
      }
      play("count", n > 0 ? 3 : 0);
      await wait(130);
    },
    async air({ n }) {
      breath += n;
      air(Math.max(0, breath));
      flash(scene.querySelector(".dd-air"), "stirred");
      const orb = scene.querySelector(".dd-air");
      if (orb) sea.bubbles(middle(orb).x, middle(orb).y, 10);
      await wait(160);
    },
    async shuffle() {
      const [from, to] = [heap("discard"), heap("draw")];
      if (!from || !to) return;
      const [a, b] = [middle(from), middle(to)];
      play("card", 2);
      for (let i = 0; i < 5; i++) {
        const fly = lift('<span class="stack"><i></i></span>', a);
        move(
          fly,
          [
            { transform: start },
            { transform: shift(a, { x: (a.x + b.x) / 2, y: a.y - 120 }, "rotate(120deg)"), offset: 0.5 },
            { transform: shift(a, b, "rotate(360deg)") },
          ],
          420,
          "linear",
          { delay: i * 45 },
        ).then(() => fly.remove());
        if (calm.matches) fly.remove();
      }
      await wait(460);
    },
    async discard({ id }, { next }) {
      const el = inHand(id);
      const to = heap("discard");
      if (!el || !to) return;
      const [a, b] = [middle(el), middle(to)];
      move(
        el,
        [
          { translate: "0 0", scale: 1 },
          { translate: `${b.x - a.x}px ${b.y - a.y}px`, scale: 0.2, rotate: "40deg", opacity: 0.5 },
        ],
        260,
        "cubic-bezier(.5,0,.8,.5)",
      ).then(() => {
        el.style.visibility = "hidden";
      });
      // A whole hand goes nearly at once.
      if (next?.what === "discard") return wait(35);
      play("card", 1);
      await wait(220);
    },
    async sink({ id, card }, { next }) {
      const el = inHand(id);
      if (el && el.style.visibility !== "hidden") {
        const gone = sinkAway(el);
        return next?.what === "sink" ? wait(80) : gone;
      }
      if (cause && lib.cards[card].kind !== "power") sea.bubbles(cause.at.x, cause.at.y, 10);
    },
    async tuck({ id }) {
      const el = inHand(id);
      const to = heap("draw");
      if (!el || !to) return;
      const [a, b] = [middle(el), middle(to)];
      await move(
        el,
        [{ translate: "0 0" }, { translate: `${b.x - a.x}px ${b.y - a.y}px`, scale: 0.2, opacity: 0.5 }],
        260,
      );
      el.style.visibility = "hidden";
    },
    async added({ card, to }) {
      await deliver(
        { def: card, sharp: false },
        to === "hand" ? scene.querySelector(".grip") : heap(to),
        undefined,
        260,
      );
    },
    async sharpen({ id }) {
      const el = inHand(id);
      if (!el) return;
      const at = middle(el);
      sea.glitter(at.x, at.y, ["#fff6d8", "#b8ff9a"], 24);
      flash(el, "stirred");
      play("count", 5);
      await wait(140);
    },
    async fall({ on }) {
      const el = find(on);
      const at = spot(on);
      if (!el || !at) return;
      sea.shatter(at.x, at.y, ["#feead1", "#8fd8ff", "#ff9a66"]);
      sea.hit(at.x, at.y, 1.2);
      play("splash", 1);
      el.classList.add("dd-gone");
      await move(
        figure(on),
        [
          { transform: "none", filter: "none", opacity: 1 },
          {
            transform: "translateY(-26px) rotate(150deg) scale(.7)",
            filter: "grayscale(1) brightness(1.5)",
            opacity: 0,
          },
        ],
        420,
        "ease-in",
      );
    },
    async stir({ find: i }) {
      flash(scene.querySelector(`.dd-top [data-find="${i}"]`), "stirred", 500);
      await wait(90);
    },
    async keep() {
      flash(scene.querySelector(".dd-keeps"), "stirred", 500);
      await wait(90);
    },
    async pressure() {
      sea.tint("danger");
      const { x, y } = heart();
      pop({ x, y: y - 40 }, t`The pressure`, "bad dd-word", 1200);
      sea.hit(x, y, 2);
      await wait(320);
    },
    async turn({ turn }) {
      if (turn > 1) play("turn");
      change(YOU, (b) => {
        if (!b.status.anchored) b.guard = 0;
      });
    },
    async enter({ site }) {
      const { x, y } = heart();
      sea.bubbles(x - 160, y + 80, 16);
      sea.bubbles(x + 160, y + 80, 16);
      play("splash", 0.7);
      if (site === "brute") banner(t`A brute!`);
      if (site === "guardian") banner(t`The guardian`);
      if (site === "brute" || site === "guardian") await wait(700);
    },
    async won({ rank }) {
      if (rank !== "guardian") return wait(160);
      play("win");
      sea.confetti();
      banner(t`The way down is open`);
      await wait(1100);
    },
    async pearls({ n }) {
      const purse = scene.querySelector(".dd-purse");
      if (!purse) return;
      const at = middle(purse);
      pop({ x: at.x, y: at.y + 30 }, n > 0 ? `+${n}` : `−${-n}`, n > 0 ? "good dd-small" : "bad dd-small");
      sea.glitter(at.x, at.y, ["#fff", "#f3e9ff", "#b9a5d2"], 14);
      flash(purse, "stirred");
      play("count", n > 0 ? 6 : 1);
      await wait(180);
    },
    async grown({ n }) {
      change(YOU, (b) => {
        b.limit += n;
        b.health = Math.min(b.health, b.limit);
      });
      pop(
        spot(YOU),
        n > 0 ? t`Health limit +${n}` : t`Health limit −${-n}`,
        n > 0 ? "good dd-word" : "bad dd-word",
        1300,
      );
      await wait(320);
    },
    async gained({ card, sharp }) {
      await deliver({ def: card, sharp }, scene.querySelector('.dd-top [data-look="deck"]'));
    },
    async lost({ card }) {
      const at = heart();
      const fly = lift(face(lib, { def: card, sharp: false }), at, "yours");
      await move(
        fly,
        [{ transform: `${start} scale(.5)`, opacity: 0 }, { transform: `${start} scale(1.1)` }],
        220,
      );
      await wait(200);
      sea.bubbles(at.x, at.y, 20);
      play("splash", 0.8);
      await move(
        fly,
        [
          { transform: `${start} scale(1.1)` },
          { transform: shift(at, { x: at.x, y: at.y + 200 }, "rotate(24deg) scale(.6)"), opacity: 0 },
        ],
        460,
        "ease-in",
      );
      fly.remove();
    },
    async better({ card }) {
      const at = heart();
      const fly = lift(face(lib, { def: card, sharp: false }), at, "yours");
      await move(
        fly,
        [{ transform: `${start} scale(.5)`, opacity: 0 }, { transform: `${start} scale(1.2)` }],
        220,
      );
      await wait(180);
      fly.innerHTML = face(lib, { def: card, sharp: true });
      sea.glitter(at.x, at.y, ["#fff6d8", "#b8ff9a", "#ffd35a"], 44);
      play("count", 8);
      flash(fly.firstElementChild, "stirred");
      await wait(620);
      fly.remove();
    },
    async rescue({ n }) {
      banner(t`The lifebuoy holds!`);
      change(YOU, (b) => {
        b.health = n;
      });
      sea.confetti();
      await wait(900);
    },
    async down({ depth }) {
      banner(t`Depth ${depth + 1}`);
      const { x, y } = heart();
      for (const dx of [-300, -150, 0, 150, 300]) sea.bubbles(x + dx, y + 150, 14);
      play("splash", 1);
      await wait(900);
    },
    async find({ find: i }) {
      const at = heart();
      const f = lib.finds[i];
      const fly = lift(
        `<span class="dd-prize">${glyph(f.art)}<b>${f.name}</b><small>${f.words}</small></span>`,
        at,
      );
      play("win");
      sea.glitter(at.x, at.y, ["#ffd35a", "#fff3c9"], 50);
      await move(
        fly,
        [
          { transform: `${start} scale(.2) rotate(-20deg)`, opacity: 0 },
          { transform: `${start} scale(1.08) rotate(2deg)`, opacity: 1, offset: 0.6 },
          { transform: `${start} scale(1)` },
        ],
        420,
      );
      await wait(1100);
      const goal = middle(scene.querySelector(".dd-finds"));
      await move(
        fly,
        [{ transform: start }, { transform: shift(at, goal, "scale(.1)"), opacity: 0.4 }],
        300,
        "ease-in",
      );
      fly.remove();
    },
  };
  function banner(text) {
    const el = document.createElement("div");
    el.className = "banner";
    const word = document.createElement("span");
    word.textContent = text;
    el.append(word);
    el.style.top = "38%";
    scene.append(el);
    setTimeout(() => el.remove(), 1300);
  }

  return {
    banner,
    /** Play the events of one move, or of the crab's plans. */
    async perform(events, view, gone, made) {
      bodies = new Map([[YOU, structuredClone(view.you)]]);
      for (const foe of view.fight?.foes ?? []) bodies.set(foe.id, structuredClone(foe));
      breath = view.fight?.air ?? 0;
      cause = undefined;
      const known = events.filter(({ what }) => steps[what]);
      for (const [i, e] of known.entries()) {
        if (gone()) return;
        await steps[e.what](e, { next: known[i + 1], move: made });
      }
      hurry = 1;
    },
    /** Someone clicked: get on with it. */
    hasten() {
      hurry = 3;
    },
  };
}
