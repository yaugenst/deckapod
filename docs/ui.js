import { icon } from "./art.js";
import { number, t, translate } from "./text.js";

export const $ = (id) => document.getElementById(id);
export const escapeHtml = (text) =>
  String(text)
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;");
export const signed = (text) => text.replace("-", "−");
export const count = (n) => number(n);
export function message(id, text = "") {
  $(id).textContent = text;
  $(id).hidden = !text;
}

for (const el of document.querySelectorAll("[data-icon]"))
  el.insertAdjacentHTML("afterbegin", icon(el.dataset.icon));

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
  if (error) waiter.reject(Error(translate(error)));
  else waiter.resolve(result);
};
worker.onerror = () => {
  for (const { reject } of pending.values())
    reject(Error(t`The simulation worker could not start. Serve the site over HTTP and reload.`));
  pending.clear();
};
