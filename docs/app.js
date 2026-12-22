// The page shell. The address picks the view, so links, reloads and the Back
// button all work: `#draw` opens a game and `#about/scores` a part of the guide.
import { catalog, markTab, renderCatalog } from "./catalog.js";
import { openStudy } from "./study.js";
import { $, ask } from "./ui.js";

const views = ["home", "study", "guide", "stage"];
let game, mounted;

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
    root.textContent = `${title} could not start. ${e.message}`;
  }
}

function open() {
  const [id, part] = location.hash.slice(1).split("/");
  if (id === game) return $(part)?.scrollIntoView();
  const first = game === undefined;
  game = id;
  mounted?.unmount();
  mounted = undefined;
  $("stage").replaceChildren();
  markTab(id);
  const entry = Object.hasOwn(catalog, id) ? catalog[id] : undefined;
  if (entry?.load) play(entry);
  else if (entry) {
    show("study", entry.title);
    openStudy(id);
  } else if (id === "about") show("guide", "How it works");
  else show("home");

  // Start each view at its top, and let a keyboard or screen reader follow.
  if (first && !part) return;
  scrollTo(0, 0);
  const view = $(views.find((v) => !$(v).hidden));
  view.querySelector("h1")?.focus({ preventScroll: true });
  if (part) $(part)?.scrollIntoView();
}

renderCatalog();
addEventListener("hashchange", open);
open();
