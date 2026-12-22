// Set up a board by hand, with cards picked by name. The engine's compact
// notation for a minion, `ID@3/2t`, stays inside this file.
import { cardSearch, keywords as names } from "./pool.js";
import { t } from "./text.js";
import { $, escapeHtml, message } from "./ui.js";

const flags = {
  t: names.TAUNT,
  d: names.DIVINE_SHIELD,
  s: names.STEALTH,
  p: names.POISONOUS,
  l: names.LIFESTEAL,
  w: names.WINDFURY,
  b: names.REBORN,
  r: names.RUSH,
  c: names.CHARGE,
  e: names.ELUSIVE,
  n: names.CANT_ATTACK,
  x: t`Already attacked`,
};
const tagFlags = { TAUNT: "t", DIVINE_SHIELD: "d", STEALTH: "s", POISONOUS: "p", LIFESTEAL: "l" };
Object.assign(tagFlags, { WINDFURY: "w", REBORN: "b", ELUSIVE: "e" });

function parse(pool, spec) {
  const text = spec.replace(/^\+/, "");
  const [, id = "", attack, health, tail] = /^(?:([^@/]*)@)?(\d+)\/(\d+)([a-z]*)(?:~.*)?$/i.exec(text) || [
    undefined,
    text.split("~")[0],
  ];
  const card = pool.get(id || "_token");
  if (attack === undefined)
    return {
      id: card.id,
      attack: card.attack,
      health: card.health,
      flags: new Set((card.tags || []).map((tag) => tagFlags[tag]).filter(Boolean)),
    };
  return { id: card.id, attack: +attack, health: +health, flags: new Set(tail.toLowerCase()), spec };
}
const write = ({ id, attack, health, flags: on }) =>
  `${id === "_token" ? "" : `${id}@`}${attack}/${health}${[...on].join("")}`;

const keywords = (item) => [...item.flags].map((flag) => flags[flag]).join(", ") || t`Add keywords`;

// Minions or a weapon in play: numbers to type over and keywords to switch.
function field(pool, { title, label, items, limit, kinds, hero, mine }) {
  const el = document.createElement("fieldset");
  el.className = "zone";
  const weapon = kinds.includes("WEAPON");
  el.innerHTML = `<legend>${title}</legend><ul></ul>`;
  const list = el.querySelector("ul");
  const search = cardSearch(pool, {
    label,
    placeholder: label,
    options: () => ({ hero: hero(), kinds }),
    pick: (card) => {
      items.push(parse(pool, card.id));
      draw();
    },
  });
  const draw = () => {
    list.innerHTML = items
      .map((item, i) => {
        const shown = Object.entries(flags).filter(([flag]) => (mine && !weapon) || flag !== "x");
        return `<li data-i="${i}"><div class="spread"><b>${escapeHtml(pool.get(item.id).name)}</b>
          <span class="stats"><input type="number" data-stat="attack" min="0" max="1000" required value="${item.attack}" aria-label="${t`Attack`}">/<input
            type="number" data-stat="health" min="1" max="1000" required value="${item.health}" aria-label="${weapon ? t`Durability` : t`Health`}">
          <button type="button" class="link" data-remove>${t`Remove`}</button></span></div>
          ${
            weapon
              ? ""
              : `<details><summary>${keywords(item)}</summary><div class="chips">${shown
                  .map(
                    ([flag, name]) =>
                      `<button type="button" data-flag="${flag}" aria-pressed="${item.flags.has(flag)}">${name}</button>`,
                  )
                  .join("")}</div></details>`
          }</li>`;
      })
      .join("");
    search.hidden = items.length >= limit;
  };
  list.oninput = (event) => {
    items[event.target.closest("li").dataset.i][event.target.dataset.stat] = Number(event.target.value);
  };
  list.onclick = (event) => {
    const i = event.target.closest("li")?.dataset.i;
    const { flag, remove } = event.target.dataset;
    if (remove !== undefined) {
      items.splice(i, 1);
      draw();
    } else if (flag) {
      if (!items[i].flags.delete(flag)) items[i].flags.add(flag);
      event.target.ariaPressed = String(items[i].flags.has(flag));
      event.target.closest("details").firstElementChild.textContent = keywords(items[i]);
    }
  };
  el.append(search);
  draw();
  return el;
}

// Cards in hand, or cards that are gone, need only their names.
function pile(pool, { title, label, items, limit, hero }) {
  const el = document.createElement("fieldset");
  el.className = "zone";
  el.innerHTML = `<legend>${title}</legend><div class="chips"></div>`;
  const list = el.querySelector(".chips");
  const search = cardSearch(pool, {
    label,
    placeholder: label,
    options: () => ({ hero: hero() }),
    pick: (card) => {
      items.push(card.id);
      draw();
    },
  });
  const draw = () => {
    list.innerHTML = items
      .map((spec, i) => {
        const name = escapeHtml(pool.get(parse(pool, spec).id).name);
        return `<button type="button" data-i="${i}" aria-label="${t`Remove ${name}`}">${name} ✕</button>`;
      })
      .join("");
    search.hidden = items.length >= limit;
  };
  list.onclick = (event) => {
    const { i } = event.target.dataset;
    if (i === undefined) return;
    items.splice(i, 1);
    draw();
  };
  el.append(search);
  draw();
  return el;
}

