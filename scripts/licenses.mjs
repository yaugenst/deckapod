// Collect the MIT option for each locked web dependency, including build tools.
// Keep distinct copyright notices even when the permission text is identical.
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../", import.meta.url));
const read = (file) =>
  readFileSync(file, "utf8")
    .trim()
    .replace(/[ \t]*\r?\n/g, "\n");
const { packages } = JSON.parse(
  execFileSync(
    "cargo",
    ["metadata", "--locked", "--format-version", "1", "--filter-platform", "wasm32-unknown-unknown"],
    { cwd: root, encoding: "utf8" },
  ),
);
const notices = new Map();
for (const pkg of packages) {
  if (!pkg.source) continue;
  const dir = dirname(pkg.manifest_path);
  const files = [join(dir, "LICENSE-MIT")];
  if (existsSync(join(dir, "COPYRIGHT"))) files.push(join(dir, "COPYRIGHT"));
  if (pkg.license.includes("Unicode-3.0")) files.push(join(dir, "LICENSE-UNICODE"));
  const text = files.map(read).join("\n\n");
  if (!notices.has(text)) notices.set(text, []);
  notices.get(text).push(`${pkg.name} ${pkg.version}`);
}

const license = read(join(root, "LICENSE"));
const sections = [
  `Deckapod\nhttps://github.com/yaugenst/deckapod\n\n${license}`,
  "Rust standard library\nhttps://thanks.rust-lang.org/\n\n" +
    license.replace(/^Copyright .+$/m, "Copyright (c) The Rust Project Developers"),
  `Caprasimo font\nhttps://github.com/docrepair-fonts/caprasimo-fonts\n\n${read(join(root, "docs/fonts/OFL.txt"))}`,
  ...Array.from(notices, ([text, names]) => `${names.sort().join("\n")}\n\n${text}`).sort(),
];
writeFileSync(
  join(root, "docs/licenses.txt"),
  `${sections.join("\n\n----------------------------------------\n\n")}\n`,
);
