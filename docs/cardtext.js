// Turn the printed text of a card into an effect profile for the engine. Only
// wording this file knows is used. Everything else stays marked as ignored, so
// a comparison never quietly relies on a guess about an unfamiliar sentence.

const words = { a: 1, an: 1, one: 1, two: 2, three: 3, four: 4, five: 5, six: 6, seven: 7 };
const number = (text) => words[text] ?? Number(text);
const N = "(\\d+|an?|one|two|three|four|five|six|seven)";

const keywords = {
  taunt: "TAUNT",
  "divine shield": "DIVINE_SHIELD",
  stealth: "STEALTH",
  poisonous: "POISONOUS",
  rush: "RUSH",
  charge: "CHARGE",
  lifesteal: "LIFESTEAL",
  elusive: "ELUSIVE",
  windfury: "WINDFURY",
  reborn: "REBORN",
};
const K = `(?:${Object.keys(keywords).join("|")})`;
const Ks = `(${K}(?:,? (?:and )?${K})*)`;
// What a summoned token is called. Any condition or later clause ends the match.
const NAME = "(?:(?!(?:and|equal|for|from|if|on|that|when|with)\\b)[a-z'-]+ ?)*(?<! )";
const tags = (text = "") => (text.match(RegExp(K, "g")) || []).map((k) => keywords[k]);

const own = (card) => (card.mechanics || []).filter((k) => Object.values(keywords).includes(k));

// Grades: `direct` does what the card says. `estimate` leaves a choice to the
// engine, such as the target, or stands in for a random or chosen card.
const exact = (effect) => ({ grade: "direct", ...effect });
const about = (effect) => ({ grade: "estimate", ...effect });

