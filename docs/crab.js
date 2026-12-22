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
  rain: `<path ${line} fill="#ffc83d" d="M622 262C612 60 676-44 768-44S924 60 914 262Z"/><path d="M768-34V180M700 0Q662 90 664 200M836 0Q874 90 872 200" fill="none" stroke="#d99a12" stroke-width="13" stroke-linecap="round"/><path ${line} fill="#f3b02a" d="M356 262C330 176 440 214 540 214 640 214 700 178 768 178S896 214 996 214 1206 176 1180 262C1120 330 940 300 768 300S416 330 356 262Z"/>`,
  cat: `<path ${line} fill="#f3a23c" d="M352 372 356 150Q360 124 384 138L548 306Z"/><path fill="#ff9d86" d="M394 312 396 206 476 292Z"/><path ${line} fill="#f3a23c" d="M1184 372 1180 150Q1176 124 1152 138L988 306Z"/><path fill="#ff9d86" d="M1142 312 1140 206 1060 292Z"/>`,
  cowboy: `<path ${line} fill="#b9763d" d="M632 262C650 130 646 -10 698 -36 732 -50 746 -10 768 -10S804 -50 838 -36C890 -10 886 130 904 262Z"/><path d="M640 206C720 232 816 232 896 206" fill="none" stroke="#5e2f1b" stroke-width="34"/><path fill="#ffd35a" stroke="${INK}" stroke-width="8" d="m768 150 13 26 29 4-21 20 5 29-26-14-26 14 5-29-21-20 29-4Z"/><path ${line} fill="#a5632f" d="M352 150C420 236 560 262 768 262S1116 236 1184 150C1196 270 980 318 768 318S340 270 352 150Z"/>`,
  cousin: `<path ${line} fill="#0f5c47" d="M612 262C640 190 700 164 768 164S896 190 924 262Z"/><path ${line} fill="#3fbf82" d="M560 262C660 214 876 214 976 262 960 330 576 330 560 262Z"/><path d="M620 262C700 238 836 238 916 262" fill="none" stroke="#c8f7dc" stroke-width="12" stroke-linecap="round" opacity=".7"/>`,
  knit: `<path ${line} fill="#7d5fc7" d="M628 268C628 140 690 84 768 84S908 140 908 268Z"/><g fill="none" stroke="#feead1" stroke-width="16" stroke-linecap="round" stroke-linejoin="round"><path d="M646 190l26-24 26 24 26-24 26 24 26-24 26 24 26-24 26 24 26-24"/></g><rect ${line} x="606" y="226" width="324" height="64" rx="30" fill="#feead1"/><path d="M660 240v36M714 240v36M768 240v36M822 240v36M876 240v36" stroke="#d9b98f" stroke-width="10" stroke-linecap="round"/><circle ${line} cx="768" cy="66" r="44" fill="#feead1"/>`,
  warlock: `<path ${line} fill="#4a2f73" d="M616 268C620 236 660 226 768 226S916 236 920 268Z"/><g ${line} stroke-width="14" fill="#fff3dd"><path d="M676 232V20q20-16 44 0v210Z"/><path d="M746 230V104q22-18 48 0v126Z"/><path d="M820 230V-14q20-16 44 0v244Z"/></g><g fill="none" stroke="#e8cfae" stroke-width="10" stroke-linecap="round"><path d="M690 34v60M764 118v34M848 0v76"/></g><g ${line} stroke-width="12" fill="#9be36b"><path d="M698 4C666-28 694-50 698-84 728-50 736-24 698 4Z"/><path d="M770 90C742 62 766 44 770 12 798 44 804 66 770 90Z"/><path d="M842-30C810-62 838-84 842-118 872-84 880-58 842-30Z"/></g>`,
  hunter: `<path ${line} fill="#b8322a" d="M838 130C880 20 960-80 1060-116 1050-10 970 90 868 168Z"/><path d="M862 140C910 50 980-30 1036-88" fill="none" stroke="#ffb09a" stroke-width="10" stroke-linecap="round"/><path ${line} fill="#3f8f3a" d="M600 262C610 110 690 20 800 22 880 30 912 150 936 262Z"/><path ${line} fill="#2f6f2d" d="M470 220C600 250 850 262 1010 214 990 300 600 310 470 220Z"/>`,
  warrior: `<g ${line} fill="#fff0cf"><path d="M676 150C560 120 500 20 548-96 572-20 640 34 724 52Z"/><path d="M860 150C976 120 1036 20 988-96 964-20 896 34 812 52Z"/></g><path ${line} fill="#9aa9b3" d="M616 266C616 110 690 34 768 34S920 110 920 266Z"/><path d="M768 44V226" stroke="#5f6f7a" stroke-width="30"/><path ${line} stroke-width="16" fill="#c98a3a" d="M600 232H936V276H600Z"/><g fill="${INK}"><circle cx="730" cy="254" r="9"/><circle cx="806" cy="254" r="9"/></g>`,
  druid: `<g fill="none" stroke-linecap="round" stroke-linejoin="round"><g stroke="${INK}" stroke-width="54"><path d="M700 250C690 170 700 110 660 40M690 140 740 80M672 70 616 0M836 250C846 170 836 110 876 40M846 140 796 80M864 70 920 0"/></g><g stroke="#b98350" stroke-width="26"><path d="M700 250C690 170 700 110 660 40M690 140 740 80M672 70 616 0M836 250C846 170 836 110 876 40M846 140 796 80M864 70 920 0"/></g></g><g ${line} stroke-width="14" fill="#5fae4a"><path d="M612 272C600 220 640 196 690 214 700 252 660 280 612 272Z"/><path d="M924 272C936 220 896 196 846 214 836 252 876 280 924 272Z"/><path d="M690 268C700 210 740 196 768 180 796 196 836 210 846 268 800 284 736 284 690 268Z"/></g><circle cx="768" cy="236" r="20" fill="#ff7a5c" ${line} stroke-width="12"/>`,
  captain: `<g transform="translate(0 -44)"><path ${line} fill="#fff6e6" d="M560 150C520 40 640-20 768-20S1016 40 976 150C960 190 576 190 560 150Z"/><path ${line} fill="#1f3a5c" d="M588 134C690 166 846 166 948 134L936 222C840 250 696 250 600 222Z"/><path ${line} fill="#0d2136" d="M566 224C690 262 846 262 970 224 1010 300 870 300 768 300S526 300 566 224Z"/><g fill="none" stroke="#ffc83d" stroke-width="13" stroke-linecap="round" stroke-linejoin="round"><path d="M768 96V196M738 124H798M722 160C726 206 810 206 814 160"/><circle cx="768" cy="84" r="12"/></g><path d="M600 214C696 242 840 242 936 214" fill="none" stroke="#ffc83d" stroke-width="12"/></g>`,
  rogue: `<path ${line} fill="#454c5e" d="M632 254C636 100 650-14 706-22 740-26 752 2 768 2S796-26 830-22C886-14 900 100 904 254Z"/><path d="M640 196C720 220 816 220 896 196" fill="none" stroke="#1d2230" stroke-width="44"/><g transform="rotate(14 836 90)"><rect ${line} stroke-width="14" x="790" y="-2" width="90" height="180" rx="12" fill="${CREAM}"/><path fill="#d8402f" d="M835 86C796 54 810 26 835 44 860 26 874 54 835 86Z"/></g><path d="M776 214C820 212 868 206 896 196" fill="none" stroke="#1d2230" stroke-width="44"/><path ${line} fill="#373d4d" d="M470 214C600 262 936 262 1066 214 1046 304 490 304 470 214Z"/>`,
  mage: `<path ${line} fill="#5b46c2" d="M640 262C680 180 690 90 730 10 750-34 800-60 850-30 820-20 812 6 826 50 846 120 866 190 896 262Z"/><path ${line} fill="#46349e" d="M560 274C670 226 866 226 976 274 890 304 646 304 560 274Z"/><g fill="#ffd35a"><path d="M762 96l12 26 28 4-20 20 4 28-24-14-24 14 4-28-20-20 28-4Z"/><circle cx="724" cy="204" r="11"/><circle cx="836" cy="196" r="13"/><circle cx="780" cy="34" r="10"/></g>`,
  shaman: `<path fill="none" stroke="#8fd0f0" stroke-width="16" stroke-linecap="round" d="M690 168l-14 44M762 176l-14 48M900 164l-14 44"/><path ${line} stroke-width="14" fill="#ffd35a" d="M838 132 786 212h36l-20 56 74-86h-38l24-50Z"/><path ${line} fill="#7f93b8" d="M640 150C580 150 566 84 624 68 622 6 700-22 742 14 776-42 872-34 884 28 946 14 986 72 950 116 938 146 900 152 880 150Z"/><path fill="none" stroke="#c4d2ea" stroke-width="16" stroke-linecap="round" d="M650 74C654 44 690 28 716 42M770 24C790 0 826-4 846 12"/>`,
  priest: `<path d="M768 270C776 210 748 160 764 84" fill="none" stroke="${INK}" stroke-width="22" stroke-linecap="round"/><path d="M768 270C776 210 748 160 764 84" fill="none" stroke="#c9d3da" stroke-width="8" stroke-linecap="round"/><ellipse cx="766" cy="58" rx="150" ry="46" fill="none" stroke="${INK}" stroke-width="54"/><ellipse cx="766" cy="58" rx="150" ry="46" fill="none" stroke="#ffd95e" stroke-width="26"/><path d="M650 38C680 18 730 12 766 12" fill="none" stroke="#fff6cf" stroke-width="10" stroke-linecap="round"/>`,
  paladin: `<path fill="none" stroke="${INK}" stroke-width="30" stroke-linecap="round" d="M628 226C560 90 660-20 768-22S976 90 908 226"/><path fill="none" stroke="#d5dde2" stroke-width="10" stroke-linecap="round" d="M628 226C560 90 660-20 768-22S976 90 908 226"/><path ${line} fill="#aebcc6" d="M612 266 656 62Q768 30 880 62L924 266Q768 306 612 266Z"/><path d="M644 122Q768 92 892 122" fill="none" stroke="#7b8b97" stroke-width="14"/><path d="M684 96 660 236" stroke="#e6eef2" stroke-width="18" stroke-linecap="round"/><path ${line} stroke-width="14" fill="#ffc83d" d="M750 130h36v36h36v36h-36v44h-36v-44h-36v-36h36Z"/>`,
  deathknight: `<path ${line} fill="#8fcfe6" d="M592 268C590 170 660 128 728 120H808C876 128 946 170 944 268 860 300 676 300 592 268Z"/><path fill="none" stroke="#d9f4ff" stroke-width="16" stroke-linecap="round" d="M636 232C642 190 670 168 706 156"/><g fill="none" stroke="#4f97b8" stroke-width="12" stroke-linecap="round"><path d="M730 140 712 190M768 140V206M806 140 824 190"/></g><rect ${line} x="708" y="66" width="120" height="58" rx="18" fill="#e8543f"/><path d="M730 84H790" stroke="#ff9d86" stroke-width="12" stroke-linecap="round"/><g ${line} stroke-width="12" fill="#eafaff"><path d="M868 206l44-12 14 44-44 12Z"/><path d="M640 262l34-22 26 32-34 22Z"/></g>`,
  demonhunter: `<g ${line} fill="#3a3f52"><path d="M640 268C600 180 620 90 700 6 690 90 720 150 742 262Z"/><path d="M896 268C936 180 916 90 836 6 846 90 816 150 794 262Z"/></g><g fill="none" stroke="#7be08a" stroke-width="12" stroke-linecap="round"><path d="M652 196C670 190 690 186 706 186M654 142C668 136 684 134 698 134M884 196C866 190 846 186 830 186M882 142C868 136 852 134 838 134"/></g>`,
};

