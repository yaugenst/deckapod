// A handful of soft sounds for the things that matter: a card lands, a blow
// lands, your turn, the end. The rest of the table is silent. They are made on
// the spot, so there is nothing to download. Browsers allow sound only after a
// click or a key.
import { t } from "./text.js";

const store = "deckapod.sound";
const wants = { effects: true, music: false };
try {
  Object.assign(wants, JSON.parse(localStorage.getItem(store)));
} catch {
  // Private windows can refuse storage. The choice then lasts for this visit.
}
let ctx, out, dry, wet, hiss, tunes;

function start() {
  if (ctx || !globalThis.AudioContext) return;
  ctx = new AudioContext();
  build(ctx);
}
function build(context) {
  ctx = context;
  out = ctx.createDynamicsCompressor();
  out.threshold.value = -16;
  out.ratio.value = 5;
  const master = ctx.createGain();
  master.gain.value = 0.9;
  out.connect(master).connect(ctx.destination);
  dry = ctx.createGain();
  dry.connect(out);
  // A short, dull echo, like a room under water.
  const room = ctx.createConvolver();
  const length = Math.round(ctx.sampleRate * 0.9);
  const echo = ctx.createBuffer(2, length, ctx.sampleRate);
  for (let c = 0; c < 2; c++) {
    const data = echo.getChannelData(c);
    let low = 0;
    for (let i = 0; i < length; i++) {
      low += ((Math.random() * 2 - 1) * (1 - i / length) ** 3 - low) * 0.35;
      data[i] = low;
    }
  }
  room.buffer = echo;
  wet = ctx.createGain();
  wet.gain.value = 0.5;
  wet.connect(room).connect(out);
  hiss = ctx.createBuffer(1, ctx.sampleRate, ctx.sampleRate);
  const noise = hiss.getChannelData(0);
  for (let i = 0; i < noise.length; i++) noise[i] = Math.random() * 2 - 1;
  tunes = ctx.createGain();
  tunes.gain.value = 0;
  tunes.connect(dry);
  tunes.connect(wet);
}

function envelope(gain, at, attack, length) {
  const g = ctx.createGain();
  g.gain.setValueAtTime(0.0001, at);
  g.gain.exponentialRampToValueAtTime(gain, at + attack);
  g.gain.exponentialRampToValueAtTime(0.0001, at + attack + length);
  return g;
}
function send(node, echo, to) {
  node.connect(to ?? dry);
  if (echo && !to) {
    const g = ctx.createGain();
    g.gain.value = echo;
    node.connect(g).connect(wet);
  }
}
function tone(
  f,
  { to = f, type = "sine", at = 0, length = 0.2, gain = 0.2, attack = 0.004, echo = 0.2, low, into } = {},
) {
  const t = Math.max(ctx.currentTime + at, 0);
  const wave = ctx.createOscillator();
  wave.type = type;
  wave.frequency.setValueAtTime(f, t);
  if (to !== f) wave.frequency.exponentialRampToValueAtTime(to, t + attack + length);
  let node = wave;
  if (low) {
    node = ctx.createBiquadFilter();
    node.frequency.value = low;
    wave.connect(node);
  }
  const g = envelope(gain, t, attack, length);
  send(node.connect(g), echo, into);
  wave.start(t);
  wave.stop(t + attack + length + 0.05);
}
function noise({
  f = 1000,
  to = f,
  type = "bandpass",
  q = 1,
  at = 0,
  length = 0.1,
  gain = 0.2,
  attack = 0.003,
  echo = 0.15,
  into,
} = {}) {
  const t = Math.max(ctx.currentTime + at, 0);
  const source = ctx.createBufferSource();
  source.buffer = hiss;
  source.loop = true;
  const filter = ctx.createBiquadFilter();
  filter.type = type;
  filter.Q.value = q;
  filter.frequency.setValueAtTime(f, t);
  if (to !== f) filter.frequency.exponentialRampToValueAtTime(to, t + attack + length);
  const g = envelope(gain * 2.6, t, attack, length); // Filtered noise is quiet.
  source.connect(filter);
  send(filter.connect(g), echo, into);
  source.start(t, Math.random() * 0.8);
  source.stop(t + attack + length + 0.05);
}
const jitter = (x, by = 0.06) => x * (1 + (Math.random() * 2 - 1) * by);
const mallet = (f, at, gain = 0.14, into) => {
  tone(f, { at, gain, length: 0.34, echo: 0.35, into });
  tone(f * 3.93, { at, gain: gain * 0.3, length: 0.06, into });
};

const effects = {
  card(weight = 1) {
    tone(jitter(150 - weight * 5), { to: 70, length: 0.07, gain: 0.13 });
    noise({ f: 700, type: "lowpass", length: 0.045, gain: 0.07 });
  },
  hit(n = 1) {
    const force = Math.min(1, n / 9);
    tone(jitter(120 - force * 30), { to: 48, length: 0.1 + force * 0.06, gain: 0.15 + force * 0.12 });
    noise({ f: 520, type: "lowpass", length: 0.05, gain: 0.07 + force * 0.05 });
  },
  // One step of a count. Each is a little higher than the last.
  count(n = 0, what) {
    const f = 294 * 2 ** ((12 * Math.floor(Math.min(n, 19) / 5) + [0, 2, 4, 7, 9][Math.min(n, 19) % 5]) / 12);
    mallet(f, 0, 0.035);
    if (what === "times") mallet(f * 1.5, 0.03, 0.035);
  },
  splash(force = 1) {
    noise({ f: 1100, to: 260, type: "lowpass", length: 0.22 + force * 0.12, gain: 0.04 + force * 0.03 });
    tone(jitter(110), { to: 60, length: 0.12, gain: 0.08 + force * 0.05 });
  },
  turn() {
    mallet(392, 0, 0.05);
    mallet(523, 0.1, 0.05);
  },
  win() {
    for (const [i, f] of [392, 494, 587, 784].entries()) mallet(f, i * 0.13, 0.07);
  },
  lose() {
    for (const [i, f] of [392, 349, 294].entries()) mallet(f, i * 0.2, 0.06);
  },
};

