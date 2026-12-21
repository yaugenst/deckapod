import { icon } from "./art.js";

export const $ = (id) => document.getElementById(id);
export const escapeHtml = (text) =>
  String(text)
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;");
export const count = (n) => n.toLocaleString("en-US");
export function message(id, text = "") {
  $(id).textContent = text;
  $(id).hidden = !text;
}
export function label(id, pic, text) {
  $(id).innerHTML = icon(pic) + escapeHtml(text);
}

for (const el of document.querySelectorAll("[data-icon]"))
  el.insertAdjacentHTML("afterbegin", icon(el.dataset.icon));
for (const el of document.querySelectorAll("[data-close]")) el.onclick = () => el.closest("dialog").close();
for (const dialog of document.querySelectorAll("dialog")) {
  dialog.onclick = (event) => {
    if (event.target !== dialog) return;
    const rect = dialog.getBoundingClientRect();
    if (
      event.clientX < rect.left ||
      event.clientX > rect.right ||
      event.clientY < rect.top ||
      event.clientY > rect.bottom
    )
      dialog.close();
  };
}

const worker = new Worker(new URL("./worker.js", import.meta.url), { type: "module" });
const pending = new Map();
let next = 0;
export function ask(type, args = {}) {
  const id = ++next;
  return new Promise((resolve, reject) => {
    pending.set(id, { resolve, reject });
    worker.postMessage({ id, type, ...args });
  });
}
worker.onmessage = ({ data: { id, result, error } }) => {
  const waiter = pending.get(id);
  pending.delete(id);
  if (error) waiter.reject(Error(error));
  else waiter.resolve(result);
};
worker.onerror = () => {
  for (const { reject } of pending.values())
    reject(Error("The simulation worker could not start. Serve the site over HTTP and reload."));
  pending.clear();
};
