// Every word on the page goes through here. The English is written in place, in
// the scripts and in index.html. Each other language is one file in lang/ that
// maps that English to its own words. To add one, list it here and write the
// file. `npm run words` names every text it still lacks.
export const languages = {
  en: { name: "English" },
  de: { name: "Deutsch", load: () => import("./lang/de.js") },
};

// A link with ?lang=de decides, then the last choice, then the browser. A draft
// opens by its link only.
function choose() {
  if (!globalThis.document) return "en"; // A script outside the page, such as a check.
  const known = (code) => code && Object.hasOwn(languages, code);
  const asked = new URLSearchParams(location.search).get("lang");
  try {
    if (known(asked)) localStorage.setItem("deckapod.language", asked);
    else {
      const last = localStorage.getItem("deckapod.language");
      if (known(last) && !languages[last].draft) return last;
    }
  } catch {
    // Private windows can refuse storage. The link and the browser still count.
  }
  if (known(asked)) return asked;
  const spoken = navigator.languages.map((tag) => tag.split("-")[0].toLowerCase());
  return spoken.find((code) => known(code) && !languages[code].draft) || "en";
}
export const language = choose();
/** The languages to offer. */
export const offered = Object.keys(languages).filter((code) => !languages[code].draft || code === language);

/** Texts that turned out to have no translation. The web checks read this. */
export const missing = new Set();
let words = {};
let sentences = {};
let patterns = [];
let letters = {};

/** Numbers as this language writes them, with the options of Intl.NumberFormat. */
export const number = (n, options) => new Intl.NumberFormat(language, options).format(n).replace("-", "−");
export const percent = (share, digits = 0) =>
  number(share, { style: "percent", minimumFractionDigits: digits, maximumFractionDigits: digits });
/** What this language prints in the corner of an ace or a court card. */
export const letter = (rank) => letters[rank] || rank;

// An entry is a text with {0} for the first value, a function of the values, or
// one text for each plural form of the first number, such as { one, few, other }.
const forms = new Intl.PluralRules(language);
function fill(entry, values) {
  if (typeof entry === "function") return entry(...values);
  if (typeof entry === "object") {
    const n = values.find((value) => typeof value === "number");
    return fill(entry[forms.select(n ?? 0)] ?? entry.other, values);
  }
  return entry.replace(/\{(\d+)\}/g, (_, i) =>
    typeof values[i] === "number" ? number(values[i]) : values[i],
  );
}
function find(entries, text) {
  if (Object.hasOwn(entries, text)) return entries[text];
  // Codes and numbers read the same everywhere.
  if (language !== "en" && /\p{Ll}{2}/u.test(text)) missing.add(text);
}

/** A text from the scripts: t`Take ${n}.` Pass numbers as numbers, but names of things, like a seed, as strings. */
export function t(strings, ...values) {
  const text = strings.reduce((before, part, i) => `${before}{${i - 1}}${part}`);
  return fill(find(words, text) ?? text, values);
}

// Look a finished text up, whole or by its pattern. The parts of a pattern can be
// phrases of their own, such as "soft 18".
function match(text) {
  if (Object.hasOwn(sentences, text)) return sentences[text];
  for (const [shape, entry] of patterns) {
    const parts = shape.exec(text)?.slice(1);
    if (parts)
      return fill(
        entry,
        parts.map((part) => match(part) ?? part),
      );
  }
}
/** A text the engine or the worker wrote, already filled in. */
export const translate = (text) => match(text) ?? find(sentences, text) ?? text;

/** Some engine texts are translated sentence by sentence. A sentence can start with a number. */
export const sentencesOf = (text) => text.split(/(?<=[.!?]) (?=[A-Z+×−\d])/);

// index.html carries its English. The longest piece with a translation wins, so
// a paragraph with a link inside can be translated as a whole.
const squeeze = (text) => text.replace(/\s+/g, " ").trim();
const attributes = ["aria-label", "placeholder", "title", "alt"];
function localize(el) {
  if (!el.translate || el.localName === "noscript") return;
  for (const name of attributes) {
    const text = el.getAttribute(name);
    if (text) el.setAttribute(name, find(words, text) ?? text);
  }
  const whole = squeeze(el.innerHTML);
  if (whole && Object.hasOwn(words, whole)) {
    el.innerHTML = words[whole];
    return;
  }
  for (const node of [...el.childNodes]) {
    if (node.nodeType === Node.ELEMENT_NODE) localize(node);
    if (node.nodeType !== Node.TEXT_NODE) continue;
    const text = squeeze(node.data);
    if (/^\d{1,3}(,\d{3})+$/.test(text)) node.data = number(Number(text.replaceAll(",", "")));
    else if (text) node.data = node.data.replace(/\S.*\S|\S/s, () => find(words, text) ?? text);
  }
}

/** What a text with {0} in it looks like once it is filled in. */
export function pattern(text) {
  const fixed = text.split(/\{\d+\}/).map((part) => part.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"));
  return new RegExp(`^${fixed.join("(.+?)")}$`);
}

/** Load the language and turn the page into it. Everything else starts after this. */
export async function speak() {
  document.documentElement.lang = language;
  const { load } = languages[language];
  if (!load) return;
  const loaded = await load();
  ({ words, letters = {} } = loaded);
  sentences = { ...loaded.cards, ...loaded.engine };
  patterns = Object.entries(sentences)
    .filter(([text]) => text.includes("{0}"))
    // The most specific pattern goes first.
    .sort(([a], [b]) => b.length - a.length)
    .map(([text, entry]) => [pattern(text), entry]);
  const about = document.querySelector("meta[name=description]");
  about.content = find(words, about.content) ?? about.content;
  localize(document.body);
}
