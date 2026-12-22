// The page shell. The address picks the view, so links, reloads and the Back
// button all work: `#draw` opens a game and `#about/scores` a part of the guide.

import { icon } from "./art.js";
import { catalog, markTab, renderCatalog } from "./catalog.js";
import { welcome } from "./home.js";
import { soundButtons } from "./sound.js";
import { leaveStudy, openStudy } from "./study.js";
import { language, languages, offered, t } from "./text.js";
import { $, ask } from "./ui.js";
import { flood } from "./water.js";

const views = ["home", "study", "guide", "stage"];
let game, mounted, goodbye;

function show(view, title) {
  for (const id of views) $(id).hidden = id !== view;
  $("memory").hidden = view !== "study";
  document.title = title ? `${title} · Deckapod` : "Deckapod";
}

async function play({ title, load }) {
  const root = document.createElement("div");
  $("stage").replaceChildren(root);
  show("stage", title);
  try {
    const { mount } = await load();
    if (root.isConnected) mounted = mount(root, { ask });
  } catch (e) {
    if (!root.isConnected) return;
    root.className = "error";
    root.textContent = t`${title} could not start. ${e.message}`;
  }
}

function open() {
  const [id, part] = location.hash.slice(1).split("/");
  if (id === game) return $(part)?.scrollIntoView();
  const first = game === undefined;
  game = id;
  mounted?.unmount();
  mounted = undefined;
  goodbye?.();
  goodbye = undefined;
  $("stage").replaceChildren();
  markTab(id);
  const entry = Object.hasOwn(catalog, id) ? catalog[id] : undefined;
  if (entry?.load) play(entry);
  else if (entry) {
    show("study", entry.title);
    openStudy(id);
    goodbye = leaveStudy;
  } else if (id === "about") show("guide", t`How it works`);
  else {
    show("home");
    goodbye = welcome();
  }

  // Start each view at its top, and let a keyboard or screen reader follow.
  if (first && !part) return;
  scrollTo(0, 0);
  const view = $(views.find((v) => !$(v).hidden));
  view.querySelector("h1")?.focus({ preventScroll: true });
  if (part) $(part)?.scrollIntoView();
}

// Switching loads the page again in the other language, at the same place.
function renderLanguages() {
  const nav = $("languages");
  nav.hidden = offered.length < 2;
  nav.replaceChildren(
    ...offered.map((code) => {
      const link = document.createElement("a");
      link.href = `?lang=${code}`;
      link.lang = link.hreflang = code;
      link.textContent = code.toUpperCase();
      link.title = link.ariaLabel = languages[code].name;
      if (code === language) link.setAttribute("aria-current", "true");
      link.onclick = () => {
        link.hash = location.hash;
      };
      return link;
    }),
  );
}

flood();
$("sound").innerHTML = soundButtons(icon);
renderLanguages();
renderCatalog();
addEventListener("hashchange", open);
open();
