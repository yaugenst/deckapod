// The sea behind every screen, and everything that sparkles in front of it.
// Light falls through the water in a shader. Hits send rings through it, and
// its color follows the mood of the game.
export const calm = matchMedia("(prefers-reduced-motion: reduce)");

const vertex = "attribute vec2 p;void main(){gl_Position=vec4(p,0.,1.);}";
const fragment = `precision mediump float;
uniform vec2 size; uniform float t; uniform vec3 deep; uniform vec3 glow; uniform vec4 hits[4]; uniform float lift;
float web(vec2 p, float s) {
  p += .42 * vec2(sin(p.y * 1.3 + s), cos(p.x * 1.5 - s * .8));
  p += .24 * vec2(sin(p.y * 2.9 - s * 1.3), cos(p.x * 2.6 + s * 1.1));
  float a = abs(sin(p.x * 1.7 + sin(p.y * 1.2 + s * .5)));
  float b = abs(sin(p.y * 1.9 + cos(p.x * 1.3 - s * .4)));
  return pow(1. - min(a, b), 6.);
}
void main() {
  vec2 uv = gl_FragCoord.xy / size;
  vec2 p = (gl_FragCoord.xy - .5 * size) / size.y;
  float ring = 0.;
  for (int i = 0; i < 4; i++) {
    vec2 d = (gl_FragCoord.xy - hits[i].xy) / size.y;
    float r = length(d), age = hits[i].z;
    float w = cos((r - age * .8) * 60.) * exp(-pow((r - age * .8) * 17., 2.)) * hits[i].w * exp(-age * 2.8);
    ring += w; p += normalize(d + 1e-4) * w * .06;
  }
  float web1 = web(p * 5. + vec2(0., t * .05), t * .55);
  float web2 = web(p * 8.5 + 4., t * .4 + 2.);
  float top = smoothstep(-.1, 1.15, uv.y + lift);
  float ray = 0.;
  float a = p.x * 1.5 + (uv.y - 1.) * -.75;
  ray += pow(.5 + .5 * sin(a * 7. + t * .11 + sin(t * .07) * 2.), 5.);
  ray += .7 * pow(.5 + .5 * sin(a * 13. - t * .16 + 1.4), 7.);
  vec3 c = mix(deep, glow, top * .72);
  c += glow * (web1 * .3 + web2 * .16) * (.18 + top * .85);
  c += vec3(.75, 1., .9) * ray * .1 * top * top;
  c += vec3(.8, 1., .92) * max(ring, -.25) * .2;
  c *= 1. - .5 * pow(length((uv - .5) * vec2(1.05, .95)), 2.2);
  gl_FragColor = vec4(c, 1.);
}`;

// Two colors per mood: the depths, and the light coming in from above.
const TINTS = {
  sea: [
    [0.004, 0.135, 0.15],
    [0.03, 0.45, 0.45],
  ],
  danger: [
    [0.16, 0.03, 0.05],
    [0.62, 0.16, 0.12],
  ],
  victory: [
    [0.02, 0.17, 0.17],
    [0.86, 0.62, 0.2],
  ],
  night: [
    [0.012, 0.05, 0.1],
    [0.06, 0.2, 0.36],
  ],
  claw: [
    [0.03, 0.115, 0.13],
    [0.2, 0.42, 0.38],
  ],
  storm: [
    [0.02, 0.07, 0.17],
    [0.1, 0.34, 0.56],
  ],
  deep: [
    [0.004, 0.105, 0.105],
    [0.03, 0.5, 0.38],
  ],
  ghost: [
    [0.06, 0.055, 0.15],
    [0.26, 0.38, 0.5],
  ],
  warlock: [
    [0.07, 0.03, 0.14],
    [0.34, 0.2, 0.52],
  ],
  hunter: [
    [0.02, 0.11, 0.05],
    [0.2, 0.46, 0.2],
  ],
  warrior: [
    [0.13, 0.04, 0.05],
    [0.5, 0.2, 0.16],
  ],
  druid: [
    [0.09, 0.07, 0.03],
    [0.42, 0.32, 0.14],
  ],
  rogue: [
    [0.04, 0.05, 0.08],
    [0.26, 0.3, 0.4],
  ],
  mage: [
    [0.03, 0.05, 0.18],
    [0.24, 0.34, 0.68],
  ],
  shaman: [
    [0.02, 0.07, 0.17],
    [0.12, 0.32, 0.6],
  ],
  priest: [
    [0.08, 0.1, 0.15],
    [0.46, 0.52, 0.6],
  ],
  paladin: [
    [0.11, 0.09, 0.03],
    [0.54, 0.42, 0.16],
  ],
  deathknight: [
    [0.02, 0.09, 0.13],
    [0.26, 0.52, 0.6],
  ],
  demonhunter: [
    [0.02, 0.09, 0.06],
    [0.22, 0.5, 0.24],
  ],
};

