import { letter, t } from "./text.js";

// The page icon, which the offline edition carries inside the file. Use this
// address for every crab a script draws.
export const crab = document.querySelector("link[rel=icon]").href;

const icons = {
  grid: '<rect x="3" y="3" width="7" height="7" rx="1.5"/><rect x="14" y="3" width="7" height="7" rx="1.5"/><rect x="3" y="14" width="7" height="7" rx="1.5"/><rect x="14" y="14" width="7" height="7" rx="1.5"/>',
  search: '<circle cx="10.5" cy="10.5" r="7"/><path d="m16 16 5 5"/>',
  help: '<circle cx="12" cy="12" r="9.5"/><path d="M9 9a3 3 0 0 1 6 0c0 2.3-3 2.5-3 4.4m0 3.2v.1"/>',
  info: '<circle cx="12" cy="12" r="9.5"/><path d="M12 11v5m0-9v.1"/>',
  upload: '<path d="M12 15V3m-5 5 5-5 5 5M4 14v4a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-4"/>',
  download: '<path d="M12 3v12m-5-5 5 5 5-5M4 14v4a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-4"/>',
  reset: '<path d="M4 10a8.5 8.5 0 1 1 2 8M3 4v6h6"/>',
  pencil: '<path d="m3.5 20.5 1-5L17 3a1.5 1.5 0 0 1 2 0l2 2a1.5 1.5 0 0 1 0 2L8.5 19.5zm11-15 4 4"/>',
  minus: '<path d="M5 12h14"/>',
  plus: '<path d="M5 12h14m-7-7v14"/>',
  close: '<path d="m5 5 14 14m0-14L5 19"/>',
  shuffle: '<path d="M3 6h3c4 0 8 12 12 12h3m-3 3 3-3-3-3M3 18h3q2 0 4-3m4-6q2-3 4-3h3m-3-3 3 3-3 3"/>',
  play: '<path fill="currentColor" d="M6 4q0-2 2-1l13 8q1.5 1 0 2L8 21q-2 1-2-1Z"/>',
  arrow: '<path d="m9 5 7 7-7 7"/>',
  cards: '<rect x="8" y="6" width="12" height="15" rx="2"/><path d="m5 17-2-12a2 2 0 0 1 2-2l9-1 1 1"/>',
  health:
    '<path fill="currentColor" stroke="none" d="M12 22 3 13Q-2 7 4 3C7 1 10 2 12 5Q15 0 20 3C24 6 23 10 21 13Z"/>',
  mana: '<path fill="currentColor" d="m12 2 8 10-8 10-8-10z"/><path d="M12 4v14l-6-6z" stroke="none" fill="#fff" opacity=".58"/>',
  sound:
    '<path fill="currentColor" d="M4 9h4l5-5v16l-5-5H4Z"/><path d="M16.5 8.500a5 5 0 0 1 0 7M19 5.500a9 9 0 0 1 0 13"/>',
  note: '<path d="M9 18V5l11-2v13"/><circle cx="6" cy="18" r="3" fill="currentColor"/><circle cx="17" cy="16" r="3" fill="currentColor"/>',
  check: '<path d="m4 12 5 5 11-11"/>',
};
export const icon = (key) =>
  `<svg aria-hidden="true" class="i i-${key}" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round">${icons[key] || ""}</svg>`;
export const back = '<span class="back" aria-hidden="true"><i>♦</i></span>';
export function waves() {
  const curves = Array.from(
    { length: 44 },
    (_, i) =>
      `<path d="M-50 ${i * 11 - 54} C100 ${i * 14 - 185} 184 ${i * 10 - 8} 302 ${i * 10 - 40} S580 ${i * 7 + 135} 850 ${i * 14 - 75}"/>`,
  ).join("");
  return `<svg class="waves" viewBox="0 0 800 384" preserveAspectRatio="none" aria-hidden="true"><g fill="none" stroke="currentColor" stroke-width=".95">${curves}</g></svg>`;
}

