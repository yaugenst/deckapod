// The crab, alive. One drawing with loose parts: springs pull every part
// towards the current mood, so a change of heart never looks like a cut.
const INK = "#00282a";
const CORAL = "#ff4b33";
const SHADE = "#d9331f";
const CREAM = "#feead1";
const calm = matchMedia("(prefers-reduced-motion: reduce)");
const clamp = (x, a, b) => Math.min(b, Math.max(a, x));

// Every loose part, at rest. Angles are in degrees, lengths in drawing units,
// and the drawing is about 1500 units wide.
const REST = {
  lidL: 0.34, // How far the upper lids are down, from 0 to 1.
  lidR: 0.34,
  slant: 5, // Lids slope down towards the nose. Negative looks sad.
  low: 0, // Lower lids. High and happy, or suspicious together with the lids.
  pupil: 1,
  gaze: 1, // How closely the eyes follow what they watch.
  stalkL: 0, // Eyes up or down.
  stalkR: 0,
  smile: 0.75, // From −1, a frown, to 1.
  smirk: 0.5, // Lifts one corner of the mouth.
  open: 0,
  wide: 1,
  clawL: 0, // Claws up.
  clawR: 0,
  inL: 0, // Claws towards the middle.
  inR: 0,
  turnL: 0,
  turnR: 0,
  gapL: 24, // Half the angle between the jaws of a claw.
  gapR: 24,
  y: 0,
  lean: 0,
  squash: 0,
  hold: 0, // How far the cards are tucked away.
  blush: 0,
  sweat: 0,
};
const MOODS = {
  smug: {},
  calm: { lidL: 0.22, lidR: 0.22, slant: 2, smile: 0.5, smirk: 0.2 },
  watching: { lidL: 0.12, lidR: 0.12, slant: 0, smile: 0.2, smirk: 0.1, stalkL: 14, stalkR: 14 },
  thinking: {
    lidL: 0.5,
    lidR: 0.18,
    slant: 6,
    smile: -0.1,
    smirk: -0.4,
    wide: 0.6,
    turnL: -10,
    clawL: 60,
    lean: -2,
    gaze: 0.2,
  },
  happy: { lidL: 0.05, lidR: 0.05, low: 0.42, smile: 1, smirk: 0, open: 0.55, wide: 1.15, y: -14, blush: 1 },
  gloating: {
    lidL: 0.46,
    lidR: 0.46,
    slant: 12,
    low: 0.2,
    smile: 1,
    smirk: 0.7,
    open: 0.25,
    wide: 1.3,
    clawL: 110,
    clawR: 110,
    turnL: -14,
    turnR: -14,
    gapL: 34,
    gapR: 34,
  },
  worried: {
    lidL: 0.1,
    lidR: 0.1,
    slant: -13,
    smile: -0.55,
    smirk: 0,
    wide: 0.75,
    pupil: 0.72,
    sweat: 1,
    gapL: 10,
    gapR: 10,
    y: 12,
    hold: -20,
  },
  shocked: {
    lidL: 0,
    lidR: 0,
    slant: 0,
    smile: -0.2,
    smirk: 0,
    open: 1,
    wide: 0.6,
    pupil: 0.5,
    stalkL: 58,
    stalkR: 58,
    gapL: 40,
    gapR: 40,
    clawL: 60,
    clawR: 60,
    y: -10,
  },
  angry: {
    lidL: 0.42,
    lidR: 0.42,
    slant: 21,
    low: 0.16,
    smile: -0.85,
    smirk: 0,
    open: 0.18,
    wide: 1.1,
    pupil: 0.8,
    gapL: 6,
    gapR: 6,
    clawL: 30,
    clawR: 30,
    turnL: 12,
    turnR: 12,
    blush: 1,
  },
  sad: {
    lidL: 0.4,
    lidR: 0.4,
    slant: -20,
    smile: -0.8,
    smirk: 0,
    wide: 0.7,
    stalkL: -26,
    stalkR: -26,
    gapL: 5,
    gapR: 5,
    y: 34,
    squash: 0.05,
    hold: 40,
  },
  suspicious: {
    lidL: 0.52,
    lidR: 0.3,
    slant: 8,
    low: 0.26,
    smile: -0.15,
    smirk: -0.3,
    wide: 0.7,
    stalkL: -6,
    stalkR: 22,
    lean: 3,
  },
  sleepy: {
    lidL: 0.78,
    lidR: 0.7,
    slant: -3,
    smile: 0.1,
    smirk: 0,
    stalkL: -20,
    stalkR: -14,
    gapL: 8,
    gapR: 8,
    y: 16,
  },
};
// Gestures play on top of a mood: a list of [milliseconds, changes].
const GESTURES = {
  nod: [
    [140, { y: 26, lidL: 0.3, lidR: 0.3 }],
    [140, { y: -8 }],
    [160, {}],
  ],
  shrug: [
    [240, { clawL: 90, clawR: 90, turnL: -34, turnR: -34, y: -8 }],
    [320, { clawL: 90, clawR: 90, turnL: -34, turnR: -34 }],
    [200, {}],
  ],
  clack: [
    [70, { gapL: 2, gapR: 2 }],
    [90, { gapL: 40, gapR: 40 }],
    [70, { gapL: 2, gapR: 2 }],
    [90, { gapL: 40, gapR: 40 }],
    [80, {}],
  ],
  slam: [
    [170, { clawL: 210, clawR: 210, y: -40 }],
    [90, { clawL: -40, clawR: -40, y: 44, squash: 0.12 }],
    [260, {}],
  ],
  play: [
    [150, { clawR: 150, turnR: -20, gapR: 4, lean: 3 }],
    [150, { clawR: -110, turnR: 18, gapR: 42, lean: -3, y: 16 }],
    [220, {}],
  ],
  hurt: [
    [90, { y: 34, squash: 0.16, lidL: 0.9, lidR: 0.9, open: 0.7, clawL: 60, clawR: 60 }],
    [240, { y: -12, lidL: 0.7, lidR: 0.7, open: 0.3 }],
    [160, {}],
  ],
  jump: [
    [120, { y: 30, squash: 0.14 }],
    [170, { y: -120, squash: -0.12, clawL: 160, clawR: 160 }],
    [150, { y: 20, squash: 0.1 }],
    [160, {}],
  ],
  wink: [
    [160, { lidR: 1, smirk: 1 }],
    [180, { lidR: 1, smirk: 1 }],
    [100, {}],
  ],
  roll: [
    [200, { gy: -1.4, gx: -0.8 }],
    [180, { gy: -1.4, gx: 0.8 }],
    [160, {}],
  ],
  dance: Array.from({ length: 9 }, (_, i) => [
    230,
    i < 8
      ? {
          lean: i % 2 ? 9 : -9,
          y: i % 2 ? -46 : -20,
          clawL: i % 2 ? 200 : 20,
          clawR: i % 2 ? 20 : 200,
          gapL: i % 2 ? 44 : 4,
          gapR: i % 2 ? 4 : 44,
        }
      : {},
  ]),
  // Over the edge of the table, at your cards.
  peek: [
    [500, { stalkL: 120, stalkR: 120, gy: 1, lidL: 0.2, lidR: 0.2, low: 0.2, lean: 4, gaze: 1.1 }],
    [900, { stalkL: 150, stalkR: 170, gy: 1, gx: -0.7, lidL: 0.25, lidR: 0.25, low: 0.25, lean: 7 }],
    [900, { stalkL: 170, stalkR: 150, gy: 1, gx: 0.7, lidL: 0.25, lidR: 0.25, low: 0.25, lean: -5 }],
    [500, {}],
  ],
  // Both claws over the eyes.
  cover: [
    [220, { clawL: 305, clawR: 305, inL: 290, inR: 290, turnL: -40, turnR: -40, y: 20 }],
    [700, { clawL: 305, clawR: 305, inL: 290, inR: 290, turnL: -40, turnR: -40, y: 24 }],
    [260, { clawL: 230, clawR: 305, inL: 180, inR: 290, turnL: -30, turnR: -40, lidL: 0 }],
    [240, {}],
  ],
  bow: [
    [260, { y: 60, squash: 0.12, lidL: 0.9, lidR: 0.9, clawR: 120, inR: 240, turnR: -20 }],
    [420, { y: 64, squash: 0.13, lidL: 0.9, lidR: 0.9, clawR: 120, inR: 240, turnR: -20 }],
    [200, { y: -14 }],
    [160, {}],
  ],
  sway: Array.from({ length: 7 }, (_, i) => [
    420,
    i < 6 ? { lean: i % 2 ? 6 : -6, open: 0.3, wide: 0.5, gx: i % 2 ? 0.9 : -0.9, gy: -0.9 } : {},
  ]),
  faint: [
    [160, { y: -30, stalkL: 70, stalkR: 70, open: 1, clawL: 190, clawR: 190 }],
    [420, { y: -20, stalkL: 70, stalkR: 70, open: 1, clawL: 220, clawR: 160 }],
    [
      260,
      { y: 130, squash: 0.3, lean: -8, stalkL: -40, stalkR: -30, lidL: 1, lidR: 1, clawL: -20, clawR: -20 },
    ],
    [1300, { y: 120, squash: 0.26, lean: -8, stalkL: -40, stalkR: -30, lidL: 1, lidR: 1 }],
    [400, {}],
  ],
  // Nobody home.
  shell: [
    [200, { stalkL: -90, stalkR: -90, lidL: 1, lidR: 1, clawL: -60, clawR: -60, y: 70, squash: 0.2 }],
    [1300, { stalkL: -90, stalkR: -90, lidL: 1, lidR: 1, clawL: -60, clawR: -60, y: 70, squash: 0.2 }],
    [300, { stalkL: 20, stalkR: -90, lidL: 0.3, lidR: 1, clawL: -60, clawR: -60, y: 60, squash: 0.16 }],
    [
      900,
      { stalkL: 40, stalkR: -90, lidL: 0.2, lidR: 1, gx: 0.8, clawL: -60, clawR: -60, y: 56, squash: 0.15 },
    ],
    [260, {}],
  ],
  giggle: Array.from({ length: 7 }, (_, i) => [
    90,
    i < 6 ? { y: i % 2 ? -20 : 14, lean: i % 2 ? 3 : -3, lidL: 0.75, lidR: 0.75, open: 0.6, smile: 1 } : {},
  ]),
  lick: [
    [160, { open: 0.5, smile: 1 }],
    [240, { open: 0.2, smirk: 1 }],
    [120, {}],
  ],
};

