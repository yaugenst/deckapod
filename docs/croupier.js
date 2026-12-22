// The crab at a table, any table: how it feels, what it does while you think
// and how it takes being poked. Every screen with a crab builds on this, and
// adds what the crab makes of the game.
import { critter } from "./crab.js";
import { ticklish } from "./pokes.js";
import { pick, talker } from "./talk.js";
import { t } from "./text.js";

/** `rig` is the drawing inside of `el`, and `bubble` shows the words. */
export function croupier(el, rig, bubble, mood = "smug") {
  const voice = talker(rig, bubble);
  let base = mood; // How it looks when nothing special happens.
  let rest; // What it does meanwhile, such as thinking.
  let showing = 0; // When the feeling on its face passes.
  let calmDown, bored;
  let plans = []; // What it still means to do while you think.
  let asleep = false;
  let waiting = 0; // Since when.
  let peeking = false;
  let about = () => [];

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
    clearTimeout(bored);
    const slept = asleep;
    asleep = peeking = false;
    rig.watch();
    if (slept) {
      feel("shocked", "jump");
      voice.say("woken", {}, { force: true });
    }
    return slept;
  }
  const skin = ticklish(el, { rig, feel, say: voice.say, about: () => about() });

  // Things it does while you think, in any order, until it falls asleep.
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
    () => feel("happy", "giggle"),
    () => feel("smug", "lick"),
    () => feel("gloating", "wink"),
    () => {
      feel("suspicious", "shrug");
      voice.say("bored", { n: Math.round((performance.now() - waiting) / 1000) });
    },
    () => {
      feel("happy", "bow");
      rig.wear(pick(rig.wardrobe));
      setTimeout(rig.dress, 6000);
    },
  ];
  function linger() {
    if (document.hidden) return;
    if (plans.length) return plans.pop()();
    if (rig.feeling !== "sleepy") return feel("sleepy", undefined, 60000);
    asleep = true;
    voice.say("asleep");
    feel("sleepy", undefined, 10 ** 8);
  }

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
    /** Answers what else is on its mind when you poke it. See `ticklish`. */
    set about(answer) {
      about = answer;
    },
    /** Your turn. A crab left waiting keeps itself busy, and then falls asleep. */
    wait() {
      clearTimeout(bored);
      relax();
      waiting = performance.now();
      plans = [...pastimes].sort(() => Math.random() - 0.5).slice(0, 5);
      const next = () => {
        bored = setTimeout(
          () => {
            linger();
            if (!asleep) next();
          },
          9000 + Math.random() * 11000,
        );
      };
      next();
    },
    poke() {
      if (peeking) {
        peeking = false;
        rig.watch();
        feel("shocked", "jump");
        return voice.say("caught", {}, { force: true });
      }
      if (!wake()) skin.poke();
    },
    leave() {
      clearTimeout(bored);
      clearTimeout(calmDown);
      skin.leave();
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