// What goes with some hats, worn on the face.
const MASKS = {
  cat: `<g fill="none" stroke="${INK}" stroke-width="10" stroke-linecap="round"><path d="M590 372 470 348M588 398 462 402M592 424 476 454M946 372l120-24M948 398l126 4M944 424l116 30"/></g><path fill="${INK}" d="M744 306h48q8 0 3 7l-21 26q-6 7-12 0l-21-26q-5-7 3-7Z"/>`,
  // Too low for its eyes, so it can see just fine.
  demonhunter: `<path ${line} stroke-width="14" fill="#2f8f5a" d="M966 226C1030 196 1070 216 1112 184L1098 236 1140 262C1080 284 1030 262 970 270Z"/><path ${line} stroke-width="14" fill="#2f8f5a" d="M552 222C680 248 856 248 984 222L980 286C850 312 686 312 556 286Z"/><g fill="none" stroke="#9bf0a8" stroke-width="10" stroke-linecap="round"><path d="M620 264q32-22 64 0-32 22-64 0ZM852 264q32-22 64 0-32 22-64 0Z"/></g>`,
  cousin: `<path fill="#4a2413" stroke="${INK}" stroke-width="12" stroke-linejoin="round" d="M768 322C742 288 690 292 660 322 640 342 616 344 594 330 604 382 700 392 768 344 836 392 932 382 942 330 920 344 896 342 876 322 846 292 794 288 768 322Z"/><g ${line} stroke-width="14" fill="#c52c19"><path d="M768 560 690 516V604ZM768 560 846 516V604Z"/><circle cx="768" cy="560" r="18"/></g>`,
};

