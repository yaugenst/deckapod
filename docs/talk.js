// The crab speaks. Every screen with a crab uses this to pick a line, show it
// in a bubble and give it a voice.
import { speak } from "./sound.js";
import { language } from "./text.js";

// One script per language. Without its own, the crab speaks English.
const voices = { en: () => import("./voice/en.js"), de: () => import("./voice/de.js") };
export const { names, lines: script } = await (voices[language] ?? voices.en)();
export const pick = (list) => list[Math.floor(Math.random() * list.length)];

// Fill in a line, or refuse it while one of its words is missing.
function fill(line, words) {
  let whole = true;
  const text = line.replace(/\{(\w+)\}/g, (_, key) => {
    whole &&= words[key] !== undefined;
    return words[key];
  });
  return whole ? text : undefined;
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
    const loud = text === text.toUpperCase();
    rig.talk(Math.min(1500, 200 + text.length * 22));
    speak(text, loud ? 1.35 : 0.95);
    if (stay < Infinity) hush = setTimeout(() => bubble.classList.remove("up"), stay);
  }
  return {
    show,
    /** Say something that fits, unless it only just spoke. */
    say(occasion, words = {}, { force = false } = {}) {
      if (!script[occasion] || (!force && performance.now() - spoke < 3600)) return false;
      show(choose(occasion, words));
      return true;
    },
    hush() {
      clearTimeout(hush);
      bubble.classList.remove("up");
    },
  };
}