const back = document.createElement("canvas");
const front = document.createElement("canvas");
back.className = "sea";
front.className = "spray";
for (const canvas of [back, front]) canvas.setAttribute("aria-hidden", "true");
let tint = TINTS.sea.map((c) => [...c]);
let wanted = TINTS.sea;
let hits = [];
let gl, at;

function compile() {
  gl = back.getContext("webgl", { antialias: false, alpha: false, powerPreference: "low-power" });
  if (!gl) return;
  const program = gl.createProgram();
  for (const [type, code] of [
    [gl.VERTEX_SHADER, vertex],
    [gl.FRAGMENT_SHADER, fragment],
  ]) {
    const shader = gl.createShader(type);
    gl.shaderSource(shader, code);
    gl.compileShader(shader);
    gl.attachShader(program, shader);
  }
  gl.linkProgram(program);
  if (!gl.getProgramParameter(program, gl.LINK_STATUS)) {
    gl = undefined; // The page keeps its plain gradient.
    return;
  }
  gl.useProgram(program);
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
  gl.enableVertexAttribArray(0);
  gl.bindAttribLocation(program, 0, "p");
  gl.vertexAttribPointer(gl.getAttribLocation(program, "p"), 2, gl.FLOAT, false, 0, 0);
  at = Object.fromEntries(
    ["size", "t", "deep", "glow", "hits", "lift"].map((name) => [name, gl.getUniformLocation(program, name)]),
  );
}

// The light is soft, so a third of the screen's detail is plenty.
const detail = 0.36;
function fit() {
  back.width = Math.max(1, Math.round(innerWidth * detail));
  back.height = Math.max(1, Math.round(innerHeight * detail));
  const dots = Math.min(2, devicePixelRatio || 1);
  front.width = innerWidth * dots;
  front.height = innerHeight * dots;
  pen.setTransform(dots, 0, 0, dots, 0, 0);
  if (gl) gl.viewport(0, 0, back.width, back.height);
  if (calm.matches || !awake) paint(9000);
}

function paint(ms) {
  if (!gl) return;
  const now = ms / 1000;
  hits = hits.filter((h) => now - h.t < 2.2);
  const flat = new Float32Array(16);
  hits.slice(-4).forEach((h, i) => {
    flat.set([h.x * detail, (innerHeight - h.y) * detail, now - h.t, h.power], i * 4);
  });
  tint = tint.map((c, i) => c.map((v, k) => v + (wanted[i][k] - v) * (calm.matches ? 1 : 0.03)));
  gl.uniform2f(at.size, back.width, back.height);
  gl.uniform1f(at.t, now);
  gl.uniform3fv(at.deep, tint[0]);
  gl.uniform3fv(at.glow, tint[1]);
  gl.uniform4fv(at.hits, flat);
  gl.uniform1f(at.lift, 0);
  gl.drawArrays(gl.TRIANGLES, 0, 3);
}

// ── Spray ───────────────────────────────────────────────────────
const pen = front.getContext("2d");
let bits = [];
const rand = (a, b) => a + Math.random() * (b - a);
const pick = (list) => list[Math.floor(Math.random() * list.length)];

const shapes = {
  spark(b) {
    pen.strokeStyle = b.color;
    pen.lineWidth = b.r;
    pen.lineCap = "round";
    pen.beginPath();
    pen.moveTo(b.x, b.y);
    pen.lineTo(b.x - b.vx * 0.035, b.y - b.vy * 0.035);
    pen.stroke();
  },
  dot(b) {
    pen.fillStyle = b.color;
    pen.beginPath();
    pen.arc(b.x, b.y, b.r, 0, 7);
    pen.fill();
  },
  bubble(b) {
    pen.strokeStyle = b.color;
    pen.lineWidth = Math.max(1, b.r * 0.16);
    pen.beginPath();
    pen.arc(b.x, b.y, b.r, 0, 7);
    pen.stroke();
    pen.fillStyle = "#ffffff30";
    pen.fill();
    pen.fillStyle = "#ffffffc0";
    pen.beginPath();
    pen.arc(b.x - b.r * 0.35, b.y - b.r * 0.35, b.r * 0.2, 0, 7);
    pen.fill();
  },
  shard(b) {
    pen.save();
    pen.translate(b.x, b.y);
    pen.rotate(b.a);
    pen.fillStyle = b.color;
    pen.strokeStyle = "#00282a";
    pen.lineWidth = 1.5;
    pen.beginPath();
    pen.moveTo(-b.r, -b.r * 0.6);
    pen.lineTo(b.r, -b.r * 0.3);
    pen.lineTo(b.r * 0.2, b.r);
    pen.closePath();
    pen.fill();
    pen.stroke();
    pen.restore();
  },
  paper(b) {
    pen.save();
    pen.translate(b.x, b.y);
    pen.rotate(b.a);
    pen.scale(1, Math.cos(b.a * 2.3 + b.life * 4));
    pen.fillStyle = b.color;
    pen.fillRect(-b.r, -b.r * 0.6, b.r * 2, b.r * 1.2);
    pen.restore();
  },
  ring(b) {
    pen.strokeStyle = b.color;
    pen.lineWidth = b.width * b.life;
    pen.beginPath();
    pen.arc(b.x, b.y, b.r * (1 - b.life * b.life), 0, 7);
    pen.stroke();
  },
  glow(b) {
    const light = pen.createRadialGradient(b.x, b.y, 0, b.x, b.y, b.r);
    light.addColorStop(0, b.color);
    light.addColorStop(1, "transparent");
    pen.fillStyle = light;
    pen.fillRect(b.x - b.r, b.y - b.r, b.r * 2, b.r * 2);
  },
  suit(b) {
    pen.save();
    pen.translate(b.x, b.y);
    pen.rotate(b.a);
    pen.fillStyle = b.color;
    pen.font = `${b.r * 3}px serif`;
    pen.fillText(b.text, 0, 0);
    pen.restore();
  },
};

