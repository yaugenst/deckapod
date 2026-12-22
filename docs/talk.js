// The crab speaks. Every screen with a crab uses this to pick a line, show it
// in a bubble and move its mouth.
import { language } from "./text.js";
import * as english from "./voice/en.js";

// One script per language. Where a line is missing, the crab speaks English.
const voices = { de: () => import("./voice/de.js") };
const own = await voices[language]?.();
export const names = own?.names ?? english.names;
export const script = { ...english.lines, ...own?.lines };
export const pick = (list) => list[Math.floor(Math.random() * list.length)];

// Fill in a line, or refuse it while one of its words is missing.
function fill(line, words) {
  let whole = true;
  const text = line.replace(/\{(\w+)\}/g, (_, key) => {
    whole &&= words[key] !== undefined;
    return words[key];
  });
  // Some card names bring their own exclamation mark.
  return whole ? text.replace(/([!?])\./g, "$1") : undefined;
}

/** `rig` is the drawing and `bubble` the element that shows the words. */
export function talker(rig, bubble) {
  const used = {};
  let hush;
  let spoke = Number.NEGATIVE_INFINITY;

  // Go through every line of an occasion before one comes back.
  function choose(occasion, words) {
    used[occasion] ??= new Set();
    const fits = script[occasion].filter((line) => fill(line, words));
    let left = fits.filter((line) => !used[occasion].has(line));
    if (!left.length) {
      used[occasion].clear();
      left = fits;
    }
    const next = pick(left);
    used[occasion].add(next);
    return fill(next, words);
  }
  /** Show `text` whatever was said before. */
  function show(text, stay = 2400 + text.length * 52) {
    spoke = performance.now();
    clearTimeout(hush);
    bubble.textContent = text;
    bubble.classList.remove("up");
    void bubble.offsetWidth; // Restart the bubble's entrance.
    bubble.classList.add("up");
    rig.talk(Math.min(1500, 200 + text.length * 22));
    if (stay < Infinity) hush = setTimeout(() => bubble.classList.remove("up"), stay);
  }
  return {
    show,
    /** Say something that fits, unless it only just spoke. `before` goes first. */
    say(occasion, words = {}, { force = false, before = "" } = {}) {
      if (!script[occasion] || (!force && performance.now() - spoke < 3600)) return false;
      show(before + choose(occasion, words));
      return true;
    },
    hush() {
      clearTimeout(hush);
      bubble.classList.remove("up");
    },
  };
}
