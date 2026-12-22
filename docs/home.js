// The front page: the crab at the door of its casino.
import { critter } from "./crab.js";
import { play } from "./sound.js";
import { pick, script, talker } from "./talk.js";
import { $ } from "./ui.js";

/** Bring the crab to life while the front page is open. Returns the way out. */
export function welcome() {
  const door = $("doorman");
  const rig = critter(door.querySelector(".rig"), { mood: "smug" });
  const voice = talker(rig, door.querySelector(".bubble"));
  const lobby = $("lobby");
  let at;
  let calmDown;
  let pokes = 0;
  const feel = (mood, gesture) => {
    clearTimeout(calmDown);
    rig.mood(mood);
    if (gesture) rig.gesture(gesture);
    calmDown = setTimeout(() => rig.mood("smug"), 2600);
  };
  const greeting = setTimeout(() => {
    feel("happy", "bow");
    voice.say("door", {}, { force: true });
  }, 700);

  // It has something to say about every table you look at.
  lobby.onpointerover = lobby.onfocusin = (e) => {
    const tile = e.target.closest(".tile");
    if (tile === at) return;
    at = tile;
    rig.watch(tile);
    if (!tile) return;
    play("slide");
    const game = tile.hash.slice(1);
    clearTimeout(greeting);
    if (voice.say(`door${game[0].toUpperCase()}${game.slice(1)}`))
      feel(pick(["happy", "gloating", "suspicious"]), pick(["nod", "clack", "wink"]));
  };
  lobby.onpointerleave = () => {
    at = undefined;
    rig.watch();
  };
  door.querySelector(".poke").onclick = () => {
    const n = Math.min(pokes++, script.poke.length - 1);
    clearTimeout(greeting);
    play("poke");
    feel(n > 3 ? "angry" : "suspicious", n > 3 ? "slam" : "jump");
    voice.show(script.poke[n]);
  };
  return () => {
    clearTimeout(greeting);
    clearTimeout(calmDown);
    voice.hush();
    rig.remove();
    lobby.onpointerover = lobby.onpointerleave = lobby.onfocusin = null;
  };
}