function spray(dt) {
  pen.clearRect(0, 0, innerWidth, innerHeight);
  for (const b of bits) {
    b.life -= dt / b.span;
    b.vx *= 1 - b.drag * dt;
    b.vy = b.vy * (1 - b.drag * dt) + b.fall * dt;
    b.x += b.vx * dt + (b.sway ? Math.sin(b.life * 14 + b.a) * b.sway * dt : 0);
    b.y += b.vy * dt;
    b.a += b.spin * dt;
    b.on?.(b);
    pen.globalAlpha = Math.max(0, Math.min(1, b.life * b.fade));
    if (b.life > 0) shapes[b.shape](b);
  }
  pen.globalAlpha = 1;
  bits = bits.filter((b) => b.life > 0);
  if (bits.length > 900) bits = bits.slice(-900);
}
function add(bit) {
  bits.push({
    vx: 0,
    vy: 0,
    a: rand(0, 7),
    spin: 0,
    drag: 0,
    fall: 0,
    life: 1,
    span: 0.6,
    fade: 2,
    r: 4,
    color: "#fff",
    ...bit,
  });
}
/** Throw bits out from a point. */
function burst(
  x,
  y,
  {
    n = 14,
    shape = "spark",
    colors = ["#fff"],
    speed = 420,
    r = [2, 4],
    span = [0.3, 0.7],
    fall = 0,
    drag = 3,
    spin = 0,
    up = 0,
    sway = 0,
  } = {},
) {
  if (calm.matches) return;
  for (let i = 0; i < n; i++) {
    const [angle, v] = [rand(0, 2 * Math.PI), rand(0.25, 1) * speed];
    add({
      x,
      y,
      vx: Math.cos(angle) * v,
      vy: Math.sin(angle) * v - up,
      shape,
      color: pick(colors),
      r: rand(...r),
      span: rand(...span),
      fall,
      drag,
      spin: rand(-spin, spin),
      sway,
    });
  }
}

