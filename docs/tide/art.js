// The drawings of High Tide: shells, bottles, stars and guests. All of them are
// flat with a thick dark outline, like the crab. A shell is a silhouette in two
// colors of its own, so one drawing serves several kinds.
import { glyph } from "../duel/art.js";

const ink = "#00282a";
const eye = (x, y, r = 5) =>
  `<circle cx="${x}" cy="${y}" r="${r}" fill="#fff" stroke-width="3"/><circle cx="${x + r / 4}" cy="${y}" r="${r / 2.4}" fill="${ink}" stroke="none"/>`;
const lines = (d, color, width = 4) =>
  `<path d="${d}" fill="none" stroke="${color}" stroke-width="${width}"/>`;
const shine = (d) => lines(d, "#ffffffb0", 4);
const over = (d) => `<path d="${d}" fill="none"/>`;

// `a` is the body and `b` what is painted on it.
const silhouettes = {
  cap(a, b) {
    const body = "M9 74C22 50 36 26 46 18q5-4 10 0c10 8 24 32 35 56-14 14-68 14-82 0Z";
    return `<path d="${body}" fill="${a}"/>${lines("M47 26 25 72M50 26v52M54 26l22 46M43 33 15 71M58 33l27 38", b)}
      <ellipse cx="51" cy="20" rx="6" ry="4" fill="${b}"/>${over(body)}`;
  },
  fan(a, b) {
    const body =
      "M50 82 37 78 28 86l-1-14C10 64 5 42 14 31q3-9 13-9 6-9 15-6 8-7 16 0 9-3 15 6 10 0 13 9c9 11 4 33-13 41l-1 14-9-8Z";
    return `<path d="${body}" fill="${a}"/>${lines("M46 74 19 38M48 74 34 25M50 74V20M52 74l14-49M54 74l27-36", b)}${over(body)}`;
  },
  clam(a, b) {
    const body = "M50 17c9-6 21 1 30 12 14 17 16 36 2 46-16 11-48 11-64 0-14-10-12-29 2-46 9-11 21-18 30-12Z";
    return `<path d="${body}" fill="${a}"/>${lines("M36 30q14 14 28 0M27 42q23 20 46 0M20 56q30 22 60 0", b, 5)}${over(body)}
      <path d="M41 18q9 9 18 0" fill="${b}"/>`;
  },
  mussel(a, b) {
    const body = "M16 84C5 66 24 36 48 19 64 8 84 7 88 19c5 18-13 48-38 62-14 8-28 12-34 3Z";
    return `<path d="${body}" fill="${a}"/>${lines("M80 21C58 24 34 46 24 74M85 28C74 46 54 64 36 76", b)}${shine("M34 38 52 24")}${over(body)}`;
  },
  snail(a, b) {
    const body = "M12 60C9 33 30 14 54 15c25 1 38 21 35 42-3 21-22 31-43 29l-24 1c-9 0-9-10-10-27Z";
    return `<path d="${body}" fill="${a}"/><path d="M12 60c1-12 14-19 25-13 12 6 13 27 5 40l-20 0c-9 0-9-10-10-27Z" fill="${b}"/>
      ${lines("M46 58c-2-17 10-27 22-22 11 5 10 20 0 23-8 2-12-7-6-10", ink)}${shine("M36 25q9-5 19-4")}`;
  },
  wing(a, b) {
    const body =
      "M12 26C28 8 62 8 78 22c12 11 15 28 10 38l-9-6-2 14-11-7-4 14-10-9-6 13-9-11-9 7c-13-13-22-33-16-49Z";
    return `<path d="${body}" fill="${a}"/>${lines("M24 27q16 18 14 40M36 23q20 16 13 43M50 22q22 13 14 38M64 23q18 12 14 32", b)}${over(body)}
      <path d="M12 26q12-8 20-4-8 4-16 12Z" fill="${b}"/>`;
  },
  top(a, b) {
    const body = "M50 9 88 73q-12 14-38 14T12 73Z";
    return `<path d="${body}" fill="${a}"/>${lines("M40 27q10 6 20 0M30 44q20 11 40 0M20 61q30 15 60 0", b, 6)}${shine("M42 34 33 49")}${over(body)}`;
  },
  razor(a, b) {
    const body = "M10 73C24 48 48 24 76 11q9-3 13 5t-2 13C71 53 49 74 26 88q-9 4-15-2t-1-13Z";
    return `<path d="${body}" fill="${a}"/>${lines("M22 81C40 56 60 37 86 20M16 72q6 1 9 9M34 49q8 3 11 13M54 30q8 4 11 13", b)}${over(body)}`;
  },
  whelk(a, b) {
    const body =
      "M55 7q-6 7-5 13l-12 8q1 6-1 8L18 45c-8 14 2 33 16 38l3 11q8 1 9-7c22-3 38-18 38-35 0-15-13-21-20-29Z";
    return `<path d="${body}" fill="${a}"/><path d="M60 48c10-1 14 7 10 17-5 13-17 20-29 21 3-16 8-35 19-38Z" fill="${b}"/>
      ${lines("M50 20q8 5 16 4M38 34q17 6 38 2M22 47q14 8 28 4", b)}${over(body)}`;
  },
  olive(a, b) {
    const body = "M22 82C8 70 16 42 36 24 52 9 72 6 80 14s6 28-9 44C54 77 34 92 22 82Z";
    return `<path d="${body}" fill="${a}"/>${lines("M34 40l5 4M48 26l5 4M44 48l5 4M60 32l5 3M56 50l4 3M36 60l5 3M68 20l4 2", b, 6)}
      <path d="M29 82C40 66 60 50 74 36c-8 22-28 42-45 46Z" fill="${b}"/>${over(body)}`;
  },
  spire(a, b) {
    const whorl = (width, i) => {
      const y = 70 - i * 13;
      const x = 50 - width / 2;
      return `<path d="M${x + 7} ${y}h${width - 14}q8 0 8 9t-8 9H${x + 7}q-8 0-8-9t8-9Z" fill="${a}"/>${lines(`M${x + 7} ${y + 12}q${(width - 14) / 2} 5 ${width - 14} 0`, b)}`;
    };
    return `<g transform="rotate(24 50 50)"><path d="M50 2 57 20H43Z" fill="${a}"/>${[54, 46, 38, 30, 22].map(whorl).reverse().join("")}
      <ellipse cx="62" cy="83" rx="10" ry="7" fill="${b}" stroke-width="3.500"/></g>`;
  },
  spiny(a, b) {
    const body =
      "M50 6l6 13 12-9 1 15 16-3-7 14 15 5-13 8 11 12-15 1 3 16-15-6-5 16-9-13-11 13-4-16-15 6 4-15-16-3 12-10-13-9 15-4-7-14 15 4 2-16 12 10Z";
    return `<path d="${body}" fill="${a}"/><circle cx="50" cy="49" r="19" fill="${b}" stroke-width="3.500"/>${lines("M50 49c-1-7 8-9 11-3 3 7-4 14-12 13-9-2-12-12-7-19", ink)}`;
  },
  worm(a, b) {
    const d = "M18 84C4 62 24 52 40 62s30 12 34-4-20-20-33-14-19-14-4-24 36-8 46-6";
    return `${lines(d, ink, 24)}${lines(d, a, 16)}${lines("M13 70l12-4M35 55l-4 11M56 63l-1 11M80 52l-13 3M47 38l5 11M27 35l12 6M43 12l5 12M64 6l2 12", b, 3.5)}
      <ellipse cx="85" cy="14" rx="6" ry="9.500" fill="${ink}"/>`;
  },
  disc(a, b) {
    const petal = (r) =>
      `<path transform="rotate(${r} 50 50)" d="M50 44q-7-10 0-21 7 11 0 21Z" fill="${b}" stroke-width="3"/>`;
    return `<circle cx="50" cy="50" r="40" fill="${a}"/>${[0, 72, 144, 216, 288].map(petal).join("")}
      <circle cx="50" cy="50" r="3.500" fill="${ink}" stroke="none"/>${shine("M19 41q5-13 15-19")}`;
  },
  tusk(a, b) {
    const body = "M12 25C36 30 66 48 88 88q-7 4-14-1C56 60 34 48 9 46q-6-14 3-21Z";
    return `<path d="${body}" fill="${a}"/>${lines("M28 30q-1 11-5 19M47 40q-1 11-7 17M64 54q-3 9-9 13", b)}${over(body)}
      <ellipse cx="11" cy="35.500" rx="5" ry="10.500" fill="${ink}" transform="rotate(8 11 35)"/>`;
  },
  oyster(a, b) {
    const body =
      "M14 60C6 44 16 34 26 32c2-12 18-20 30-14 14-6 30 4 30 18 10 10 4 32-10 36-8 12-26 14-36 8-12 2-22-6-26-20Z";
    return `<path d="${body}" fill="${a}"/><path d="M26 58c-4-14 6-22 16-22 10-8 28-4 30 8 6 10-2 22-12 22-10 8-30 6-34-8Z" fill="${b}" stroke-width="3.500"/>
      <circle cx="53" cy="53" r="10" fill="#fff" stroke-width="3.500"/><circle cx="50" cy="50" r="2.800" fill="${b}" stroke="none"/>`;
  },
  cowrie(a, b) {
    const body = "M12 52C12 28 30 13 52 13s37 16 37 37-16 37-39 37S12 72 12 52Z";
    return `<path d="${body}" fill="${a}"/><circle cx="30" cy="35" r="4.500" fill="${b}" stroke="none"/><circle cx="46" cy="25" r="4" fill="${b}" stroke="none"/><circle cx="68" cy="28" r="4.500" fill="${b}" stroke="none"/>
      <path d="M20 59c12-13 46-17 61-6-8 15-47 20-61 6Z" fill="${b}"/>${lines("M31 54v13M41 50v18M51 48v19M61 48v17M71 50v11", ink, 3.5)}`;
  },
  conch(a, b) {
    const body =
      "M62 6 52 18l-14 2 1 11-15 5 5 11-15 9c4 6 13 8 13 8-2 12 6 24 22 31 24-4 42-22 44-44 1-16-12-20-18-27Z";
    return `<path d="${body}" fill="${a}"/><path d="M56 42c18-8 36-4 37 9-1 23-20 41-44 44-9-15-7-43 7-53Z" fill="${b}"/>
      ${lines("M60 54c-6 9-8 20-6 30", a, 5)}${lines("M40 31q12 2 22-3M30 47q12 2 22-4", ink, 3.5)}`;
  },
  barnacle(a, b) {
    const cone = (x, y, s) =>
      `<g transform="translate(${x} ${y}) scale(${s})"><path d="M-26 20-12-18Q0-25 12-18L26 20Q0 32-26 20Z" fill="${a}"/>
        ${lines("M-9-12-15 20M0-12V24M9-12l6 32", b)}<ellipse cx="0" cy="-17" rx="12" ry="6" fill="${ink}"/><path d="M-6-17 0-22l6 5-6 4Z" fill="${b}" stroke-width="2"/></g>`;
    return `${cone(68, 38, 0.8)}${cone(30, 50, 0.85)}${cone(57, 65, 1.05)}`;
  },
  hermit(a, b) {
    return `<path d="M14 86q-9-13 2-23M27 90q-9-9-5-20M40 92q-6-8-4-18" fill="none" stroke-width="13"/>${lines("M14 86q-9-13 2-23M27 90q-9-9-5-20M40 92q-6-8-4-18", a, 6)}
      <path d="M8 60C4 48 12 40 22 42c12 2 22 14 22 32-16 6-32-2-36-14Z" fill="${a}"/>
      <path d="M22 46C24 24 40 10 58 9c22 0 35 17 34 38-1 24-19 39-43 39C42 66 32 52 22 46Z" fill="${b}"/>
      ${lines("M52 62c-4-19 8-31 21-26 12 5 9 22-2 23-9 1-11-10-4-12", ink)}<path d="M14 44V34M25 43V32" fill="none"/>${eye(13, 31, 5.5)}${eye(26, 29, 5.5)}`;
  },
  nautilus(a, b) {
    const body =
      "M50 90C22 88 7 66 11 43 15 22 34 9 55 11c22 2 36 20 34 39H64C58 56 60 74 72 84c-6 4-14 6-22 6Z";
    return `<path d="${body}" fill="${a}"/>${lines("M29 24 42 38M44 15l6 18M64 15 58 34M18 40l18 8M15 58l20-3M24 76l16-14M41 86l7-17", b, 7)}
      <circle cx="50" cy="48" r="11" fill="${b}" stroke-width="3.500"/>${lines("M50 48q4-4 0-6-6 0-5 7", ink, 3)}${over(body)}
      <path d="M66 52c10-4 22 0 24 10 2 12-8 22-18 22-12-10-14-26-6-32Z" fill="#f7a58c"/>${eye(78, 62, 5)}`;
  },
  keyhole(a, b) {
    const body = "M9 72C18 46 32 26 44 20h13c11 6 25 26 34 52-14 15-68 15-82 0Z";
    return `<path d="${body}" fill="${a}"/>${lines("M44 30 23 72M50 32v46M57 30l20 42M37 35 13 68M64 35l23 33", b)}${over(body)}
      <path d="M43 24q0-9 7.500-9t7.500 9l-4 3 3 10H44l3-10Z" fill="${ink}" stroke-width="2"/>`;
  },
  abalone(a, b) {
    const body = "M14 64C4 38 26 14 54 14c26 0 40 20 34 42-6 22-28 32-46 30-14-1-23-8-28-22Z";
    const holes = [
      [25, 60],
      [27, 46],
      [35, 34],
      [48, 27],
      [62, 27],
    ];
    return `<path d="${body}" fill="${a}"/><path d="M42 74c-8-14 4-32 22-34 12-1 18 8 14 18-5 14-22 22-36 16Z" fill="${b}" stroke-width="3.500"/>
      ${lines("M52 66c-2-8 4-15 13-16", "#ffffffc0")}${holes.map(([x, y]) => `<circle cx="${x}" cy="${y}" r="4.500" fill="${ink}" stroke="none"/>`).join("")}`;
  },
  chiton(a, b) {
    const body = "M50 7c20 0 31 19 31 43S70 93 50 93 19 74 19 50 30 7 50 7Z";
    return `<path d="${body}" fill="${b}"/><path d="M50 16c13 0 21 14 21 34S63 84 50 84 29 70 29 50s8-34 21-34Z" fill="${a}" stroke-width="3.500"/>
      ${lines("M33 32q17-10 34 0M30 44q20-11 40 0M30 57q20-11 40 0M33 69q17-9 34 0", ink, 3.5)}${lines("M50 20v60", b, 5)}`;
  },
  carrier(a, b) {
    const body = "M50 14 86 70q-10 14-36 14T14 70Z";
    return `<path d="${body}" fill="${a}"/>${lines("M31 48q19 9 38 0", b, 5)}
      <path d="M8 66q6-10 17-6 4 12-6 16-10 0-11-10Z" fill="#f26d5b"/><path d="M38 78q4-12 16-9 8 8 0 15-13 4-16-6Z" fill="#8fd3e8"/>
      <path d="M72 62q10-8 20 2 2 11-9 13-12-3-11-15Z" fill="${b}"/><path d="M40 18q8-14 19-3 2 11-8 13-11 0-11-10Z" fill="#f6c945"/><circle cx="62" cy="43" r="6.500" fill="#fff" stroke-width="3.500"/>`;
  },
  giant(a, b) {
    const lid = "M8 50C8 30 26 16 50 16s42 14 42 34q-7-8-14 0t-14 0-14 0-14 0-14 0-14 0Z";
    return `<path d="M8 58q7 8 14 0t14 0 14 0 14 0 14 0 14 0c0 18-18 30-42 30S8 76 8 58Z" fill="${a}"/>
      <path d="M8 52q7 9 14 0t14 0 14 0 14 0 14 0 14 0v7q-7 8-14 0t-14 0-14 0-14 0-14 0-14 0Z" fill="${b}" stroke-width="3.500"/><path d="${lid}" fill="${a}"/>
      ${lines("M26 42 32 26M42 42l3-20M58 42l-3-20M74 42 68 26", b)}${lines("M30 68l4 12M50 70v13M70 68l-4 12", b)}`;
  },
  helmet(a, b) {
    const body = "M18 30Q36 8 60 14c20 5 32 22 28 40-3 18-22 34-44 34Q22 84 13 64q-4-20 5-34Z";
    return `<path d="${body}" fill="${a}"/>${lines("M30 24q22 0 44 22M22 36q26 2 46 28", b, 7)}
      <path d="M18 58c10-10 30-10 42 0 7 8-2 23-16 26-16-1-26-13-26-26Z" fill="${b}"/>${lines("M29 58v10M40 55v12M51 58v10", ink, 3.5)}${over(body)}`;
  },
  star(a, b) {
    const body = "M50 7l11 22 25-3-13 21 15 19-25 3-3 24-16-17-21 12 3-24-22-11 21-13-4-24 21 9Z";
    return `<path d="${body}" fill="${a}"/><circle cx="48" cy="50" r="17" fill="${b}" stroke-width="3.500"/>${lines("M48 51c-1-7 8-8 10-2 2 7-5 12-12 10-8-3-9-12-3-18", ink)}`;
  },
  cone(a, b) {
    const body = "M50 9 86 25q5 6 0 13L56 91q-6 5-12 0L14 38q-5-7 0-13Z";
    return `<path d="${body}" fill="${a}"/>${lines("M24 46l8-6 7 6M46 46l8-6 7 6M35 60l8-6 7 6M55 60l7-5M45 75l6-5M70 46l6-5", b, 5)}
      <path d="M14 25 50 9l36 16Q50 41 14 25Z" fill="${b}"/>${lines("M32 24q18 9 38-1", ink, 3.5)}${over(body)}`;
  },
};