// Hats sit between the eyes. Each deck brings its own.
const line = `stroke="${INK}" stroke-width="20" stroke-linejoin="round" stroke-linecap="round"`;
const HATS = {
  crown: `<path ${line} fill="#ffc83d" d="M616 268 590 104 684 178 768 64 852 178 946 104 920 268Z"/><g ${line} stroke-width="12"><circle cx="590" cy="98" r="20" fill="#ff7a5c"/><circle cx="768" cy="56" r="22" fill="#7fd6e8"/><circle cx="946" cy="98" r="20" fill="#ff7a5c"/></g><path d="M640 232h256" stroke="#c98a12" stroke-width="16" stroke-linecap="round"/>`,
  claw: `<path ${line} fill="#12494c" d="M560 268C600 150 660 176 700 116 740 60 796 60 836 116 876 176 936 150 976 268 860 226 676 226 560 268Z"/><path d="M610 244C700 212 836 212 926 244" fill="none" stroke="#f3b545" stroke-width="16" stroke-linecap="round"/><g fill="${CREAM}"><circle cx="768" cy="146" r="30"/><rect x="750" y="164" width="36" height="24" rx="6"/></g><g fill="${INK}"><circle cx="757" cy="146" r="7"/><circle cx="779" cy="146" r="7"/></g>`,
  storm: `<path ${line} fill="#34539e" d="M640 262C690 190 706 70 800-34 812 70 846 190 896 262 820 240 716 240 640 262Z"/><path ${line} fill="#27407e" d="M580 276C680 226 856 226 956 276 880 300 656 300 580 276Z"/><path fill="#ffd35a" d="M792 74 742 158h34l-18 62 62-88h-36Z"/>`,
  deep: `<path ${line} fill="#1b8a78" d="M640 268C640 170 700 128 768 128S896 170 896 268C850 250 686 250 640 268Z"/><g ${line} stroke-width="14" fill="#8fd8c3"><circle cx="706" cy="206" r="24"/><circle cx="800" cy="176" r="32"/><circle cx="852" cy="226" r="20"/></g><g fill="${INK}"><circle cx="706" cy="206" r="8"/><circle cx="800" cy="176" r="12"/><circle cx="852" cy="226" r="6"/></g><path ${line} stroke-width="18" fill="none" stroke="#f49a6b" d="M742 126V60M742 92l-30-30M742 84l26-34"/>`,
  ghost: `<path ${line} fill="#5b4a86" d="M600 262C640 236 660 200 664 92H872C876 200 896 236 936 262 850 236 686 236 600 262Z"/><path d="M664 200C730 184 806 184 872 200" fill="none" stroke="#c7f3df" stroke-width="22"/><g ${line} stroke-width="12"><rect x="744" y="168" width="48" height="44" rx="6" fill="#f3b545"/></g><path d="M700 120q20 14 40 0" stroke="#fff" stroke-width="8" fill="none" opacity=".35"/>`,
  cat: `<path ${line} fill="#f3a23c" d="M352 372 356 150Q360 124 384 138L548 306Z"/><path fill="#ff9d86" d="M394 312 396 206 476 292Z"/><path ${line} fill="#f3a23c" d="M1184 372 1180 150Q1176 124 1152 138L988 306Z"/><path fill="#ff9d86" d="M1142 312 1140 206 1060 292Z"/>`,
  cowboy: `<path ${line} fill="#b9763d" d="M632 262C650 130 646 -10 698 -36 732 -50 746 -10 768 -10S804 -50 838 -36C890 -10 886 130 904 262Z"/><path d="M640 206C720 232 816 232 896 206" fill="none" stroke="#5e2f1b" stroke-width="34"/><path fill="#ffd35a" stroke="${INK}" stroke-width="8" d="m768 150 13 26 29 4-21 20 5 29-26-14-26 14 5-29-21-20 29-4Z"/><path ${line} fill="#a5632f" d="M352 150C420 236 560 262 768 262S1116 236 1184 150C1196 270 980 318 768 318S340 270 352 150Z"/>`,
  cousin: `<path ${line} fill="#0f5c47" d="M612 262C640 190 700 164 768 164S896 190 924 262Z"/><path ${line} fill="#3fbf82" d="M560 262C660 214 876 214 976 262 960 330 576 330 560 262Z"/><path d="M620 262C700 238 836 238 916 262" fill="none" stroke="#c8f7dc" stroke-width="12" stroke-linecap="round" opacity=".7"/>`,
  knit: `<path ${line} fill="#7d5fc7" d="M628 268C628 140 690 84 768 84S908 140 908 268Z"/><g fill="none" stroke="#feead1" stroke-width="16" stroke-linecap="round" stroke-linejoin="round"><path d="M646 190l26-24 26 24 26-24 26 24 26-24 26 24 26-24 26 24 26-24"/></g><rect ${line} x="606" y="226" width="324" height="64" rx="30" fill="#feead1"/><path d="M660 240v36M714 240v36M768 240v36M822 240v36M876 240v36" stroke="#d9b98f" stroke-width="10" stroke-linecap="round"/><circle ${line} cx="768" cy="66" r="44" fill="#feead1"/>`,
};

