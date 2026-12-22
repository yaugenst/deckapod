// Play back what a move did, over the table as it looked before. The caller
// draws the final position afterwards, so nothing here has to be exact.
const calm = matchMedia("(prefers-reduced-motion: reduce)");
const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

export async function playback(root, { seat, action, events }, { card, face, glyph }) {
  const mat = root.querySelector(".mat");
  if (!mat) return;
  const find = (id) => mat.querySelector(`[data-id="${id}"]`);
  const float = (id, text, kind) => {
    const el = find(id);
    if (!el) return;
    const box = el.getBoundingClientRect();
    const base = mat.getBoundingClientRect();
    const pop = document.createElement("span");
    pop.className = `pop ${kind}`;
    pop.textContent = text;
    pop.style.left = `${box.x - base.x + box.width / 2}px`;
    pop.style.top = `${box.y - base.y + box.height / 2}px`;
    mat.append(pop);
    setTimeout(() => pop.remove(), 900);
  };
  const adjust = (id, n) => {
    const stat = id[0] === "u" && find(id)?.querySelector(".health");
    if (stat) stat.textContent = Number(stat.textContent) + n;
  };

  // Show what the crab played before anything happens because of it.
  if (seat === 1 && (action?.type === "play" || action?.type === "power")) {
    const stage = document.createElement("div");
    stage.className = "reveal";
    stage.innerHTML = face(action.card);
    mat.append(stage);
    if (action.to) find(action.to.id)?.classList.add("aim");
    await wait(calm.matches ? 700 : 950);
    stage.remove();
  }

  const lunge = async ({ from, to }) => {
    const [a, b] = [find(from), find(to)];
    if (!a || !b) return;
    const [p, q] = [a.getBoundingClientRect(), b.getBoundingClientRect()];
    if (calm.matches) {
      b.classList.add("aim");
      return wait(250);
    }
    const x = (q.x + q.width / 2 - p.x - p.width / 2) * 0.8;
    const y = (q.y + q.height / 2 - p.y - p.height / 2) * 0.8;
    a.style.zIndex = 5;
    a.animate(
      [
        { translate: "0 0" },
        { translate: `${-x * 0.06}px ${-y * 0.06}px` },
        { translate: `${x}px ${y}px`, offset: 0.55 },
        { translate: "0 0" },
      ],
      {
        duration: 460,
        easing: "ease-in-out",
      },
    );
    await wait(250);
  };
  const steps = {
    attack: lunge,
    trigger({ unit }) {
      find(unit)?.classList.add("stirred");
      return wait(140);
    },
    summon({ seat: side, unit, card: id }) {
      if (find(unit)) return;
      const c = card(id);
      const el = document.createElement("span");
      el.className = `piece entering crew-${c.crew || "neutral"} ${c.keys.join(" ")}`;
      el.dataset.id = unit;
      el.innerHTML = `<span class="body"><span class="art">${glyph(c.art)}</span><small class="name"></small></span><span class="stat attack">${c.attack}</span><span class="stat health">${c.health}</span>`;
      el.querySelector(".name").textContent = c.name;
      mat.querySelector(`[data-row="${side}"]`).append(el);
      return wait(150);
    },
    damage({ to, n }) {
      float(to, `−${n}`, "bad");
      adjust(to, -n);
      find(to)?.classList.add("struck");
      return wait(90);
    },
    heal({ to, n }) {
      float(to, `+${n}`, "good");
      adjust(to, n);
      return wait(90);
    },
    armor({ seat: side, n }) {
      float(`h${side}`, `+${n} armor`, "good");
      return wait(120);
    },
    shell({ unit }) {
      float(unit, "Shell", "good");
      find(unit)?.classList.remove("shell");
      return wait(120);
    },
    buff({ unit, attack, health }) {
      if (attack || health) float(unit, health ? `+${attack}/+${health}` : `+${attack}`, "good");
      return wait(70);
    },
    freeze({ unit }) {
      find(unit)?.classList.add("frozen");
      return wait(70);
    },
    silence({ unit }) {
      find(unit)?.classList.add("silent");
      return wait(150);
    },
    return({ unit }) {
      find(unit)?.classList.add("leaving");
      return wait(260);
    },
    death({ unit }) {
      find(unit)?.classList.add("dying");
      return wait(130);
    },
    fatigue({ seat: side }) {
      float(`h${side}`, "Deck empty", "bad");
      return wait(500);
    },
    burn({ card: id }) {
      float("h0", `${card(id).name} lost`, "bad");
      return wait(500);
    },
  };
  for (const e of events) await steps[e.event]?.(e);
  if (events.some((e) => ["damage", "death", "heal", "attack"].includes(e.event))) await wait(320);
}