const clauses = [
  // Damage
  [`deal ${N} damage to all enemy minions`, (n) => exact({ area: number(n) })],
  [`deal ${N} damage to all enemies`, (n) => exact({ area: number(n), face: number(n) })],
  [`deal ${N} damage to all minions`, (n) => exact({ sweep: number(n) })],
  [`deal ${N} damage to all other minions`, (n) => about({ sweep: number(n) }), "spell"],
  [
    `deal ${N} damage to all characters`,
    (n) => exact({ sweep: number(n), face: number(n), hurt: number(n) }),
  ],
  [`deal ${N} damage to (?:the enemy|your opponent's) hero`, (n) => exact({ face: number(n) })],
  [`deal ${N} damage to each hero`, (n) => exact({ face: number(n), hurt: number(n) })],
  [`deal ${N} damage to your hero`, (n) => exact({ hurt: number(n) })],
  [`deal ${N} damage randomly split among all enemies`, (n) => exact({ split: number(n) })],
  [`deal ${N} damage randomly split among all enemy minions`, (n) => about({ hit: number(n) })],
  [
    `deal ${N} damage to a(?:n enemy| random enemy|n undamaged|n?)? minion and your hero`,
    (n) => about({ hit: number(n), hurt: number(n) }),
  ],
  [
    `deal ${N} damage to (?:an?|a random)(?: random)?(?: enemy| undamaged| damaged)? minions?`,
    (n) => about({ hit: number(n) }),
  ],
  [
    `deal ${N} damage to two random enemy minions`,
    (n) => about({ hit: number(n), extra: { hit: number(n) } }),
  ],
  [
    `deal ${N} damage(?: to an? (?:random )?(?:enemy|character|target))?`,
    (n) => about({ damage: number(n) }),
  ],
  [
    `deal ${N} damage to an? (?:random )?(?:enemy |character )?(minion )?and freeze it`,
    (n, minion) => about(minion ? { hit: number(n), freeze: 1 } : { damage: number(n), freeze: 1 }),
  ],
  [`deal ${N} damage to all enemy minions and freeze them`, (n) => about({ area: number(n), freeze: 7 })],
  // Removal and control
  ["destroy an? (?:random )?(?:enemy )?minion", () => about({ kill: 1 })],
  ["destroy all minions", () => exact({ sweep: 99 })],
  ["destroy all enemy minions", () => exact({ area: 99 })],
  [`freeze an? (?:random )?(?:enemy|character|minion|enemy minion)`, () => about({ freeze: 1 })],
  [`freeze ${N} random enem(?:y|ies)(?: minions)?`, (n) => about({ freeze: number(n) })],
  ["freeze all enemy minions", () => about({ freeze: 7 })],
  ["silence an? (?:enemy )?minion", () => about({ silence: 1 })],
  ["silence all enemy minions", () => about({ silence: 7 })],
  // Cards and resources
  [`draw ${N} cards?`, (n) => exact({ draw: number(n) })],
  [`draw ${N} [a-z0-9'() -]+`, (n) => about({ draw: number(n) })],
  [`gain ${N} armor`, (n) => exact({ armor: number(n) })],
  [`give your hero \\+(\\d+) attack this turn`, (a) => exact({ hero: number(a) })],
  [
    `give your hero \\+(\\d+) attack this turn and ${N} armor`,
    (a, n) => exact({ hero: number(a), armor: number(n) }),
  ],
  [`restore ${N} health to your hero`, (n) => exact({ heal: number(n) })],
  [
    `restore ${N} health(?: to an? (?:friendly )?(?:character|minion)| to all friendly characters| to each hero)?`,
    (n) => about({ heal: number(n) }),
  ],
  [`discard ${N} (?:random )?cards?`, (n) => exact({ discard: number(n) })],
  [`gain ${N} empty mana crystals?`, (n) => exact({ ramp: number(n) })],
  ["gain a mana crystal", () => about({ ramp: 1, mana: 1 })],
  [`gain ${N} mana crystals? this turn only`, (n) => exact({ mana: number(n) })],
  [`refresh ${N} mana crystals?`, (n) => about({ mana: number(n) })],
  // Any card found or made is a random card of the class.
  ["discover an? [a-z0-9,'() -]*", () => about({ get: 1 })],
  [`(?:get|add) ${N} random [a-z0-9'() -]*`, (n) => about({ get: number(n) })],
  // Bodies
  [
    `summon ${N} (\\d+)/(\\d+) ${NAME}(?: with ${Ks})?`,
    (n, a, h, k) => exact({ body: { count: number(n), attack: +a, health: +h, tags: tags(k) } }),
  ],
  [
    `summon ${N} random (\\d+)-cost minions?(?: and give (?:it|them) ${Ks})?`,
    (n, cost, k) =>
      about({ body: { count: number(n), attack: Math.max(+cost, 1), health: +cost + 1, tags: tags(k) } }),
  ],
  [
    `summon ${N} cop(?:y|ies) of this(?: minion)?`,
    (n, card) =>
      about({
        body: { count: number(n), attack: card.attack || 0, health: card.health || 1, tags: own(card) },
      }),
    "minion",
  ],
  [`dormant for ${N} turns`, (n) => exact({ dormant: number(n) }), "minion"],
  // Buffs
  [
    `give (?:a|another|a random)(?: random)?(?: friendly)? minion \\+(\\d+)/\\+(\\d+)(?: and ${Ks})?(?: until your next turn| this turn)?`,
    (a, h, k) => about({ buff: [+a, +h], grant: tags(k) }),
  ],
  [
    `give (?:a|another|a random)(?: random)?(?: friendly)? minion ${Ks} and \\+(\\d+)/\\+(\\d+)`,
    (k, a, h) => about({ buff: [+a, +h], grant: tags(k) }),
  ],
  [
    `give (?:a|another|a random)(?: random)?(?: friendly)? minion \\+(\\d+) (attack|health)(?: and ${Ks})?`,
    (n, stat, k) => about({ buff: stat === "attack" ? [+n, 0] : [0, +n], grant: tags(k) }),
  ],
  [`give (?:a|another|a random)(?: random)?(?: friendly)? minion ${Ks}`, (k) => about({ grant: tags(k) })],
  [`give your minions \\+(\\d+)/\\+(\\d+)`, (a, h) => exact({ team: [+a, +h] })],
  [
    `give your minions \\+(\\d+) (attack|health)`,
    (n, stat) => exact({ team: stat === "attack" ? [+n, 0] : [0, +n] }),
  ],
  [`give (?:all )?minions in your hand \\+(\\d+)/\\+(\\d+)`, (a, h) => exact({ hand: [+a, +h] })],
  [`give all minions in your hand \\+(\\d+)/\\+(\\d+)`, (a, h) => exact({ hand: [+a, +h] })],
  [`gain \\+(\\d+)/\\+(\\d+)`, (a, h) => exact({ self: [+a, +h] }), "minion"],
  [
    `gain \\+(\\d+) (attack|health)`,
    (n, stat) => exact({ self: stat === "attack" ? [+n, 0] : [0, +n] }),
    "minion",
  ],
  [`gain ${Ks}`, (k) => exact({ flags: tags(k) }), "minion"],
].map(([pattern, build, only]) => [RegExp(`^${pattern}$`), build, only]);