// Suit shapes are drawn around the origin so the lower pips can be reversed.
const shapes = {
  S: "M0-11C-6-4-10-2-10 3A5.7 5.7 0 0 0-1.6 7Q-2 10-5 12H5Q2 10 1.6 7A5.7 5.7 0 0 0 10 3C10-2 6-4 0-11",
  H: "M0 11C-21-5-6-17 0-7C6-17 21-5 0 11",
  D: "M0-12 9 0 0 12-9 0Z",
  C: "M0-11A5.6 5.6 0 0 1 4-1.5A5.5 5.5 0 1 1 1.6 7Q2 10 5 12H-5Q-2 10-1.6 7A5.5 5.5 0 1 1-4-1.5A5.6 5.6 0 0 1 0-11",
};
const suits = { S: t`spades`, D: t`diamonds`, H: t`hearts`, C: t`clubs` };
const ranks = { A: t`Ace`, T: "10", J: t`Jack`, Q: t`Queen`, K: t`King` };
export const spoken = ([r, s]) => t`${ranks[r] || r} of ${suits[s]}`;
const figure = (r) => (r === "T" ? "10" : letter(r));
const color = (s) => ("HD".includes(s) ? "red" : "black");
function pip(s, x, y, size, down = false) {
  return `<path transform="translate(${x} ${y}) scale(${down ? -size : size})" d="${shapes[s]}" fill="currentColor"/>`;
}
export function mini([r, s]) {
  return `<span class="mini ${color(s)}" title="${spoken([r, s])}">${figure(r)}<svg aria-hidden="true" width="13" height="14" viewBox="-12 -12 24 24">${pip(s, 0, 0, 1)}</svg></span>`;
}

function numbers(r, s) {
  const count = r === "T" ? 10 : Number(r);
  if (r === "A") return pip(s, 60, 84, 2.7);
  const rows = count < 4 ? [32, 136] : count < 6 ? [32, 136] : count < 9 ? [32, 84, 136] : [32, 67, 101, 136];
  let out = "";
  for (const x of count < 4 ? [60] : [37, 83]) {
    for (const y of rows) out += pip(s, x, y, count >= 9 ? 1.03 : 1.15, y > 84);
  }
  if ([3, 5, 9].includes(count)) out += pip(s, 60, 84, count === 9 ? 1.03 : 1.15);
  if ([7, 8, 10].includes(count)) out += pip(s, 60, count === 10 ? 49 : 58, 1.15);
  if ([8, 10].includes(count)) out += pip(s, 60, count === 10 ? 119 : 110, 1.15, true);
  return out;
}

function court(r, s) {
  const cap = {
    J: '<path d="M37 59q-8-20 1-20l8 3q14-17 28 0l8-3q9 0 1 20q-23-8-46 0" fill="#123836"/><path d="M40 53q19-7 40 0" fill="none" stroke="#f4b24c" stroke-width="2"/><circle cx="60" cy="43" r="3" fill="#fff1cd"/>',
    Q: '<path d="M46 57 40 39 52 47 60 34 68 47 80 39 74 57Z"/><circle cx="40" cy="38" r="3"/><circle cx="60" cy="33" r="3"/><circle cx="80" cy="38" r="3"/><path d="m60 43 4 5-4 5-4-5Z" fill="#e24f32"/>',
    K: '<path d="M42 57 38 35 50 42 60 31 70 42 82 35 78 57Z"/><path d="M42 50H78M44 54H76"/><path d="m60 36 4 5-4 5-4-5Z" fill="#227675"/>',
  }[r];
  return `<rect x="22" y="12" width="76" height="144" rx="38" fill="none" stroke="currentColor" opacity=".6"/>
    <rect x="26" y="16" width="68" height="136" rx="34" fill="${color(s) === "red" ? "#ffdfb6" : "#cae7dd"}"/>
    <path d="M26 101Q36 92 44 101T61 101T78 101T94 101V118A34 34 0 0 1 26 118Z" fill="currentColor" opacity=".12"/>
    <path d="M27 109q8-6 16 0t17 0t17 0t16 0M40 134l2 2 2-2-2-2ZM76 134l2 2 2-2-2-2Z" fill="none" stroke="currentColor" opacity=".6"/>
    ${pip(s, 60, 129, 1.1)}
    <image href="${crab}" x="16" y="54" width="88" height="59"/>
    <g fill="#fabc47" stroke="#112f2c" stroke-width="1.7" stroke-linejoin="round">${cap}</g>`;
}

export function face([r, s]) {
  const corner = `<text x="13" y="24" font-size="${r === "T" ? 20 : 24}" font-weight="bold" text-anchor="middle" fill="currentColor">${figure(r)}</text>${pip(s, 13, 37, 0.74)}`;
  return `<svg aria-hidden="true" class="face ${color(s)}" viewBox="0 0 120 168">${corner}<g transform="rotate(180 60 84)">${corner}</g>
    ${"JQK".includes(r) ? court(r, s) : numbers(r, s)}</svg>`;
}
