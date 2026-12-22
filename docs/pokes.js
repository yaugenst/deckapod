// Poking the crab. Nothing here follows an order: how it takes a poke depends on
// how fast they come, what it is going through and how much it has put up with
// already. A few reactions are rare, and it remembers which ones you found.
import { play } from "./sound.js";
import { names, pick, script } from "./talk.js";
import { calm, sea } from "./water.js";

const store = "deckapod.pokes";
const HURRY = 1800; // Pokes closer than this belong together, in milliseconds.
const ODDS = 0.09; // How often a poke finds something rare.

const blank = { total: 0, pearls: 0, found: [] };
function remembered() {
  try {
    return { ...blank, ...JSON.parse(localStorage.getItem(store)) };
  } catch {
    return { ...blank };
  }
}

// A face and what the body does with it.
const flinches = [
  ["suspicious", "nod"],
  ["suspicious", "roll"],
  ["suspicious", "shrug"],
  ["angry", "slam"],
  ["angry", "clack"],
  ["shocked", "jump"],
  ["shocked", "cover"],
  ["worried", "hurt"],
  ["happy", "giggle"],
  ["happy", "clack"],
  ["gloating", "wink"],
  ["gloating", "bow"],
  ["calm", "sway"],
  ["sad", "shell"],
];

/**
 * `el` holds the crab. `about` answers what else is going on, as occasions with
 * their words, the most pressing first.
 */
export function ticklish(el, { rig, feel, say, about }) {
  let last = 0;
  let row = 0; // Pokes in quick succession.
  let visit = 0;
  let sulking = 0; // Pokes until it talks to you again.
  let recent = [];
  let outfit;
  const told = {}; // How often it has answered with each occasion on this visit.
  const left = ([occasion]) => (told[occasion] ?? 0) < script[occasion].length;

  function throwOut(what, ms) {
    const thing = document.createElement("span");
    thing.className = what;
    el.append(thing);
    setTimeout(() => thing.remove(), ms);
  }
  // It has these in it, but it doesn't show them to everyone.
  const rare = {
    pearl(memory) {
      memory.pearls++;
      throwOut("dropped pearl", 1500);
      feel("shocked", "hurt");
      return ["pokePearl", { n: memory.pearls }];
    },
    card() {
      throwOut("dropped", 1500);
      feel("shocked", "cover");
      return ["pokeCard"];
    },
    hats() {
      clearInterval(outfit);
      const all = [...rig.wardrobe].sort(() => Math.random() - 0.5);
      feel("shocked", undefined, 1600);
      outfit = setInterval(() => {
        const next = all.pop();
        if (next) return rig.wear(next);
        clearInterval(outfit);
        outfit = setTimeout(rig.dress, 5000);
      }, 140);
      return ["pokeHats"];
    },
    spin() {
      if (!calm.matches)
        el.querySelector(".rig").animate([{ rotate: "0deg" }, { rotate: "1080deg" }], {
          duration: 1500,
          easing: "cubic-bezier(.2,.7,.2,1)",
        });
      feel("shocked", undefined, 2600);
      return ["pokeSpin"];
    },
    party(memory) {
      sea.confetti();
      play("win");
      feel("happy", "dance", 3000);
      return ["pokeParty", { n: memory.total }];
    },
    lodger() {
      feel("angry", "cover");
      return ["pokeLodger", { name: pick(names) }];
    },
    home() {
      feel("sleepy", "shell", 3000);
      return ["pokeHome"];
    },
    faint() {
      feel("sad", "faint", 3200);
      return ["pokeFaint"];
    },
  };

  // Which words fit this poke, or none.
  function choose(memory) {
    if (row === 5 || row === 12 || row === 20) return ["pokeFast", { n: row }];
    if (row === 30) {
      sulking = 9;
      return ["pokeSulk"];
    }
    if (row > 5 && Math.random() < 0.7) return;
    if (visit === 1 && memory.total > 12) return ["pokeAgain", { n: memory.total - 1 }];
    if (memory.total % 50 === 0) return ["pokeCount", { n: memory.total }];
    // Once it has said it all, it only pulls faces.
    const now = about().filter(left);
    if (now.length && Math.random() < 0.55) return pick(now.slice(0, 3));
    return Math.random() < 0.75 && left(["poke"]) ? ["poke"] : undefined;
  }

  return {
    poke() {
      const now = performance.now();
      row = now - last < HURRY ? row + 1 : 1;
      last = now;
      visit++;
      const memory = remembered();
      memory.total++;
      let words;
      if (sulking) {
        // Not a word, until it can't stand the silence.
        feel("angry", "roll", 1600);
        words = --sulking ? undefined : ["pokeForgive"];
      } else if (visit > 2 && row < 5 && Math.random() < ODDS) {
        const fresh = Object.keys(rare).filter((k) => !memory.found.includes(k));
        const find = pick(fresh.length ? fresh : Object.keys(rare));
        words = rare[find](memory);
        if (fresh.length) memory.found.push(find);
        if (fresh.length === 1) {
          words = ["pokeAll"];
          rig.wear("crown");
        }
      } else {
        words = choose(memory);
        const way = pick(flinches.filter((w) => !recent.includes(w)));
        recent = [way, ...recent].slice(0, 6);
        feel(...way, 1800);
      }
      try {
        localStorage.setItem(store, JSON.stringify(memory));
      } catch {
        // Every poke is its first.
      }
      if (!words) return;
      const [occasion, facts = {}] = words;
      told[occasion] = (told[occasion] ?? 0) + 1;
      say(occasion, facts, { force: true });
    },
    leave: () => clearInterval(outfit),
  };
}