// What goes with some hats, worn on the face.
const MASKS = {
  cat: `<g fill="none" stroke="${INK}" stroke-width="10" stroke-linecap="round"><path d="M590 372 470 348M588 398 462 402M592 424 476 454M946 372l120-24M948 398l126 4M944 424l116 30"/></g><path fill="${INK}" d="M744 306h48q8 0 3 7l-21 26q-6 7-12 0l-21-26q-5-7 3-7Z"/>`,
  cousin: `<path fill="#4a2413" stroke="${INK}" stroke-width="12" stroke-linejoin="round" d="M768 322C742 288 690 292 660 322 640 342 616 344 594 330 604 382 700 392 768 344 836 392 932 382 942 330 920 344 896 342 876 322 846 292 794 288 768 322Z"/><g ${line} stroke-width="14" fill="#c52c19"><path d="M768 560 690 516V604ZM768 560 846 516V604Z"/><circle cx="768" cy="560" r="18"/></g>`,
};

const LEG = [
  ["M243 652 120 692Q104 712 138 736L266 704Z", "M108 704C60 747 34 800 34 852 70 802 110 772 138 738Z"],
  ["M286 712 192 765Q176 792 212 804L342 744Z", "M178 795C135 842 112 892 114 943 150 892 190 862 211 822Z"],
  ["M352 752 298 812Q290 838 330 848L432 770Z", "M289 842C250 882 238 926 246 972 280 930 312 902 323 858Z"],
  ["M474 772 424 836Q420 862 460 872L536 800Z", "M420 870C393 902 391 942 403 982 430 942 456 922 465 882Z"],
];
const eye = (id, side, x) => `<g data-p="eye${side}">
  <path d="M${x === 576 ? 598 : 932} 300V206" stroke="${INK}" stroke-width="72" data-p="stem${side}"/>
  <path d="M${x === 576 ? 598 : 932} 300V206" stroke="${CORAL}" stroke-width="34" data-p="stalk${side}"/>
  <g data-p="ball${side}"><circle cx="${x}" cy="133" r="104" fill="${INK}"/><circle cx="${x}" cy="133" r="84" fill="${CREAM}"/>
    <g clip-path="url(#${id}-eye${side})"><g data-p="look${side}"><circle cx="${x}" cy="133" r="44" fill="${INK}"/><circle cx="${x + 15}" cy="117" r="13" fill="#fff"/></g>
      <g data-p="lid${side}"><rect x="${x - 170}" y="-160" width="340" height="210" fill="${CORAL}"/><rect x="${x - 170}" y="40" width="340" height="19" fill="${INK}"/></g>
      <g data-p="low${side}"><rect x="${x - 170}" y="222" width="340" height="180" fill="${CORAL}"/><rect x="${x - 170}" y="212" width="340" height="17" fill="${INK}"/></g></g></g></g>`;
