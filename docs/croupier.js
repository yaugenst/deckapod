// The crab at a table, any table: how it feels, what it does while you think
// and how it takes being poked. Every screen with a crab builds on this, and
// adds what the crab makes of the game.
import { critter } from "./crab.js";
import { script, talker } from "./talk.js";
import { t } from "./text.js";

/** `rig` is the drawing inside of `el`, and `bubble` shows the words. */
export function croupier(el, rig, bubble, mood = "smug") {
  const voice = talker(rig, bubble);
  let base = mood; // How it looks when nothing special happens.
  let rest; // What it does meanwhile, such as thinking.
  let showing = 0; // When the feeling on its face passes.
  let calmDown, bored;
  let yawns = 0;
  let pokes = 0;
  let peeking = false;

  const idle = () => rig.mood(rest ?? base);
  function feel(name, gesture, ms = 2400) {
    clearTimeout(calmDown);
    rig.mood(name);
    if (gesture) rig.gesture(gesture);
    showing = performance.now() + ms;
    calmDown = setTimeout(idle, ms);
  }
  /** Back to normal: once the feeling has passed, or `now`. */
  function relax(now = false) {
    rest = undefined;
    if (!now && performance.now() < showing) return;
    clearTimeout(calmDown);
    showing = 0;
    idle();
  }
  /** Stop idling. Answers whether that woke it up. */
  function wake() {
    clearInterval(bored);
    const slept = yawns > 5;
    yawns = 0;
    peeking = false;
    rig.watch();
    if (slept) {
      feel("shocked", "jump");
      voice.say("woken", {}, { force: true });
    }
    return slept;
  }
  // One of the three cards under its shell.
  function drop() {
    const card = document.createElement("span");
    card.className = "dropped";
    el.append(card);
    setTimeout(() => card.remove(), 1500);
  }

  // Things it does while you think, in this order.
  const pastimes = [
    () => feel("suspicious", "clack"),
    () => {
      peeking = true;
      feel("watching", "peek", 3600);
      setTimeout(() => {
        peeking = false;
      }, 3600);
    },
    () => feel("suspicious", "roll"),
    () => feel("calm", "sway", 3000),
    () => feel("sleepy", undefined, 60000),
    () => voice.say("asleep") && feel("sleepy", undefined, 10 ** 8),
  ];

  return {
    ...voice,
    feel,
    relax,
    wake,
    get base() {
      return base;
    },
    set base(name) {
      base = name;
    },
    /** Be at something, such as thinking, until the next `relax`. */
    stay(name) {
      rest = name;
      if (performance.now() >= showing) idle();
    },
    /** Your turn. A crab left waiting gets bored, then nosy, then sleepy. */
    wait() {
      clearInterval(bored);
      relax();
      bored = setInterval(() => {
        if (!document.hidden) pastimes[yawns++]?.();
      }, 16000);
    },
    poke() {
      if (peeking) {
        peeking = false;
        rig.watch();
        feel("shocked", "jump");
        return voice.say("caught", {}, { force: true });
      }
      if (wake()) return;
      const n = Math.min(pokes++, script.poke.length - 1);
      if (n === 3) drop();
      feel(
        n === 6 ? "shocked" : n > 3 ? "angry" : "suspicious",
        n === 6 ? "jump" : n > 3 ? "slam" : "nod",
        1700,
      );
      voice.show(script.poke[n]);
    },
    leave() {
      clearInterval(bored);
      clearTimeout(calmDown);
      voice.hush();
    },
  };
}

/** Draw a crab into `el`, with its bubble. */
export function seat(el, { mood, ...looks } = {}) {
  el.classList.add("croupier");
  el.innerHTML = `<button type="button" class="poke" aria-label="${t`Poke the crab`}"><span class="rig"></span></button>
    <p class="bubble" role="status"></p>`;
  const rig = critter(el.querySelector(".rig"), { mood, ...looks });
  const crab = croupier(el, rig, el.querySelector(".bubble"), mood);
  el.querySelector(".poke").onclick = crab.poke;
  return Object.assign(crab, {
    rig,
    remove() {
      crab.leave();
      rig.remove();
      el.replaceChildren();
    },
  });
}