// Words that change nothing about how the engine plays the card.
const inert = [
  RegExp(`^${Ks}$`),
  /^(?:can't attack|can’t attack)$/,
  /^overload: ?\(\d+\)$/,
  /^costs? \(\d+\)$/,
  /^\(.*\)$/,
];
// Real, but it only adds an option or a small bonus the engine leaves out.
const minor = [/^tradeable$/, /^spell damage \+\d+$/, /^magnetic$/, /^forge$/, /^echo$/, /^twinspell$/];

const plain = (text) =>
  text
    .replace(/^\[x\]/, "")
    .replace(/<i>.*?<\/i>/gs, "")
    .replace(/<[^>]+>/g, "")
    .replace(/[$#](\d+)/g, "$1")
    .replace(/[\s\u00a0]+/g, " ")
    .replace(/ ([.,:;])/g, "$1")
    .trim();

const read = (clause, card) => {
  for (const [pattern, build, only] of clauses) {
    const found = (!only || only === card.type.toLowerCase()) && pattern.exec(clause);
    if (found) return build(...found.slice(1), card);
  }
};

// The player may pick the target, unless chance or the whole board decides.
const aim = (clause, effect) =>
  ["damage", "hit", "kill", "freeze", "silence"].some((k) => k in effect) && !/random|\ball\b/.test(clause)
    ? /minion/.test(clause)
      ? "minion"
      : "any"
    : undefined;

// Chain effects from several sentences without one overwriting another.
function chain(parts) {
  const [{ grade: _, ...first }, ...rest] = parts;
  const clash = rest.some((part) => Object.keys(part).some((k) => k !== "grade" && k in first));
  if (rest.length && !clash) return chain([Object.assign({}, first, ...rest.slice(0, 1)), ...rest.slice(1)]);
  return rest.length ? { ...first, extra: chain(rest) } : first;
}

const triggers = [
  [/^battlecry: ?/, "now"],
  [/^deathrattle: ?/, "death"],
  [/^battlecry and deathrattle: ?/, "both"],
  [/^at the end of your turn, ?/, "end"],
  [/^choose one ?[-–—] ?/, "choose"],
];

/**
 * The profile for one card of the raw file, with `cover` telling how much of
 * its text plays: `full`, `rough` or `none`.
 */
export function readCard(card) {
  const text = plain(card.text || "");
  const kind = card.type?.toLowerCase();
  if (kind === "hero" || kind === "location") return { cover: "none" };
  if (!text) return kind === "spell" ? { cover: "none" } : { cover: "full", profile: { grade: "base" } };
  const found = { now: [], death: [], end: [] };
  let picks;
  let rough = false;
  let ignored = false;
  let when = "now";
  // "Deal 3 damage. Draw a card." and "Battlecry: Gain 3 Armor and draw a card."
  for (let sentence of text.toLowerCase().split(/\.\s*(?=\S)|\.$/)) {
    sentence = sentence?.trim();
    if (!sentence) continue;
    let starts = false;
    for (const [pattern, next] of triggers) {
      if (!pattern.test(sentence)) continue;
      sentence = sentence.replace(pattern, "");
      when = next;
      starts = true;
      break;
    }
    // Keywords can lead without a full stop: "Taunt Battlecry: Draw a card."
    const lead =
      !starts &&
      RegExp(`^(${K}(?:[ ,]+(?:and )?${K})*) (battlecry|deathrattle|at the end of your turn)`).exec(sentence);
    if (lead) {
      sentence = sentence.slice(lead[1].length).trim();
      for (const [pattern, next] of triggers) {
        if (pattern.test(sentence)) {
          sentence = sentence.replace(pattern, "");
          when = next;
          break;
        }
      }
    }
    if (when === "choose") {
      sentence = sentence.split(/;? or /)[0];
      rough = true;
    }
    if (inert.some((pattern) => pattern.test(sentence))) continue;
    // An unfamiliar condition also covers the sentences behind it.
    if (when === "never" || /^[a-z -]+( \(\d+\))?:/.test(sentence)) {
      when = "never";
      ignored = true;
      continue;
    }
    if (minor.some((pattern) => pattern.test(sentence))) {
      rough = true;
      continue;
    }
    const whole = read(sentence, card);
    const pieces = whole ? [sentence] : sentence.split(/,? and (?=[a-z]+ )|, then /);
    const parts = whole ? [whole] : pieces.map((clause) => read(clause, card));
    if (parts.some((part) => !part)) {
      ignored = true;
      continue;
    }
    rough ||= parts.some((part) => part.grade === "estimate");
    if (when !== "death" && when !== "end")
      parts.forEach((part, i) => {
        picks ??= aim(pieces[i], part);
      });
    if (when === "both") {
      found.now.push(...parts);
      found.death.push(...parts);
    } else found[when === "choose" ? "now" : when].push(...parts);
  }
  const any = found.now.length + found.death.length + found.end.length > 0;
  if (ignored && !any) return { cover: "none" };
  if (!any && kind === "spell") return { cover: "none" };
  const profile = { grade: ignored || rough ? "estimate" : any ? "direct" : "base" };
  if (picks) profile.aim = picks;
  if (found.now.length) Object.assign(profile, chain(found.now));
  for (const key of ["death", "end"]) if (found[key].length) profile[key] = chain(found[key]);
  return { cover: ignored || rough ? "rough" : "full", profile };
}