const claw = (
  side,
) => `<g data-p="claw${side}"><path data-p="jaw${side}" fill="${CORAL}" ${line} stroke-width="24"/>
  <path data-p="shine${side}" fill="none" stroke="#ff8a70" stroke-width="16" stroke-linecap="round"/></g>`;

// A clip that sits in a hidden part of the page clips nothing, so every crab
// needs its own.
let drawn = 0;
function drawing() {
  const id = `crab${drawn++}`;
  const legs = LEG.map(
    ([a, b], i) =>
      `<g data-leg="${i}"><path d="${a}" fill="${SHADE}" ${line}/><path d="${b}" fill="${CORAL}" ${line}/></g>`,
  ).join("");
  return `<svg viewBox="0 0 1536 1024" aria-hidden="true" class="critter"><defs>
      <clipPath id="${id}-eyeL"><circle cx="576" cy="133" r="84"/></clipPath><clipPath id="${id}-eyeR"><circle cx="954" cy="133" r="84"/></clipPath></defs>
    <g data-p="legsL">${legs}</g><g transform="translate(1536 0) scale(-1 1)"><g data-p="legsR">${legs}</g></g>
    <g data-p="all"><path data-p="armL" fill="none" stroke="${INK}" stroke-width="86" stroke-linecap="round"/><path data-p="armR" fill="none" stroke="${INK}" stroke-width="86" stroke-linecap="round"/>
      <path data-p="fleshL" fill="none" stroke="${CORAL}" stroke-width="44" stroke-linecap="round"/><path data-p="fleshR" fill="none" stroke="${CORAL}" stroke-width="44" stroke-linecap="round"/>
      <g data-p="hat" transform="translate(0 -14)"></g>
      ${eye(id, "L", 576)}${eye(id, "R", 954)}
      <path fill="${CORAL}" ${line} stroke-width="24" d="M315 364C370 346 410 315 455 298 560 280 680 281 768 268 856 281 976 280 1081 298 1126 315 1166 346 1221 364 1206 384 1190 388 1165 388 1180 404 1195 414 1220 424 1206 440 1192 442 1174 440 1196 454 1212 470 1212 500 1212 700 1010 828 768 828S324 700 324 500C324 470 340 454 362 440 344 442 330 440 316 424 341 414 356 404 371 388 346 388 330 384 315 364Z"/>
      <path fill="none" stroke="#ff8a70" stroke-width="16" stroke-linecap="round" d="M470 330C560 312 640 312 700 304"/>
      <g fill="${INK}"><circle cx="461" cy="375" r="11"/><circle cx="509" cy="352" r="11"/><circle cx="1022" cy="352" r="11"/><circle cx="1069" cy="375" r="11"/></g>
      <g data-p="blush" fill="#ff9d86" opacity="0"><ellipse cx="545" cy="420" rx="58" ry="26"/><ellipse cx="991" cy="420" rx="58" ry="26"/></g>
      <g data-p="mouth"><clipPath id="${id}-mouth"><path data-p="lips"/></clipPath><path data-p="hole" fill="${INK}" stroke="${INK}" stroke-width="22" stroke-linejoin="round" stroke-linecap="round"/>
        <g clip-path="url(#${id}-mouth)"><ellipse data-p="tongue" cx="768" rx="62" ry="36" fill="#ff8f7c"/></g></g>
      <g data-p="mask"></g>
      <path data-p="sweat" fill="#9fe3ef" stroke="${INK}" stroke-width="12" stroke-linejoin="round" d="M1130 232c26 36 36 52 36 68a36 36 0 0 1-72 0c0-16 10-32 36-68Z" opacity="0"/>
      <g data-p="cards"></g>
      <path fill="${CREAM}" ${line} stroke-width="24" d="M525 775C600 730 690 714 768 714S936 730 1011 775C936 815 850 828 768 828S600 815 525 775Z"/>
      <path fill="none" ${line} stroke-width="16" d="M646 734Q660 780 688 820M890 734Q876 780 848 820"/>
      ${claw("L")}${claw("R")}</g></svg>`;
}

