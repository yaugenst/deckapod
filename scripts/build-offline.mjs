// Package the static site as one double-clickable file. It has no reader for
// local studies at build time. An optional database is chosen at runtime.
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";

const docs = new URL("../docs/", import.meta.url);
const output = new URL("../output/", import.meta.url);
const read = (file, encoding = "utf8") => readFileSync(new URL(file, docs), encoding);
function bundle(input, format) {
  return execFileSync(
    "esbuild",
    ["--bundle", "--charset=utf8", "--target=es2022", "--log-level=error", `--format=${format}`],
    { cwd: docs, input, encoding: "utf8", maxBuffer: 10 << 20 },
  );
}

// Fail at build time if a static resource reference changes.
function embed(source, reference, content) {
  if (!source.includes(reference)) throw Error(`Missing resource reference ${reference}`);
  return source.replace(reference, () => content);
}

// Module workers on file URLs can fail the browser's origin check. Bundle
// the worker as a classic script and hand wasm-bindgen the bytes directly.
const wasm = read("engine/deckapod_bg.wasm", "base64");
const worker = bundle(
  embed(
    read("worker.js"),
    "const ready = init();",
    `const ready = init({module_or_path:Uint8Array.from(atob("${wasm}"), c=>c.charCodeAt(0))});`,
  ),
  "iife",
);
const url = `URL.createObjectURL(new Blob([${JSON.stringify(worker)}],{type:"text/javascript"}))`;
let app = embed(
  bundle(read("app.js"), "esm"),
  'new Worker(new URL("./worker.js", import.meta.url), { type: "module" })',
  `new Worker(${url})`,
);
// biome-ignore lint/suspicious/noTemplateCurlyInString: The generated script interpolates this at runtime.
app = embed(app, '<image href="./deckapod.png"', '<image href="${inlineCrab}"');
app = [
  'const inlineCrab=document.querySelector("link[rel=icon]").href;',
  'document.querySelector(".logo img").src=inlineCrab;',
  'document.documentElement.style.setProperty("--crab-art","url("+inlineCrab+")");',
  app,
]
  .join("\n")
  .replace(/<\/script/gi, "<\\/script");

const hash = createHash("sha256").update(app).digest("base64");
const csp = `default-src 'none'; script-src 'sha256-${hash}' 'wasm-unsafe-eval'; style-src 'unsafe-inline'; worker-src blob:; img-src data:; connect-src 'none'; form-action 'none'; base-uri 'none'`;
const css = embed(read("style.css"), 'url("./deckapod.png")', "var(--crab-art)");
let html = read("index.html").replace(/content="default-src [^"]*"/, `content="${csp}"`);
html = embed(html, 'href="./deckapod.png"', `href="data:image/png;base64,${read("deckapod.png", "base64")}"`);
html = embed(html, 'src="./deckapod.png"', "");
html = embed(
  html,
  'href="./licenses.txt"',
  `href="data:text/plain;base64,${read("licenses.txt", "base64")}" download="Deckapod-licenses.txt"`,
);
html = embed(html, '<link rel="stylesheet" href="./style.css">', `<style>${css}</style>`);
html = embed(html, '<script type="module" src="./app.js"></script>', `<script type="module">${app}</script>`);
mkdirSync(output, { recursive: true });
writeFileSync(new URL("Deckapod.html", output), html);
console.log("Wrote output/Deckapod.html (%d bytes)", Buffer.byteLength(html));
