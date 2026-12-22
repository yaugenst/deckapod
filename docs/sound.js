// Every sound is made on the spot from oscillators and noise, so there is
// nothing to download. Browsers allow sound only after a click or a key.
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
  master.gain.value = 1.7;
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
const bell = (f, at, gain = 0.09, length = 0.5) => {
  tone(f, { at, gain, length, echo: 0.5 });
  tone(f * 2.76, { at, gain: gain * 0.25, length: length * 0.4, echo: 0.5 });
};
const mallet = (f, at, gain = 0.14, into) => {
  tone(f, { at, gain, length: 0.34, echo: 0.35, into });
  tone(f * 3.93, { at, gain: gain * 0.3, length: 0.06, into });
};

const effects = {
  lift: () => noise({ f: jitter(3200), q: 2, length: 0.035, gain: 0.05 }),
  slide: () => noise({ f: jitter(1400), to: jitter(3600), q: 0.8, length: 0.11, gain: 0.16, attack: 0.03 }),
  place(weight = 1) {
    tone(jitter(170 - weight * 6), {
      to: 46,
      length: 0.2 + weight * 0.02,
      gain: Math.min(0.55, 0.26 + weight * 0.035),
    });
    noise({ f: 900, type: "lowpass", length: 0.1, gain: 0.26 });
    if (weight > 5) tone(62, { to: 34, length: 0.7, gain: 0.4 });
  },
  swing: () => noise({ f: 380, to: 2400, q: 1.1, length: 0.2, gain: 0.2, attack: 0.08 }),
  hit(n = 1) {
    const force = Math.min(1, n / 9);
    tone(jitter(230 - force * 90), {
      to: 44,
      type: "triangle",
      length: 0.14 + force * 0.16,
      gain: 0.34 + force * 0.2,
    });
    noise({ f: 2100 - force * 1100, q: 0.6, length: 0.06 + force * 0.09, gain: 0.3 + force * 0.2 });
    if (force > 0.5) tone(58, { to: 30, length: 0.5, gain: 0.5 });
  },
  shell() {
    for (const [i, f] of [1240, 1870, 2630, 3490].entries()) bell(jitter(f, 0.02), i * 0.018, 0.07, 0.35);
    noise({ f: 5200, type: "highpass", length: 0.12, gain: 0.14 });
  },
  heal() {
    for (const [i, f] of [523, 659, 784, 1047].entries()) bell(f, i * 0.055, 0.07, 0.4);
  },
  buff() {
    tone(320, { to: 760, type: "triangle", length: 0.2, gain: 0.14, attack: 0.03 });
    bell(1320, 0.12, 0.05, 0.3);
  },
  armor() {
    bell(740, 0, 0.09, 0.3);
    noise({ f: 2600, q: 5, length: 0.08, gain: 0.2 });
  },
  freeze() {
    for (let i = 0; i < 6; i++) bell(jitter(2400, 0.4), i * 0.028, 0.035, 0.3);
    noise({ f: 6200, type: "highpass", length: 0.3, gain: 0.07, attack: 0.05 });
  },
  silence: () => tone(420, { to: 90, type: "sawtooth", low: 700, length: 0.35, gain: 0.14 }),
  cast() {
    tone(260, { to: 1100, type: "sawtooth", low: 1500, length: 0.26, gain: 0.1, attack: 0.05, echo: 0.5 });
    noise({ f: 900, to: 4200, q: 2, length: 0.28, gain: 0.1, attack: 0.1 });
  },
  trigger: () => bell(990, 0, 0.12, 0.25),
  pop() {
    tone(jitter(520), { to: 90, length: 0.12, gain: 0.26 });
    noise({ f: 1500, q: 0.7, length: 0.08, gain: 0.22 });
    for (let i = 0; i < 3; i++) effects.bubble(0.08 + i * 0.07);
  },
  bubble: (at = 0) => tone(jitter(330, 0.3), { to: jitter(980, 0.3), at, length: 0.07, gain: 0.16 }),
  mana: (n = 1) => {
    for (let i = 0; i < Math.min(n, 10); i++) bell(700 + i * 70, i * 0.035, 0.07, 0.2);
  },
  turn() {
    mallet(392, 0, 0.13);
    mallet(587, 0.11, 0.13);
  },
  press() {
    tone(210, { to: 120, type: "triangle", length: 0.07, gain: 0.34 });
    noise({ f: 1900, q: 1.5, length: 0.03, gain: 0.16 });
  },
  clack() {
    noise({ f: jitter(2300), q: 7, length: 0.03, gain: 0.5 });
    noise({ f: jitter(1900), q: 7, at: 0.09, length: 0.03, gain: 0.4 });
  },
  poke: () => tone(jitter(300), { to: 640, type: "triangle", length: 0.09, gain: 0.2 }),
  heartbeat() {
    tone(66, { to: 40, length: 0.13, gain: 0.26 });
    tone(60, { to: 36, at: 0.2, length: 0.16, gain: 0.2 });
  },
  no: () => tone(170, { to: 130, type: "square", low: 600, length: 0.12, gain: 0.1 }),
  win() {
    const notes = [392, 494, 587, 784, 740, 784, 988];
    const times = [0, 0.13, 0.26, 0.39, 0.62, 0.75, 0.88];
    for (const [i, f] of notes.entries()) {
      mallet(f, times[i], 0.14);
      tone(f / 2, {
        type: "sawtooth",
        low: 1100,
        at: times[i],
        length: i === 6 ? 0.9 : 0.2,
        gain: 0.07,
        echo: 0.5,
      });
    }
  },
  lose() {
    for (const [i, f] of [330, 311, 294, 220].entries())
      tone(f, {
        to: i === 3 ? f * 0.86 : f,
        type: "sawtooth",
        low: 900,
        at: i * 0.3,
        length: i === 3 ? 0.9 : 0.26,
        gain: 0.15,
        attack: 0.03,
        echo: 0.5,
      });
  },
};