// How it plays shows on its face: on each eyeball, and beside the mouth.
const lens = (
  x,
) => `<path ${line} stroke-width="16" fill="#0b2f35" fill-opacity="0.84" d="M${x - 98} 112Q${x} 92 ${x + 98} 112C${x + 100} 196 ${x + 50} 232 ${x} 232S${x - 100} 196 ${x - 98} 112Z"/>
  <path d="M${x - 62} 132 ${x - 20} 126 ${x - 50} 186Z" fill="#fff" opacity="0.5"/>`;
const TEMPERS = {
  brawler: {
    right: `<path ${line} stroke-width="14" fill="#7a55b8" d="M858 158C890 214 1018 214 1050 158 1056 226 1012 262 954 262S852 226 858 158Z"/><path d="M892 214q24 22 56 24" fill="none" stroke="#b695e6" stroke-width="10" stroke-linecap="round"/>`,
    trim: `<g ${line} stroke-width="12" fill="#f0c493"><rect x="386" y="374" width="150" height="50" rx="24" transform="rotate(-38 461 399)"/><rect x="386" y="374" width="150" height="50" rx="24" transform="rotate(34 461 399)"/></g><g fill="#b5804d"><circle cx="452" cy="390" r="5"/><circle cx="472" cy="392" r="5"/><circle cx="450" cy="410" r="5"/><circle cx="471" cy="411" r="5"/></g>`,
  },
  bouncer: {
    left: lens(576),
    right: lens(954),
    trim: `<g fill="none" stroke-linecap="round" stroke-linejoin="round"><path stroke="${INK}" stroke-width="30" d="M1010 300C1060 306 1084 322 1078 340S1110 352 1098 368 1130 380 1118 396 1148 408 1136 426"/><path stroke="${CREAM}" stroke-width="12" d="M1010 300C1060 306 1084 322 1078 340S1110 352 1098 368 1130 380 1118 396 1148 408 1136 426"/></g>`,
  },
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
      <g data-p="low${side}"><rect x="${x - 170}" y="222" width="340" height="180" fill="${CORAL}"/><rect x="${x - 170}" y="212" width="340" height="17" fill="${INK}"/></g></g><g data-p="over${side}"></g></g></g>`;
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
      <g data-p="trim"></g><g data-p="mask"></g>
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
    /** Show how it plays: a brawler, a bouncer or neither. */
    temper(name) {
      const { left = "", right = "", trim = "" } = TEMPERS[name] ?? {};
      parts.overL.innerHTML = left;
      parts.overR.innerHTML = right;
      parts.trim.innerHTML = trim;
    },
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