const known = ["vs", "turn", "second", "mana", "crystals", "next", "n", "self", "life", "enemyMax", "hand"];
known.push("mine", "theirs", "used", "seen", "weapon", "myWeapon", "lines");
const pair = (value) => (Array.isArray(value) ? value : [value, 0]);

export function editor(study, position, submit) {
  const { pool, lists } = study;
  const form = $("edit-form");
  const set = (id, value) => {
    $(id).value = value;
  };
  set("vs", position.vs);
  set("turn", position.turn);
  set("mana", position.mana);
  set("foe-next", position.next);
  set("foe-hand", position.n);
  [$("hp").value, $("armor").value] = pair(position.self);
  [$("foe-hp").value, $("foe-armor").value] = pair(position.life);
  const read = (specs = []) => specs.map((spec) => parse(pool, spec));
  const us = {
    hand: [...(position.hand || [])],
    mine: read(position.mine),
    used: [...(position.used || [])],
  };
  us.weapon = read(position.myWeapon ? [position.myWeapon] : []);
  const them = { board: read(position.theirs), weapon: read(position.weapon ? [position.weapon] : []) };
  const hero = () => lists.us.hero;
  const foe = () => $("vs").value;
  const minion = ["MINION"];
  $("their-side").replaceChildren(
    field(pool, {
      title: t`Their minions`,
      label: t`Add a minion to their side`,
      items: them.board,
      limit: 7,
      kinds: minion,
      hero: foe,
    }),
    field(pool, {
      title: t`Their weapon`,
      label: t`Give them a weapon`,
      items: them.weapon,
      limit: 1,
      kinds: ["WEAPON"],
      hero: foe,
    }),
  );
  $("our-side").replaceChildren(
    field(pool, {
      title: t`Your minions`,
      label: t`Add a minion to your side`,
      items: us.mine,
      limit: 7,
      kinds: minion,
      hero,
      mine: true,
    }),
    field(pool, {
      title: t`Your weapon`,
      label: t`Give yourself a weapon`,
      items: us.weapon,
      limit: 1,
      kinds: ["WEAPON"],
      hero,
    }),
    pile(pool, { title: t`Your hand`, label: t`Add a card to your hand`, items: us.hand, limit: 10, hero }),
  );
  $("gone").replaceChildren(
    pile(pool, {
      title: t`Your cards already used`,
      label: t`Add a card you played or lost earlier`,
      items: us.used,
      limit: 40,
      hero,
    }),
  );
  const rest = Object.fromEntries(Object.entries(position).filter(([key]) => !known.includes(key)));
  set("rest", JSON.stringify(rest, null, 2));
  set("lines", (position.lines || []).join("\n"));
  message("edit-error");
  form.onsubmit = async (event) => {
    event.preventDefault();
    const button = form.querySelector("button[type=submit]");
    button.disabled = true;
    try {
      const more = JSON.parse($("rest").value || "{}");
      if (!more || typeof more !== "object" || Array.isArray(more) || "game" in more || "selfplay" in more)
        throw Error(t`Write the other fields as a JSON object.`);
      // A card beyond the copies in our deck must have come from somewhere else.
      const left = [...lists.us.cards];
      const own = (id, spec) => {
        const at = left.indexOf(id);
        if (at >= 0) left.splice(at, 1);
        return `${at >= 0 || id === "_coin" ? "" : "+"}${spec.replace(/^\+/, "")}`;
      };
      const used = us.used.filter((id) => !own(id, id).startsWith("+"));
      const theirs = them.board.map(write);
      // Enemy cards named here narrow down which deck they may be playing.
      const before = read(position.theirs).map((item) => item.id);
      const seen = (position.seen || []).filter(() => foe() === position.vs);
      const deck = lists.opponents.filter((d) => d.hero === foe()).flatMap((d) => d.cards);
      for (const { id } of them.board) {
        const at = before.indexOf(id);
        if (at >= 0) before.splice(at, 1);
        else if (seen.filter((x) => x === id).length < deck.filter((x) => x === id).length) seen.push(id);
      }
      const turn = Number($("turn").value);
      const mana = Number($("mana").value);
      const lines = $("lines")
        .value.split("\n")
        .map((line) => line.trim())
        .filter(Boolean);
      const life = [Number($("foe-hp").value), Number($("foe-armor").value)];
      await submit({
        ...more,
        vs: foe(),
        turn,
        second: turn === position.turn ? position.second : undefined,
        mana,
        crystals: Math.max(mana, turn === position.turn ? position.crystals || 0 : Math.min(turn, 10)),
        next: Number($("foe-next").value),
        n: Number($("foe-hand").value),
        self: [Number($("hp").value), Number($("armor").value)],
        life,
        enemyMax: Math.max(life[0], position.enemyMax || 30),
        hand: us.hand.map((spec) => own(parse(pool, spec).id, spec)),
        mine: us.mine.map((item) => own(item.id, write(item))),
        myWeapon: us.weapon[0] && own(us.weapon[0].id, write(us.weapon[0])),
        weapon: them.weapon[0] && write(them.weapon[0]),
        theirs,
        used,
        seen,
        lines: lines.length ? lines : undefined,
      });
    } catch (e) {
      message("edit-error", e.message);
    } finally {
      button.disabled = false;
    }
  };
}
