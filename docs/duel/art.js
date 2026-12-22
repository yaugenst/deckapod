// Small original drawings for the duel, one per subject. Cards share them and
// take their color from the crew that owns the card.
export const line =
  'fill="none" stroke="currentColor" stroke-width="3.4" stroke-linecap="round" stroke-linejoin="round"';
export const eye = (x, y, r = 2.4) =>
  `<circle cx="${x}" cy="${y}" r="${r}" fill="#fff"/><circle cx="${x}" cy="${y}" r="${r / 2}" fill="#132f33"/>`;
const crab = `<path d="M14 30C4 27 3 15 12 11c-1 5 1 7 4 8 1-3 4-5 7-4 1 7-3 12-7 14M50 30c10-3 11-15 2-19 1 5-1 7-4 8-1-3-4-5-7-4-1 7 3 12 7 14"/><path ${line} d="M17 43 9 49M20 48l-5 7M47 43l8 6M44 48l5 7M26 27v-6M38 27v-6"/><path d="M12 39c0-9 9-14 20-14s20 5 20 14-9 13-20 13-20-4-20-13Z"/>${eye(26, 20, 3.4)}${eye(38, 20, 3.4)}<path d="M26 42q6 5 12 0" fill="none" stroke="#fff" stroke-width="2.4" stroke-linecap="round"/>`;
const waves = `<path ${line} d="M7 52q6-6 12 0t13 0 12 0 13 0" opacity=".5"/>`;