const frame = (inside, kind) =>
  `<svg class="ht-art ht-${kind}-art" viewBox="0 0 100 100" aria-hidden="true"><g stroke="${ink}" stroke-width="4.500" stroke-linejoin="round" stroke-linecap="round">${inside}</g></svg>`;

export const shellArt = ([shape, a, b]) => frame(silhouettes[shape](a, b), "shell");
export const shapes = Object.keys(silhouettes);

// Every bottle holds something else. Dyes and coats show on the label.
const drinks = {
  sand: "#e9c987",
  coral: "#ff7a66",
  sea_glass: "#7fe0c0",
  heavy_water: "#5f7f99",
  liquid_gold: "#ffc247",
  sea_foam: "#e8fbff",
  siren_song: "#c79bff",
  seaweed_brew: "#3f8f4f",
  squid_ink: "#35345e",
  amber_ale: "#f39a3d",
  red_tide: "#e0402f",
  high_spirits: "#ff9ed2",
  shipwreck: "#8a5a3a",
  double_vision: "#9fe04f",
  pirates_purse: "#ffd76a",
  message: "#cfe9e4",
  moonshine: "#dfe6ff",
};
const suitSigns = { clubs: "♣", spades: "♠", diamonds: "♦", hearts: "♥" };
const signs = {
  high_spirits: "+1",
  shipwreck: "×",
  double_vision: "2",
  pirates_purse: "$",
  moonshine: "★",
  message: "?",
};
export function bottleArt({ id, dye }) {
  const sign = suitSigns[dye] ?? signs[id];
  const body = "M40 8h20v22c14 6 21 17 21 30v24q0 9-9 9H28q-9 0-9-9V60c0-13 7-24 21-30Z";
  const note =
    id === "message"
      ? `<path d="M36 50h28v30H36Z" fill="#fff3d2" stroke-width="3.500"/>${lines("M42 59h16M42 66h16M42 73h9", ink, 3)}`
      : `<circle cx="50" cy="67" r="17" fill="#fff8ea" stroke-width="3.500"/>${
          sign
            ? `<text x="50" y="75" font-size="23" font-weight="800" text-anchor="middle" stroke="none" fill="${"diamonds hearts".includes(dye ?? "-") ? "#d8321f" : ink}">${sign}︎</text>`
            : `<circle cx="50" cy="67" r="9" fill="${drinks[id]}" stroke-width="3"/>`
        }`;
  return frame(
    `<path d="${body}" fill="#d9f4ee"/><path d="M22 52q14-8 28 0t28 0q3 4 3 8v24q0 9-9 9H28q-9 0-9-9V60q0-4 3-8Z" fill="${drinks[id]}" stroke-width="3"/>
     ${note}${over(body)}<path d="M38 5h24v11H38Z" fill="#b5764a"/>${shine("M29 47q3-7 9-10")}`,
    "bottle",
  );
}

/** A star lifts one kind of hand. Its number says how many cards that takes. */
export const starArt = () =>
  frame(
    `<path d="M50 6q5 0 7 6l8 19 21 1q12 2 4 12L74 59l6 21q2 12-9 7L50 76 29 87q-11 5-9-7l6-21L10 44q-8-10 4-12l21-1 8-19q2-6 7-6Z" fill="#ff8a5c"/>
     ${[0, 72, 144, 216, 288].map((r) => `<g transform="rotate(${r} 50 50)" fill="#ffd9b8" stroke="none"><circle cx="50" cy="20" r="3.400"/><circle cx="50" cy="30" r="2.600"/></g>`).join("")}
     ${eye(42, 48, 6)}${eye(58, 48, 6)}<path d="M43 60q7 6 14 0" fill="none" stroke-width="3.500"/>`,
    "star",
  );

/** Your castle. It stands on the sand you pile up. */
export const castle = `<svg class="ht-art" viewBox="0 0 120 92" aria-hidden="true"><g stroke="${ink}" stroke-width="4.500" stroke-linejoin="round" stroke-linecap="round" fill="#f3cf8e">
  <path d="M60 22V3" fill="none"/><path d="M60 3l19 6-19 7Z" fill="#ff4b33"/>
  <path d="M44 90V30h-3V20h8v5h7v-5h8v5h7v-5h8v10h-3v60Z"/>
  <path d="M12 90V52H9V42h8v5h6v-5h8v5h6v-5h8v10h-3v38ZM78 90V52h-3V42h8v5h6v-5h8v5h6v-5h8v10h-3v38Z"/>
  <path d="M52 90V72q8-11 16 0v18Z" fill="#8a5a34"/><path d="M57 44q3-5 6 0v9h-6ZM24 64q3-5 6 0v8h-6ZM90 64q3-5 6 0v8h-6Z" fill="${ink}" stroke-width="2"/>
  <path d="M47 60h.1M71 38h.1M36 82h.1M84 82h.1M17 80h.1M104 72h.1" stroke="#d09a55" stroke-width="5"/></g></svg>`;

const guests = {
  octopus: `<path d="M24 58C12 34 26 10 50 10s38 24 26 48q4 12 14 12 4 8-4 10-10 2-16-8 0 12 6 16-2 8-10 4-6-6-6-14-2 12 2 18-6 6-10 0-4 6-10 0 4-6 2-18 0 8-6 14-8 4-10-4 6-4 6-16-6 10-16 8-8-2-4-10 10 0 14-12Z" fill="#e2765a"/>${eye(39, 38, 8)}${eye(61, 38, 8)}<path d="M43 54q7 5 14 0" fill="none" stroke-width="3.500"/>`,
  walrus: `<path d="M12 88C8 40 24 10 50 10s42 30 38 78Q50 98 12 88Z" fill="#a9745a"/>${eye(38, 36, 5)}${eye(62, 36, 5)}<path d="M40 60v27q-6 0-8-8l-1-17ZM60 60v27q6 0 8-8l1-17Z" fill="#fff"/><path d="M50 48c-10-6-26 0-26 10s16 12 26 4c10 8 26 6 26-4s-16-16-26-10Z" fill="#e3b795"/><path d="M43 46q7-6 14 0-3 6-7 6t-7-6Z" fill="${ink}"/>${lines("M34 58h.1M41 60h.1M59 60h.1M66 58h.1", ink, 4)}`,
  shark: `<path d="M50 6q10 18 14 30 26 6 28 30-14 0-20-6-4 24-22 34-18-10-22-34-6 6-20 6 2-24 28-30Q40 24 50 6Z" fill="#7f97a8"/><path d="M34 62q16-10 32 0-4 20-16 27-12-7-16-27Z" fill="#fff"/><path d="M36 63l5 8 5-7 4 8 5-8 5 7 4-8" fill="#fff" stroke-width="3"/>${eye(39, 47, 5)}${eye(61, 47, 5)}`,
  lobster: `<path d="M34 34 18 16M66 34l16-18M30 58l-16 6M31 70l-14 12M70 58l16 6M69 70l14 12" fill="none" stroke-width="6"/><path d="M50 26c14 0 20 14 20 30 0 20-8 36-20 36S30 76 30 56c0-16 6-30 20-30Z" fill="#c8213a"/><path d="M4 26C0 8 14 0 26 8L18 18l14-2c4 14-8 24-18 20-6-2-9-5-10-10ZM96 26C100 8 86 0 74 8l8 10-14-2c-4 14 8 24 18 20 6-2 9-5 10-10Z" fill="#c8213a"/>${lines("M34 62q16 8 32 0M36 74q14 7 28 0", ink)}${eye(42, 44, 6)}${eye(58, 44, 6)}<path d="M34 34l12 6M66 34l-12 6" fill="none" stroke-width="5"/>`,
};
const lent = {
  squid: ["squid", "#a58be0"],
  jellyfish: ["jelly", "#f7a6d8"],
  whale: ["whale", "#6fb1e0"],
  eel: ["serpent", "#8fbf4f"],
  turtle: ["turtle", "#5fae6b"],
  gull: ["gull", "#f4f1e6"],
  parrotfish: ["fish", "#33b8c4"],
  stingray: ["manta", "#8a93b8"],
};
export const guestArt = (id) =>
  guests[id]
    ? frame(guests[id], "guest")
    : `<span class="ht-art ht-guest-art ht-lent" style="color:${lent[id][1]}">${glyph(lent[id][0])}</span>`;