const heard = {};
const gaps = { count: 0.045 };
/** Play an effect by name. Before the first click there is nothing to hear. */
export function play(name, ...args) {
  if (!ctx || !wants.effects || document.hidden) return;
  // Several blows at once make one sound.
  if (ctx.currentTime - (heard[name] ?? -1) < (gaps[name] ?? 0.15)) return;
  heard[name] = ctx.currentTime;
  effects[name](...args);
}

// ── A shanty that never ends ────────────────────────────────────
// Three beats to the bar: bass, chord, chord. The tune wanders over notes of
// the chord, repeats its first idea, and gets busier as a match tightens.
const chords = {
  Dm: [38, [62, 65, 69]],
  Gm: [43, [62, 67, 70]],
  Bb: [46, [62, 65, 70]],
  C: [36, [64, 67, 72]],
  A: [45, [61, 64, 69]],
  F: [41, [60, 65, 69]],
};
const song = "Dm Dm Gm Dm Bb F Gm A Dm Dm Gm Dm Bb C Dm Dm F C Dm A Bb F Gm A".split(" ");
const hertz = (note) => 440 * 2 ** ((note - 69) / 12);
const beat = 0.5;
let bar = 0;
let next = 0;
let loop;
let heat = 0.3;
const idea = [];

function score(length = 0.25) {
  while (next < ctx.currentTime + length) {
    const at = next - ctx.currentTime;
    const [bass, notes] = chords[song[bar % song.length]];
    tone(hertz(bass), { type: "triangle", at, length: 0.5, gain: 0.26, into: tunes });
    for (const n of [1, 2])
      for (const note of notes)
        for (const off of [0.997, 1.004])
          tone(hertz(note) * off, {
            type: "sawtooth",
            low: 1250,
            at: at + n * beat,
            attack: 0.02,
            length: 0.16,
            gain: 0.028,
            into: tunes,
          });
    if (bar % 4 < 2 || !idea.length)
      idea[bar % 2] = Array.from({ length: 6 }, (_, i) =>
        i === 0 || Math.random() < 0.28 + heat * 0.45 ? Math.floor(Math.random() * 5) : -1,
      );
    const scale = [...notes, notes[0] + 12, notes[1] + 12];
    if (bar % 12 > 1)
      for (const [i, step] of idea[bar % 2].entries())
        if (step >= 0) mallet(hertz(scale[step] + 12), at + (i * beat) / 2, 0.075, tunes);
    if (heat > 0.6)
      for (const n of [0, 1, 2])
        noise({
          f: 6000,
          type: "highpass",
          at: at + n * beat,
          length: 0.03,
          gain: n ? 0.03 : 0.06,
          into: tunes,
        });
    next += 3 * beat;
    bar++;
  }
}
function band() {
  const on = wants.music && playing && !document.hidden;
  if (!ctx) return;
  tunes.gain.setTargetAtTime(on ? 0.3 : 0, ctx.currentTime, 0.25);
  if (on && !loop) {
    next = Math.max(next, ctx.currentTime + 0.1);
    loop = setInterval(score, 90);
  } else if (!on) {
    clearInterval(loop);
    loop = undefined;
  }
}
let playing = false;
/** Tell the band whether a game is on. `level` from 0 to 1 is how tense it is. */
export function music(on, level = heat) {
  playing = on;
  heat = level;
  band();
}

/** The switches in the page header. */
export function soundButtons(icon) {
  return [
    ["effects", "sound", t`Sound`],
    ["music", "note", t`Music`],
  ]
    .map(
      ([key, sign, name]) =>
        `<button type="button" data-sound="${key}" aria-pressed="${wants[key]}" aria-label="${name}" title="${name}">${icon(sign)}</button>`,
    )
    .join("");
}
document.addEventListener("click", (e) => {
  const button = e.target.closest?.("[data-sound]");
  if (!button) return;
  const { sound } = button.dataset;
  wants[sound] = !wants[sound];
  button.setAttribute("aria-pressed", wants[sound]);
  try {
    localStorage.setItem(store, JSON.stringify(wants));
  } catch {
    // See above.
  }
  band();
  play("turn");
});
for (const type of ["pointerdown", "keydown"])
  addEventListener(
    type,
    () => {
      start();
      if (ctx?.state === "suspended") ctx.resume();
      band();
    },
    { capture: true, passive: true },
  );
document.addEventListener("visibilitychange", band);

/** For the checks: render an effect or some bars of music without a speaker. */
export async function render(what, seconds = 2) {
  const live = [ctx, out, dry, wet, hiss, tunes, next, bar];
  const offline = new OfflineAudioContext(1, 44100 * seconds, 44100);
  build(offline);
  if (what === "music") {
    tunes.gain.value = 0.3;
    next = bar = 0;
    score(seconds);
  } else effects[what]();
  const buffer = await offline.startRendering();
  [ctx, out, dry, wet, hiss, tunes, next, bar] = live;
  return buffer.getChannelData(0);
}
export const names = Object.keys(effects);