const glyphs = {
  crab,
  pearl: `<path d="M8 36c4 13 15 18 24 18s20-5 24-18Z"/><path d="M8 30C12 17 23 11 32 11s20 6 24 19q-24-7-48 0Z" opacity=".55"/><circle cx="32" cy="33" r="9" fill="#fff"/><circle cx="29" cy="30" r="2.6" fill="#dfe9ea"/>`,
  ghost: `<path d="M14 54V29C14 17 22 9 32 9s18 8 18 20v25l-6-5-6 5-6-5-6 5-6-5Z" opacity=".85"/>${eye(26, 28, 4)}${eye(39, 28, 4)}<ellipse cx="32.5" cy="39" rx="3.5" ry="4.5" fill="#132f33"/>`,
  hat: `<path d="M5 45c8-3 10-10 12-22 4 5 9 2 15-7 6 9 11 12 15 7 2 12 4 19 12 22-9 8-45 8-54 0Z"/><path d="M17 38q15 7 30 0" fill="none" stroke="#fff" stroke-width="3" opacity=".7"/>`,
  coral: `<path ${line} stroke-width="6" d="M32 56V26M32 44 18 34V22M32 38l14-9V17M18 32l-8-6M46 27l9-4M32 26l-6-9M32 26l7-12"/>`,
  wave: `<path d="M5 53V41C8 21 21 10 36 11c10 1 17 8 17 16-4-6-12-7-16-2-5 7 2 19 22 20v8Z"/><path d="M14 46c1-14 8-24 20-26M24 47c0-8 2-13 6-17" fill="none" stroke="#fff" stroke-width="2.600" stroke-linecap="round" opacity=".6"/>`,
  bolt: `<path d="M37 5 13 36h15l-5 23 28-34H34Z"/>`,
  shell: `<path d="M32 9c15 0 25 12 25 25L39 53H25L7 34C7 21 17 9 32 9Z"/><path d="M32 12v38M20 15l8 35M44 15l-8 35M11 26l14 24M53 26 39 50" stroke="#fff" stroke-width="2.200" opacity=".55"/>`,
  coin: `<circle cx="32" cy="32" r="23"/><circle cx="32" cy="32" r="16.5" fill="none" stroke="#fff" stroke-width="2.400" opacity=".7"/><path d="M32 22v20M26 27h12M26 37h12" stroke="#fff" stroke-width="3" stroke-linecap="round"/>`,
  flea: `<path ${line} d="M20 42 9 54M29 46l-5 11M40 45l8 11M47 38l10 7M44 20l9-9M38 18l3-11"/><ellipse cx="32" cy="33" rx="18" ry="14" transform="rotate(-24 32 33)"/>${eye(42, 25, 3)}<path d="M20 31q6 4 8 13M27 25q8 4 10 16" fill="none" stroke="#fff" stroke-width="2" opacity=".55"/>`,
  fish: `<path d="M5 19 20 30q12-15 27-10 9 3 13 12-4 9-13 12-15 5-27-10L5 45q6-13 0-26Z"/>${eye(48, 29, 3)}<path d="M37 24q-5 8 0 16M30 30q-3 2 0 4" fill="none" stroke="#fff" stroke-width="2.200" opacity=".6"/>`,
  gull: `<path d="M4 23c11-6 19-3 26 7C35 16 46 10 60 13 50 17 46 24 43 33c-3 10-13 14-23 11l-10 5 4-9C22 38 20 27 4 23Z"/>${eye(37, 31, 2.4)}<path d="m43 33 9 2-9 3Z" fill="#f2a63b"/>`,
  puffer: `<path ${line} d="M32 13V5M16 18l-6-6M48 18l6-6M11 34H3M53 34h8M17 49l-6 6M47 49l6 6M32 54v7"/><circle cx="32" cy="34" r="20"/>${eye(24, 29, 4)}${eye(40, 29, 4)}<ellipse cx="32" cy="42" rx="5" ry="3.400" fill="#fff" opacity=".8"/>`,
  drum: `<path d="M11 25v22c0 5 9 9 21 9s21-4 21-9V25Z"/><ellipse cx="32" cy="25" rx="21" ry="8.5"/><ellipse cx="32" cy="25" rx="16" ry="5.5" fill="#fff" opacity=".75"/><path d="m13 32 8 21 11-19 11 19 8-21" fill="none" stroke="#fff" stroke-width="2" opacity=".55"/><path ${line} d="M9 7l17 15M55 7 38 22"/>`,
  harpoon: `<path ${line} stroke-width="4.5" d="M10 54 44 20"/><path d="M57 7 53 30 45 25 34 11Z"/><path ${line} d="M12 44q-8 4-4 13 9 4 13-4"/>`,
  bottle: `<path d="M26 6h12v12c9 4 13 11 13 20v13c0 4-3 7-7 7H20c-4 0-7-3-7-7V38c0-9 4-16 13-20Z"/><path d="M32 30v18M23 39h18" stroke="#fff" stroke-width="5" stroke-linecap="round"/>`,
  turtle: `<path d="M9 42C9 26 19 17 31 17s22 9 22 25Z"/><path d="M50 32c3-7 12-6 12 1 0 6-5 9-10 9H8c-3 0-5 1-6 3 1-7 5-9 10-8M14 42l-3 10h9l3-10M40 42l3 10h9l-3-10"/>${eye(57, 32, 2)}<path d="M20 40l5-12h12l5 12M25 28l-5-6M37 28l5-6" fill="none" stroke="#fff" stroke-width="2.200" opacity=".6"/>`,
  manta: `<path d="M32 13q7 0 9 7 12 3 19 17-13-3-19 4-5 6-9 6t-9-6q-6-7-19-4 7-14 19-17 2-7 9-7Z"/><path ${line} d="M32 46q0 8 6 14"/>${eye(27, 24, 2.2)}${eye(37, 24, 2.2)}`,
  map: `<path d="M6 15l17-6 18 6 17-6v40l-17 6-18-6-17 6Z"/><path d="M23 10v39M41 16v38" stroke="#fff" stroke-width="2" opacity=".5"/><path d="M13 39q7-9 12-3t11-3" fill="none" stroke="#fff" stroke-width="2.600" stroke-dasharray="3 4"/><path d="m44 22 8 8m0-8-8 8" stroke="#fff" stroke-width="3.400" stroke-linecap="round"/>`,
  cannon: `<path d="M9 31 47 13l9 15-37 21Z"/><path d="M44 10l6-3 12 21-6 3Z"/><circle cx="21" cy="46" r="11"/><circle cx="21" cy="46" r="4.5" fill="#fff" opacity=".8"/>`,
  squid: `<path d="M32 4c9 8 14 15 14 22 0 6-2 10-4 13H22c-2-3-4-7-4-13C18 19 23 12 32 4Z"/><path ${line} stroke-width="4" d="M23 38q-2 9-12 9M27 40q0 13-9 18M32 40v19M37 40q0 13 9 18M41 38q2 9 12 9"/>${eye(26, 29, 3.4)}${eye(38, 29, 3.4)}`,
  captain: `<path d="M8 25C10 12 22 6 32 6s22 6 24 19q-24-9-48 0Z"/><path d="M16 27q16-5 32 0v9c0 13-7 22-16 22s-16-9-16-22Z" opacity=".75"/><path d="M19 32h13v3q-2 6-7 6t-6-9Z" fill="#132f33"/>${eye(41, 35, 2.6)}<path d="M25 48q7 4 14 0" fill="none" stroke="#fff" stroke-width="2.600" stroke-linecap="round"/><circle cx="32" cy="15" r="3.400" fill="#fff"/>`,
  whale: `<path d="M4 34c0-13 13-19 27-17 12 2 17 10 21 10 3 0 4-5 2-10 7 1 9 6 7 12-2 5-6 6-8 11-4 10-14 14-25 14C13 54 4 46 4 34Z"/><path d="M7 41q16 8 33 3" fill="none" stroke="#fff" stroke-width="2.400" opacity=".6"/>${eye(17, 32, 2.6)}<path ${line} d="M24 13q0-7-6-7M24 13q0-7 6-7"/>`,
  serpent: `<path ${line} stroke-width="7" d="M7 53q6-22 14-8t14-4 14 12"/><path d="M34 40C31 24 34 9 47 8c8 0 14 5 14 10 0 4-5 6-12 5-6 0-7 7-7 18Z"/>${eye(49, 15, 2.6)}<path d="m42 9-3-6 8 4" />`,
  eggs: `<ellipse cx="20" cy="39" rx="11" ry="14"/><ellipse cx="44" cy="39" rx="11" ry="14"/><ellipse cx="32" cy="27" rx="11" ry="14" opacity=".75"/><path d="m24 26 5 4 4-5 4 5 5-3" fill="none" stroke="#fff" stroke-width="2.200"/>${waves}`,
  helmet: `<path d="M9 42C9 24 19 14 32 14s23 10 23 28Z"/><path d="M5 40h54v8H5Z"/><path d="M29 6h6v32h-6Z" opacity=".7"/><circle cx="17" cy="44" r="2" fill="#fff"/><circle cx="47" cy="44" r="2" fill="#fff"/>`,
  hermit: `<path d="M34 8c14 0 22 10 22 21S48 49 36 49 16 41 16 31s7-15 15-15 12 6 12 12-4 9-9 9"/><path d="M34 37c-5 0-7-3-7-6s2-5 5-5" fill="none" stroke="#fff" stroke-width="2.600" opacity=".7"/><path ${line} d="M22 45 9 48M26 49l-9 8M36 49l1 9"/>${eye(12, 38, 3)}<path ${line} d="m14 40 7 4"/>`,
  claw: `<path d="M13 58c-6-14-3-27 8-34C17 14 23 6 33 4c-2 8 0 12 5 15 1-6 6-10 13-10 6 14 0 26-12 31-8 3-12 9-12 18Z"/>`,
  jelly: `<path d="M9 31C9 17 19 8 32 8s23 9 23 23q-6 5-11 0-6 5-12 0-6 5-12 0-5 5-11 0Z"/><path ${line} d="M18 37q4 6 0 11t1 9M28 38q4 7 0 11t1 9M39 37q-4 6 0 11t-1 9M48 36q-3 6 0 10"/>${eye(25, 22, 2.8)}${eye(39, 22, 2.8)}`,
  ice: `<path ${line} stroke-width="4.5" d="M32 5v54M9 18l46 28M55 18 9 46M25 9l7 7 7-7M25 55l7-7 7 7M9 27l9-3-1-9M55 37l-9 3 1 9M55 27l-9-3 1-9M9 37l9 3-1 9"/>`,
  cloud: `<path d="M17 39C8 39 4 33 5 27s6-9 11-8C18 11 25 7 32 8s12 6 13 12c8-1 14 3 14 10s-5 9-11 9Z"/><path d="M29 36 20 49h8l-4 11 15-16h-8l5-8Z" fill="#f2b33b"/>`,
  spiral: `<path ${line} stroke-width="5" d="M34 33c-3 3-8 1-8-4 0-7 8-10 14-7 9 4 9 16 1 21-11 7-26 0-27-13C13 15 27 5 42 9c8 2 14 8 16 16M10 48c8 9 24 12 36 6"/>`,
  anemone: `<path d="M19 40h26l4 18H15Z"/><path ${line} stroke-width="4.800" d="M22 40Q20 26 8 24M27 40q0-16-8-26M32 40V9M37 40q0-16 8-26M42 40q2-14 14-16"/><path d="M20 48h24" stroke="#fff" stroke-width="2.400" opacity=".5"/>`,
  rat: `<path d="M50 40c0-12-10-18-21-18-5-8-15-5-14 3C10 28 6 35 4 41c4 6 12 8 20 8h20c4 0 6-4 6-9Z"/>${eye(17, 34, 2.4)}<circle cx="4.5" cy="41" r="2.5" fill="#e98b7a"/><path ${line} d="M49 43c10 2 12-8 5-12s-4-13 5-12"/>`,
  anchor: `<path ${line} stroke-width="5.5" d="M32 21v35M20 28h24M8 38c2 12 11 18 24 18s22-6 24-18"/><circle cx="32" cy="13" r="6.5" ${line.replace("3.4", "5")}/><path d="m3 42 5-12 8 10ZM61 42l-5-12-8 10Z"/>`,
  chest: `<path d="M7 29c0-11 6-16 13-16h24c7 0 13 5 13 16Z"/><path d="M7 32h50v22H7Z"/><path d="M26 27h12v13H26Z" fill="#f2b33b"/><circle cx="32" cy="33" r="2.600" fill="#132f33"/>`,
  lantern: `<path ${line} d="M22 14q10-13 20 0"/><path d="M20 14h24v6H20ZM18 52h28v6H18Z"/><path d="M20 22h24l3 28H17Z" opacity=".5"/><path d="M32 27c6 7 8 10 8 14s-4 7-8 7-8-3-8-7 2-7 8-14Z" fill="#f6b73f"/>`,
  keg: `<path d="M18 12h28q8 20 0 42H18q-8-22 0-42Z"/><path d="M15 23h34M15 43h34" stroke="#fff" stroke-width="3" opacity=".6"/><path ${line} d="M34 12q0-8 9-7"/><circle cx="47" cy="5" r="3.600" fill="#f6933f"/><circle cx="32" cy="33" r="5.5" fill="#fff" opacity=".85"/>`,
  heart: `<path d="M32 57C8 40 3 28 8 17 13 7 27 7 32 19 37 7 51 7 56 17c5 11 0 23-24 40Z"/><path d="M32 27v18M25 37l7 8 7-8" fill="none" stroke="#fff" stroke-width="3.400" stroke-linecap="round" stroke-linejoin="round"/>`,
  siren: `<path d="M20 22c0-10 5-16 13-16s14 6 14 15c0 13 5 15 9 20-8 3-12 1-14-3l-6 6c-8 6-12 8-12 14-6-2-8-7-5-12-7 2-12 0-14-4 9-1 14-7 15-20Z"/><circle cx="33" cy="20" r="8" fill="#ffe3c8"/>${eye(30, 20, 1.8)}${eye(37, 20, 1.8)}<path d="M31 25q2.5 2 5 0" fill="none" stroke="#b4433c" stroke-width="1.600"/>`,
  ship: `<path d="M5 41h54l-8 14H14Z"/><path d="M29 5h4v35h-4Z"/><path d="M35 9q16 4 17 26H35ZM27 13q-13 4-16 22h16Z" opacity=".7"/><path d="m33 5 11 3-11 4Z"/>`,
};

export const drawing = (markup) =>
  `<svg class="glyph" viewBox="0 0 64 64" aria-hidden="true" fill="currentColor">${markup}</svg>`;
export const glyph = (name) => drawing(glyphs[name] || glyphs.wave);
export const portrait = crab;
