// Drawings for cards, finds and signs. What the duels already draw comes from
// there.
import { drawing, eye, line } from "../duel/art.js";
import { glyph as old } from "../riptide/art.js";

const white = 'fill="none" stroke="#fff" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"';

const glyphs = {
  knife: `<path d="M58 6C38 10 22 24 14 38l12 12C40 42 54 26 58 6Z"/><path d="M50 14C40 20 30 29 24 38" ${white}/><path d="m12 36 16 16-6 6-16-16Z" opacity=".7"/><path d="M12 52 4 60" ${line} stroke-width="8"/>`,
  hose: `<path d="M32 10C12 10 6 26 12 38s26 14 32 4-2-20-12-18-8 14 0 14" ${line} stroke-width="7"/><path d="M32 10h16" ${line} stroke-width="7"/><path d="M46 3h12v14H46Z"/><path d="M14 48q2 8-3 12M54 26q5 8 2 12M42 52q6 3 8 8" ${line} stroke-width="3" opacity=".6"/>`,
  fists: `<path d="M4 22c0-6 5-10 11-10h16c5 0 8 3 8 8v14c0 7-5 11-12 11H15C8 45 4 40 4 34Z"/><path d="M12 12v12M20 12v12M28 12v12M39 26H22c-5 0-5 8 0 8h6" ${white}/><path d="M44 20l12-8M46 30h14M44 40l12 8" ${line} stroke-width="4"/>`,
  boot: `<path d="M16 5h24v28c10 2 20 7 20 16v5H12V37c4-8 5-20 4-32Z"/><path d="M12 54h48v6H12Z" opacity=".65"/><path d="M17 14h22M30 24h9M30 32h9" ${white}/><path d="M16 5h24v5H16Z" opacity=".5"/>`,
  nail: `<path d="M38 4l22 22-7 3L35 11Z"/><path d="m43 17 4 4L18 50 6 58l8-12Z"/><path d="M8 20l8 4M20 6l4 8M48 40l8 6" ${line} stroke-width="3" opacity=".6"/>`,
  biscuit: `<path d="M14 8q4-4 8 0t10 0 10 0 8 0q6 2 6 8-4 4 0 8t0 8 0 8 0 8q-2 8-8 8-4-4-8 0t-10 0-10 0-8 0q-6-2-6-8 4-4 0-8t0-8 0-8 0-8q2-6 8-8Z"/><path d="M22 22h.1M42 22h.1M32 32h.1M22 42h.1M42 42h.1" stroke="#fff" stroke-width="5.500" stroke-linecap="round"/><path d="M56 6 42 4l4 10 12 4Z" fill="#fff6e6"/>`,
  barnacles: `<path d="M3 56 12 32h14l9 24ZM30 56l9-34h12l10 34Z"/><path d="M12 30 18 8h12l6 20-8 4Z" opacity=".75"/><ellipse cx="19" cy="32" rx="7" ry="3.500" fill="#132f33"/><ellipse cx="45" cy="22" rx="6" ry="3" fill="#132f33"/><ellipse cx="24" cy="8" rx="6" ry="3" fill="#132f33"/><path d="M15 38l-3 14M23 38l3 14M42 28l-3 24M49 28l3 24" ${white} opacity=".7"/>`,
  bucket: `<path d="M8 24h48l-7 34H15Z"/><path d="M8 24C10 4 54 4 56 24" ${line} stroke-width="4"/><path d="M6 20h52v8H6Z" opacity=".75"/><path d="M14 40q6-5 12 0t12 0 12 0" ${white} stroke-width="3"/><path d="M4 46q-3 5 0 8 3-3 0-8ZM60 46q-3 5 0 8 3-3 0-8Z"/>`,
  whirl: `<path d="M58 22C48 6 20 6 14 22s10 24 22 20 12-18 2-18-10 10-2 10" ${line} stroke-width="6"/><path d="M8 40c4 16 28 22 44 12M4 28C2 12 14 4 24 3" ${line} stroke-width="4" opacity=".6"/>`,
  hatch: `<circle cx="32" cy="32" r="27"/><circle cx="32" cy="32" r="19" fill="none" stroke="#fff" stroke-width="2.400" opacity=".7"/><path d="M32 17v30M17 32h30" stroke="#fff" stroke-width="5" stroke-linecap="round"/><circle cx="32" cy="32" r="10" fill="none" stroke="#fff" stroke-width="4"/><path d="M32 8h.1M32 56h.1M8 32h.1M56 32h.1" stroke="#fff" stroke-width="4" stroke-linecap="round"/>`,
  leech: `<path d="M8 50C4 38 12 30 22 32s16 8 22 0 0-18 8-24 12 4 9 14c-3 12-8 28-22 34S12 60 8 50Z"/><path d="M20 38q8 8 18 4M46 40q6-8 8-18" ${white}/>${eye(16, 42, 3)}${eye(22, 47, 3)}<path d="M8 48q-6 0-5 7M10 53q-4 2-2 7" ${line} stroke-width="3"/>`,
  stone: `<path d="M6 44 14 20 34 8l20 12 6 22-14 14H18Z"/><path d="M14 20l16 8 24-8M30 28l-4 28M30 28l22 20" ${white} opacity=".8"/>`,
  bell: `<path d="M12 48C18 40 14 14 32 12s14 28 20 36Z"/><path d="M8 46h48v8H8Z"/><path d="M26 54h12c0 8-12 8-12 0Z" opacity=".7"/><circle cx="32" cy="8" r="4.500" ${line}/><path d="M23 24q-1 10-4 18" ${white} stroke-width="3"/><path d="M4 26q-3 8 0 14M60 26q3 8 0 14" ${line} stroke-width="3" opacity=".6"/>`,
  mine: `<circle cx="32" cy="34" r="19"/><path d="M32 15V5M18 20l-8-8M46 20l8-8M13 34H3M51 34h10M18 48l-8 8M46 48l8 8M32 53v9" ${line} stroke-width="6"/><circle cx="26" cy="28" r="5" fill="#fff" opacity=".8"/><path d="M36 40l6-6M38 46l8-8" ${white}/>`,
  engine: `<path d="M12 22h30v-8h8v8h8v24h-8v8H16v-8h-4Z"/><path d="M4 28h8v14H4ZM22 8h12v14H22Z" opacity=".7"/><circle cx="33" cy="37" r="9" fill="#fff" opacity=".9"/><path d="M33 37l5-5" stroke="#132f33" stroke-width="3" stroke-linecap="round"/><path d="M18 4q4-4 8 0M34 4q4-4 8 0" ${line} stroke-width="3" opacity=".6"/>`,
  silt: `<path d="M2 56C10 40 20 44 26 34s14-6 18 4 12 4 18 18Z"/><circle cx="16" cy="26" r="4" opacity=".7"/><circle cx="34" cy="16" r="5" opacity=".5"/><circle cx="50" cy="24" r="3.500" opacity=".7"/><circle cx="22" cy="10" r="2.500" opacity=".5"/><path d="M18 50h.1M30 46h.1M42 52h.1M36 40h.1" stroke="#fff" stroke-width="4" stroke-linecap="round" opacity=".7"/>`,
  blot: `<path d="M32 6c8 0 8 8 16 9s12 8 8 15 6 10 0 16-12 0-17 6-14 6-17-1-14 0-17-7 5-9 2-15 1-13 9-13 8-10 16-10Z"/><circle cx="8" cy="12" r="3.500"/><circle cx="56" cy="56" r="4"/>${eye(25, 28, 4.5)}${eye(39, 28, 4.5)}<path d="M26 41q6-5 12 0" ${white}/>`,
  note: `<path d="M24 46V12l30-8v34" ${line} stroke-width="5"/><path d="M24 12l30-8v9l-30 8Z"/><ellipse cx="16" cy="47" rx="10" ry="8"/><ellipse cx="46" cy="39" rx="10" ry="8"/><path d="M6 20q-4 6 0 12M58 46q4 6 0 12" ${line} stroke-width="3" opacity=".6"/>`,
  duck: `<path d="M8 40c-2-6 4-8 10-6 6 1 10 0 10-4-8-10-2-24 11-24 12 0 18 10 14 20-2 6-2 8 0 12 6 12-4 20-20 20C18 58 10 50 8 40Z"/><path d="m51 14 11 2q-1 7-11 6Z" fill="#ff7a3c"/>${eye(43, 16, 3.4)}<path d="M20 44q10 8 20-2" ${white} stroke-width="3"/>`,
  compass: `<circle cx="32" cy="35" r="24"/><circle cx="32" cy="35" r="17" fill="#fff" opacity=".9"/><path d="M41 24 35 38l-6-6Z" fill="#e23c35"/><path d="M23 46l6-14 6 6Z" fill="#132f33"/><path d="M27 4h10v8H27Z"/><path d="M12 50l8 8" ${white} stroke-width="3"/>`,
  sponge: `<path d="M14 12C22 4 44 4 52 12c8 8 6 34 0 42-8 6-32 6-40 0-6-10-6-34 2-42Z"/><path d="M22 20h.1M36 16h.1M46 26h.1M28 32h.1M18 42h.1M40 40h.1M30 48h.1" stroke="#fff" stroke-width="6" stroke-linecap="round" opacity=".8"/>`,
  snorkel: `<path d="M6 26h36c4 0 6 3 6 8 0 8-6 14-14 14-5 0-6-6-10-6s-5 6-10 6C8 48 4 42 4 34c0-5 0-8 2-8Z"/><path d="M12 32h10v6H12ZM28 32h12v6H28Z" fill="#fff" opacity=".85"/><path d="M56 6v38c0 10-10 14-18 12" ${line} stroke-width="6"/><path d="M52 4h8v8h-8Z"/>`,
  tooth: `<path d="M12 8h40C52 30 44 48 26 60c4-10 2-18-4-26S12 20 12 8Z"/><path d="M12 8h40v8H12Z" opacity=".6"/><path d="M42 20q-2 14-10 24" ${white} stroke-width="3"/>`,
  card: `<rect x="5" y="14" width="54" height="38" rx="6"/><path d="M5 22h54v8H5Z" fill="#132f33" opacity=".55"/><path d="M13 40h.1M23 40h.1M33 40h.1M43 40h.1" stroke="#fff" stroke-width="6" stroke-linecap="round"/>`,
  chair: `<path d="M8 6 40 42" ${line} stroke-width="6"/><path d="M12 8 42 40l14 2M20 58 44 28M52 58 34 38" ${line} stroke-width="4.500"/><path d="M12 6 8 10l30 34 6-4Z" opacity=".5"/><path d="M34 42h22v6H34Z"/><path d="M17 15l5 5M26 25l5 5" stroke="#fff" stroke-width="4"/>`,
  wheel: `<path d="M32 2v60M2 32h60M11 11l42 42M53 11 11 53" ${line} stroke-width="5"/><circle cx="32" cy="32" r="18" ${line} stroke-width="7"/><circle cx="32" cy="32" r="6"/><circle cx="32" cy="32" r="2" fill="#fff"/>`,
  magnet: `<path d="M8 8h16v24c0 10 16 10 16 0V8h16v24c0 32-48 32-48 0Z"/><path d="M8 8h16v11H8ZM40 8h16v11H40Z" fill="#fff" opacity=".85"/><path d="M20 58l-4 5M32 58v6M44 58l4 5" ${line} stroke-width="3" opacity=".6"/>`,
  eyeball: `<circle cx="32" cy="32" r="26"/><circle cx="32" cy="32" r="22" fill="#fff"/><circle cx="36" cy="30" r="12"/><circle cx="37" cy="30" r="5.500" fill="#132f33"/><circle cx="41" cy="25" r="2.500" fill="#fff"/><path d="M12 28q5 1 8 5M14 42q6-3 10-1" fill="none" stroke="#e23c35" stroke-width="2"/>`,
  ladder: `<path d="M18 2C14 20 22 40 16 62M46 2c-4 18 4 38-2 60" ${line} stroke-width="5"/><path d="M14 10h34v7H14ZM16 25h34v7H16ZM15 40h34v7H15Z"/>`,
  tank: `<path d="M12 22c0-14 18-14 18 0v36H12ZM34 22c0-14 18-14 18 0v36H34Z"/><path d="M8 30h48v7H8ZM8 46h48v6H8Z" opacity=".6"/><path d="M21 10V4h22v6" ${line} stroke-width="4"/><path d="M17 24v4M39 24v4" ${white} stroke-width="3"/>`,
  // Signs
  sword: `<path d="M60 4 46 8 22 34l8 8 26-24Z"/><path d="M52 12 28 37" ${white}/><path d="M12 32l20 20" ${line} stroke-width="6"/><path d="M20 44 6 58" ${line} stroke-width="8"/>`,
  shield: `<path d="M32 4 56 12v18c0 16-10 25-24 30C18 55 8 46 8 30V12Z"/><path d="M32 12v40" stroke="#fff" stroke-width="3" opacity=".5"/>`,
  up: `<path d="M32 4 58 32H44v26H20V32H6Z"/>`,
  down: `<path d="M32 60 6 32h14V6h24v26h14Z"/>`,
  target: `<circle cx="32" cy="32" r="22" ${line} stroke-width="6"/><circle cx="32" cy="32" r="8"/><path d="M32 2v14M32 48v14M2 32h14M48 32h14" ${line} stroke-width="5"/>`,
  drop: `<path d="M32 4c12 16 20 26 20 36a20 20 0 0 1-40 0C12 30 20 20 32 4Z"/><path d="M22 40q1 9 10 11" ${white} stroke-width="3.500"/>`,
  moon: `<path d="M40 6C22 8 10 20 10 35s12 25 26 23c10-1 17-7 20-15-22 6-36-14-16-37Z"/><path d="M42 14h12L42 28h12" ${line} stroke-width="4"/>`,
  echo: `<path d="M8 24h12l14-12v40L20 40H8Z"/><path d="M42 22q8 10 0 20M50 14q14 18 0 36" ${line} stroke-width="5"/>`,
};