/** Play an effect by name. Before the first click there is nothing to hear. */
export function play(name, ...args) {
  if (!ctx || !wants.effects || document.hidden) return;
  effects[name](...args);
}
/** The crab's voice: one clicky syllable for every few letters. */
export function speak(text, pitch = 1) {
  if (!ctx || !wants.effects || document.hidden) return;
  const syllables = Math.min(16, Math.ceil(text.length / 3.2));
  const asks = text.trim().endsWith("?");
  for (let i = 0; i < syllables; i++) {
    const code = text.charCodeAt((i * 3) % text.length);
    const rise = asks && i > syllables - 4 ? 1.12 ** (i - syllables + 4) : 1;
    const f = pitch * rise * (190 + (code % 13) * 13);
    tone(f, {
      to: f * (code % 2 ? 1.22 : 0.84),
      type: "square",
      low: 1500,
      at: i * 0.068,
      length: 0.05,
      gain: 0.13,
      echo: 0.3,
    });
    if (i % 3 === 0) noise({ f: 1900 + (code % 9) * 120, q: 9, at: i * 0.068, length: 0.018, gain: 0.12 });
  }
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
  tunes.gain.setTargetAtTime(on ? 0.4 : 0, ctx.currentTime, 0.25);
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

/** Buttons for a table's top bar. */
export function soundButtons(icon) {
  return ["effects", "music"]
    .map(
      (k) =>
        `<button type="button" class="chip" data-sound="${k}" aria-pressed="${wants[k]}">${icon(k === "effects" ? "sound" : "note")}<span>${k === "effects" ? t`Sound` : t`Music`}</span></button>`,
    )
    .join("");
}
document.addEventListener("click", (e) => {
  const button = e.target.closest?.("[data-sound]");
  if (!button) return;
  const { sound } = button.dataset;
  wants[sound] = !wants[sound];
  for (const twin of document.querySelectorAll(`[data-sound="${sound}"]`))
    twin.setAttribute("aria-pressed", wants[sound]);
  try {
    localStorage.setItem(store, JSON.stringify(wants));
  } catch {
    // See above.
  }
  band();
  play("press");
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
    tunes.gain.value = 0.4;
    next = bar = 0;
    score(seconds);
  } else if (what === "speech") speak("You call that a hand, my friend?");
  else effects[what]();
  const buffer = await offline.startRendering();
  [ctx, out, dry, wet, hiss, tunes, next, bar] = live;
  return buffer.getChannelData(0);
}
export const names = Object.keys(effects);
