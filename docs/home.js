// The front page: the crab at the door of its casino.
import { seat } from "./croupier.js";
import { $ } from "./ui.js";

// What it puts on for each table.
const costumes = {
  duel: ["claw", "storm", "deep", "ghost"],
  maumau: ["cat"],
  tide: ["rain"],
  dive: ["captain"],
  draw: ["cowboy"],
  blackjack: ["cousin"],
  cribbage: ["knit"],
  hearthstone: ["mage", "warrior", "priest", "druid", "shaman", "paladin", "hunter", "rogue", "warlock"],
};
let greeted = false;

/** Bring the crab to life while the front page is open. Returns the way out. */
export function welcome() {
  const lobby = $("lobby");
  const crab = seat($("doorman"));
  crab.about = () => [["doorPoke", {}]];
  let at;
  let visits = 0;
  const greeting = setTimeout(() => {
    crab.feel("happy", "bow");
    if (!greeted) crab.say("door");
    greeted = true;
  }, 700);

  // It dresses for the table you look at.
  lobby.onpointerover = lobby.onfocusin = (e) => {
    const tile = e.target.closest(".tile");
    if (!tile || tile === at) return;
    at = tile;
    const wardrobe = costumes[tile.hash.slice(1)] ?? [];
    crab.rig.wear(wardrobe[visits++ % wardrobe.length]);
    crab.rig.watch(tile);
    crab.feel("happy", "nod", 1400);
  };
  lobby.onpointerleave = () => {
    at = undefined;
    crab.rig.dress();
    crab.rig.watch();
  };
  return () => {
    clearTimeout(greeting);
    crab.remove();
    lobby.onpointerover = lobby.onpointerleave = lobby.onfocusin = null;
  };
}