export const glyph = (name) => (glyphs[name] ? drawing(glyphs[name]) : old(name));

/** What stands for each status, and its color. */
export const signs = {
  might: ["fists", "#ff7a4a"],
  rush: ["bolt", "#ffb43a"],
  grip: ["hook", "#6fb7ff"],
  exposed: ["target", "#ff5a7a"],
  weary: ["moon", "#a58be0"],
  leaky: ["drop", "#5fb8d8"],
  venom: ["skull", "#7fd04a"],
  spines: ["urchin", "#d9a2ff"],
  crust: ["barnacles", "#d9cdb4"],
  slips: ["bubbles", "#a8f0ff"],
  anchored: ["anchor", "#cfd8dc"],
  echo: ["echo", "#ffd35a"],
};
/** The kinds of rooms. */
export const rooms = {
  fight: ["sword", "#ff8a5c"],
  brute: ["skull", "#e0463c"],
  pocket: ["bubbles", "#8fe8ff"],
  trader: ["coin", "#ffc247"],
  deal: ["claw", "#ff6a4a"],
  chest: ["chest", "#e0a050"],
};

// The wreck behind a room, darker the deeper it lies: the deck, the cabins and
// the hold. All of it is silhouette, so that whoever stands before it stands out.
const behind = [
  `<path d="M0 300V214q90-20 180-10V60l14-4v150q150 8 300 34V96l12-4v150q180 34 360 26 80-4 134-20v72Z"/>
   <path d="M122 92 186 70l70 24M440 128l60-20 62 22" fill="none" stroke-width="9"/>
   <path d="M187 62 40 208M187 62l130 158M499 98 392 232M499 98l130 160" fill="none" stroke-width="2.500"/>
   <path d="M196 96c40 6 70 30 74 74-26-10-52-12-74-8ZM508 126c34 4 60 24 64 62-22-8-44-10-64-6Z" opacity=".7"/>
   <path d="M620 270v-54M668 276v-54M716 278v-54M764 276v-54M812 272v-54M600 222q110 18 226 0" fill="none" stroke-width="8"/>`,
  `<path d="M0 0h1000v300H0ZM84 60v170h92V60ZM286 74a52 52 0 1 0 .1 0ZM466 74a52 52 0 1 0 .1 0ZM646 74a52 52 0 1 0 .1 0ZM812 50v190h104V50Z" fill-rule="evenodd"/>
   <path d="M0 34h1000M0 262h1000" fill="none" stroke-width="10" opacity=".6"/>
   <path d="M286 74v104M234 126h104M466 74v104M414 126h104M646 74v104M594 126h104" fill="none" stroke-width="7"/>
   <path d="M84 150h92M130 60v170M812 146h104M864 50v190" fill="none" stroke-width="8"/>`,
  `<path d="M0 0h1000v36Q500 92 0 36Z"/>
   <path d="M60 26q-34 140 16 274M220 48q-26 130 8 252M390 58q-12 130 2 242M560 60q8 130 0 240M730 52q26 130-6 248M900 34q40 130-12 266" fill="none" stroke-width="24"/>
   <path d="M0 300v-46q60-26 120-8 40-40 100-20 60-30 110 6 70-26 130 4 70-34 140-2 60-28 120 4 60-34 130 0 80-30 150 14v48Z"/>
   <path d="M452 232h70v-44h-70ZM470 188v-30h34v30M620 236l14-54h34l14 54Z" opacity=".85"/>`,
];
export const wreck = (depth) =>
  `<svg class="dd-wreck" viewBox="0 0 1000 300" preserveAspectRatio="xMidYMax slice" aria-hidden="true"><g fill="currentColor" stroke="currentColor" stroke-width="0" stroke-linecap="round" stroke-linejoin="round">${behind[depth]}</g></svg>`;