export const sea = {
  /** Follow a mood by name. Unknown names mean the plain sea. */
  tint(name) {
    wanted = TINTS[name] ?? TINTS.sea;
    if (calm.matches) paint(9000);
  },
  /** Send a ring through the water from a point on the page. */
  hit(x, y, power = 1) {
    if (!calm.matches) hits.push({ x, y, power: Math.min(2, power), t: performance.now() / 1000 });
  },
  sparks: (x, y, power = 1) => {
    burst(x, y, {
      n: 8 + 8 * power,
      colors: ["#fff6d8", "#ffd35a", "#ff8a4a"],
      speed: 260 + 220 * power,
      r: [2, 3 + power],
    });
    if (!calm.matches)
      add({ x, y, shape: "ring", r: 46 + 34 * power, width: 7, color: "#fff6d8", span: 0.35 });
  },
  shatter: (x, y, colors) => {
    burst(x, y, {
      n: 18,
      shape: "shard",
      colors,
      speed: 380,
      r: [4, 11],
      span: [0.5, 1],
      fall: 900,
      drag: 1,
      spin: 12,
      up: 120,
    });
    burst(x, y, {
      n: 14,
      shape: "bubble",
      colors: ["#c9f5ee"],
      speed: 130,
      r: [2, 9],
      span: [0.7, 1.6],
      fall: -260,
      drag: 2,
      sway: 40,
    });
  },
  bubbles: (x, y, n = 12) =>
    burst(x, y, {
      n,
      shape: "bubble",
      colors: ["#c9f5ee"],
      speed: 120,
      r: [2, 9],
      span: [0.8, 1.7],
      fall: -300,
      drag: 2,
      sway: 40,
    }),
  glitter: (x, y, colors = ["#ffd35a", "#fff3c9"], n = 18) =>
    burst(x, y, { n, shape: "dot", colors, speed: 170, r: [1.5, 4], span: [0.5, 1.1], fall: -90, drag: 3 }),
  ice: (x, y) => {
    burst(x, y, {
      n: 16,
      shape: "shard",
      colors: ["#dff6ff", "#9fdcff", "#ffffff"],
      speed: 210,
      r: [3, 8],
      span: [0.5, 0.9],
      fall: 260,
      drag: 3,
      spin: 6,
    });
  },
  dust: (x, y, width = 60) => {
    if (calm.matches) return;
    for (let i = 0; i < 16; i++) {
      const side = i % 2 ? 1 : -1;
      add({
        x: x + side * rand(0, width * 0.4),
        y,
        vx: side * rand(60, 300),
        vy: rand(-60, 10),
        shape: "dot",
        color: "#fff0d060",
        r: rand(3, 9),
        span: rand(0.3, 0.6),
        drag: 4,
      });
    }
  },
  /** A bolt of magic from one point to another. Resolves when it arrives. */
  throw(from, to, colors, ms = 330) {
    if (calm.matches) return Promise.resolve();
    const [mx, my] = [(from.x + to.x) / 2 + rand(-90, 90), Math.min(from.y, to.y) - rand(20, 90)];
    const start = performance.now();
    add({
      ...from,
      shape: "glow",
      r: 34,
      color: colors[0],
      span: ms / 1000,
      fade: 9,
      on(b) {
        const k = Math.min(1, (performance.now() - start) / ms);
        const e = k * k * (3 - 2 * k);
        b.x = (1 - e) ** 2 * from.x + 2 * (1 - e) * e * mx + e * e * to.x;
        b.y = (1 - e) ** 2 * from.y + 2 * (1 - e) * e * my + e * e * to.y;
        for (let i = 0; i < 3; i++)
          add({
            x: b.x + rand(-5, 5),
            y: b.y + rand(-5, 5),
            vx: rand(-50, 50),
            vy: rand(-50, 50),
            shape: "dot",
            color: pick(colors),
            r: rand(1.5, 5),
            span: rand(0.2, 0.5),
          });
      },
    });
    return new Promise((resolve) => setTimeout(resolve, ms));
  },
  /** Paper from the top of the window. */
  confetti() {
    if (calm.matches) return;
    for (let i = 0; i < 170; i++)
      add({
        x: rand(0, innerWidth),
        y: rand(-innerHeight * 0.9, -10),
        vy: rand(130, 280),
        shape: "paper",
        color: pick(["#ff4b33", "#feead1", "#f3b545", "#3fc7b4", "#8fd8ff"]),
        r: rand(4, 8),
        span: rand(4, 7),
        spin: rand(-4, 4),
        sway: rand(20, 90),
        fade: 6,
      });
  },
  rain(text, color, n = 26) {
    if (calm.matches) return;
    for (let i = 0; i < n; i++)
      add({
        x: rand(0, innerWidth),
        y: rand(-400, -10),
        vy: rand(120, 240),
        shape: "suit",
        text,
        color,
        r: rand(5, 10),
        span: rand(3, 5),
        spin: rand(-1, 1),
        sway: 40,
        fade: 4,
      });
  },
};

// ── The clock ───────────────────────────────────────────────────
let awake = !calm.matches;
let last = 0;
let odd = false;
let drift = 0;
function tick(ms) {
  requestAnimationFrame(tick);
  const dt = Math.min(0.05, (ms - last) / 1000);
  last = ms;
  // Water moves slowly, so half the frames are enough for it.
  odd = !odd;
  if (odd) paint(ms);
  // A few bubbles rise all the time.
  drift -= dt;
  if (drift < 0) {
    drift = rand(0.5, 1.8);
    add({
      x: rand(0, innerWidth),
      y: innerHeight + 12,
      vy: rand(-80, -36),
      shape: "bubble",
      color: "#c9f5ee70",
      r: rand(2, 8),
      span: rand(9, 15),
      sway: rand(8, 26),
      fade: 3,
    });
  }
  if (bits.length) spray(dt);
  else if (front.width) pen.clearRect(0, 0, innerWidth, innerHeight);
}

export function flood() {
  document.body.prepend(back);
  document.body.append(front);
  compile();
  addEventListener("resize", fit);
  calm.addEventListener("change", () => {
    if (!calm.matches && !awake) {
      awake = true;
      requestAnimationFrame(tick);
    }
  });
  fit();
  if (awake) requestAnimationFrame(tick);
}