const backCard = (i, n) => {
  const spread = Math.min(9, 36 / n);
  const angle = (i - (n - 1) / 2) * spread;
  return `<g transform="rotate(${angle} 768 1500)"><g class="held-card"><rect x="668" y="452" width="200" height="300" rx="26" fill="${CREAM}" ${line} stroke-width="20"/>
    <rect x="694" y="478" width="148" height="248" rx="12" fill="#12605e"/><path d="M768 536 806 602 768 668 730 602Z" fill="${CREAM}"/></g></g>`;
};

/** Put a living crab into `el`. It looks at the pointer unless told otherwise. */
export function critter(el, { cards = 3, hat, mood = "smug" } = {}) {
  el.innerHTML = drawing();
  const parts = {};
  for (const p of el.querySelectorAll("[data-p]")) parts[p.dataset.p] = p;
  const set = (p, attribute, value) => parts[p].setAttribute(attribute, value);
  const now = { ...REST, gx: 0.5, gy: 0 };
  const speed = Object.fromEntries(Object.keys(now).map((k) => [k, 0]));
  let feeling = mood;
  let script = []; // The rest of the gesture being played.
  let until = 0;
  let extra = {};
  let blink = 0;
  let nextBlink = 1500;
  let target; // Where to look, on the page. Without it the pointer is watched.
  let idleLook = [0.5, 0];
  let talking = 0;
  let frame;
  let last = 0;
  let seen = true;

  function cardsHeld(n) {
    parts.cards.innerHTML = Array.from({ length: n }, (_, i) => backCard(i, n)).join("");
  }

  function gaze(t) {
    const at = target ?? (t - pointer.t < 4000 ? pointer : undefined);
    if (!at) {
      if (Math.random() < 0.006) idleLook = [Math.random() * 2 - 1, Math.random() * 1.2 - 0.4];
      return idleLook;
    }
    const box = el.getBoundingClientRect();
    if (!box.width) return idleLook;
    const [x, y] = [at.x - box.x - box.width / 2, at.y - box.y - box.height * 0.15];
    const far = Math.max(1, Math.hypot(x, y) / (box.width * 0.55));
    return [clamp(x / (box.width * 0.55) / far, -1, 1), clamp(y / (box.width * 0.55) / far, -1, 1)];
  }

  function jaw(side, gap) {
    // Drawn for the left claw, whose mouth opens to the right.
    const r = 126;
    const [cx, cy] = [372, 612];
    const a = (clamp(gap, 1, 60) * Math.PI) / 180;
    const [x, y] = [r * Math.cos(a), r * Math.sin(a)];
    const f = (n) => (side === "L" ? n : 1536 - n);
    const sweep = side === "L" ? 0 : 1;
    set(
      `jaw${side}`,
      "d",
      `M${f(cx - 6)} ${cy}L${f(cx + x)} ${cy - y}A${r} ${r} 0 1 ${sweep} ${f(cx + x)} ${cy + y}Z`,
    );
    set(`shine${side}`, "d", `M${f(cx - 84)} ${cy - 34}A94 94 0 0 ${1 - sweep} ${f(cx - 22)} ${cy - 88}`);
  }

  function draw(t, still) {
    const s = now;
    const breath = still ? 0 : Math.sin(t / 900);
    const y = s.y + breath * 5;
    const [sx, sy] = [1 + s.squash - breath * 0.004, 1 - s.squash + breath * 0.006];
    set(
      "all",
      "transform",
      `translate(${768 * (1 - sx)} ${y + 828 * (1 - sy)}) scale(${sx} ${sy}) rotate(${s.lean} 768 900)`,
    );
    set("legsL", "transform", `translate(0 ${s.y * 0.25})`);
    set("legsR", "transform", `translate(0 ${s.y * 0.25})`);
    for (const [side, x, sign] of [
      ["L", 576, 1],
      ["R", 954, -1],
    ]) {
      const up = s[`stalk${side}`] + (still ? 0 : Math.sin(t / 1300 + sign) * 4);
      const tilt = (still ? 0 : Math.sin(t / 1700 + sign * 2) * 1.6) + s.gx * 2.5;
      set(`eye${side}`, "transform", `rotate(${tilt} ${x} 300)`);
      set(`ball${side}`, "transform", `translate(0 ${-up})`);
      for (const p of ["stem", "stalk"]) set(p + side, "d", `M${side === "L" ? 598 : 932} 300V${206 - up}`);
      const shut = blink;
      const lid = clamp(s[`lid${side}`] + shut, 0, 1);
      set(
        `look${side}`,
        "transform",
        `translate(${s.gx * 40 * s.gaze} ${s.gy * 34 * s.gaze}) translate(${x} 133) scale(${s.pupil}) translate(${-x} -133)`,
      );
      set(
        `lid${side}`,
        "transform",
        `translate(0 ${lid * 176}) rotate(${sign * s.slant * (1 - shut)} ${x} 50)`,
      );
      set(`low${side}`, "transform", `translate(0 ${-s.low * 150 - shut * 10})`);
      const [up2, turn, gap] = [s[`claw${side}`], s[`turn${side}`], s[`gap${side}`]];
      const cx = side === "L" ? 372 : 1164;
      const dx = sign * (s[`in${side}`] - up2 * 0.32);
      set(`claw${side}`, "transform", `translate(${dx} ${-up2 * 1.5}) rotate(${sign * turn} ${cx} 612)`);
      jaw(side, gap);
      const arm = `M${side === "L" ? 440 : 1096} 640Q${cx + dx * 1.2 - sign * 60} ${660 - up2 * 0.7} ${cx + dx} ${612 - up2 * 1.5}`;
      set(`arm${side}`, "d", arm);
      set(`flesh${side}`, "d", arm);
    }
    const flap = talking > t ? 0.25 + 0.35 * Math.abs(Math.sin(t / 58) * Math.sin(t / 131)) : 0;
    const open = clamp(s.open + flap, 0, 1.1);
    const [w, bend, lift] = [98 * s.wide, s.smile * 50, s.smirk * 28];
    const my = 352 - open * 14;
    const [l, r] = [`${768 - w} ${my - bend * 0.35 + lift * 0.3}`, `${768 + w} ${my - bend * 0.35 - lift}`];
    const top = `M${l}Q768 ${my + bend * (1 - open * 0.6) - open * 18} ${r}`;
    const mouth = `${top}Q768 ${my + bend + open * 112} ${l}Z`;
    set("hole", "d", mouth);
    set("lips", "d", mouth);
    set("tongue", "cy", my + bend * 0.6 + open * 74);
    set("tongue", "opacity", open > 0.12 ? 1 : 0);
    set("tongue", "fill", s.smile < -0.4 ? CREAM : "#ff8f7c");
    set("cards", "transform", `translate(0 ${s.hold + (still ? 0 : breath * 3)})`);
    set("blush", "opacity", clamp(s.blush, 0, 1) * 0.8);
    set("sweat", "opacity", clamp(s.sweat, 0, 1));
    set("sweat", "transform", `translate(0 ${still ? 0 : ((t / 14) % 90) * clamp(s.sweat, 0, 1)})`);
  }

  function goal(t) {
    if (t >= until) {
      const [ms, change] = script.shift() ?? [0, {}];
      extra = change;
      until = ms ? t + ms : Infinity;
    }
    const [gx, gy] = gaze(t);
    return { ...REST, gx, gy, ...MOODS[feeling], ...extra };
  }
  function tick(t) {
    frame = requestAnimationFrame(tick);
    if (!seen) return;
    const dt = Math.min(0.032, (t - last) / 1000);
    last = t;
    if (t > nextBlink) nextBlink = t + (Math.random() < 0.2 ? 260 : 2200 + Math.random() * 3800);
    const since = nextBlink - t;
    blink = since < 150 ? 1 - Math.abs(since - 75) / 75 : 0;
    const to = goal(t);
    for (const k in now) {
      const quick = k === "gx" || k === "gy" || k.startsWith("gap");
      const [stiff, damp] = quick ? [420, 34] : [260, 19];
      speed[k] += (stiff * (to[k] - now[k]) - damp * speed[k]) * dt;
      now[k] += speed[k] * dt;
    }
    draw(t);
  }
  // Without motion the crab still changes its face, just in one step.
  function settle() {
    Object.assign(now, goal(Infinity));
    draw(0, true);
  }
  const eyeball = new IntersectionObserver(([entry]) => {
    seen = entry.isIntersecting;
  });
  eyeball.observe(el);
  cardsHeld(cards);
  // Hats pop on, and some come with something for the face.
  function wear(name) {
    for (const [part, wardrobe] of [
      ["hat", HATS],
      ["mask", MASKS],
    ])
      parts[part].innerHTML = Object.hasOwn(wardrobe, name) ? `<g class="worn">${wardrobe[name]}</g>` : "";
  }
  wear(hat);
  settle();
  if (!calm.matches) frame = requestAnimationFrame(tick);

  return {
    mood(name) {
      feeling = name;
      if (calm.matches) settle();
    },
    get feeling() {
      return feeling;
    },
    gesture(name) {
      if (calm.matches) return;
      script = [...GESTURES[name]];
      until = 0;
    },
    /** Flap the mouth for this long. */
    talk(ms) {
      if (!calm.matches) talking = performance.now() + ms;
    },
    /** Watch a point or an element. Without one, the pointer again. */
    watch(at) {
      const box = at?.getBoundingClientRect?.();
      target = box ? { x: box.x + box.width / 2, y: box.y + box.height / 2 } : at;
    },
    hold: cardsHeld,
    /** Reach for one of the cards it holds, or for none. */
    finger(i) {
      for (const [n, card] of [...parts.cards.children].entries())
        card.firstElementChild.classList.toggle("up", n === i);
    },
    wear,
    /** Its usual hat. */
    dress: () => wear(hat),
    /** Everything it could wear. */
    wardrobe: Object.keys(HATS),
    remove() {
      cancelAnimationFrame(frame);
      eyeball.disconnect();
    },
  };
}
export const moods = Object.keys(MOODS);

const pointer = { x: 0, y: 0, t: Number.NEGATIVE_INFINITY };
addEventListener(
  "pointermove",
  (e) => Object.assign(pointer, { x: e.clientX, y: e.clientY, t: performance.now() }),
  {
    passive: true,
  },
);
