// Run the checked-in Pages site at a project subpath, then disconnect before importing a fixture.
import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright-core";

const docs = new URL("../docs/", import.meta.url);
const base = "https://example.test/deckapod/";
const assets = new Set(readdirSync(docs, { recursive: true }));
const browser = await chromium.launch({ channel: "chrome" });
try {
  const context = await browser.newContext();
  const failures = [];
  await context.route("**/*", (route) => {
    const url = route.request().url();
    const file = url.slice(base.length) || "index.html";
    if (url.startsWith(base) && assets.has(file)) {
      return route.fulfill({ path: fileURLToPath(new URL(file, docs)) });
    }
    failures.push(url);
    return route.abort();
  });
  const page = await context.newPage();
  page.setDefaultTimeout(10000);
  page.on("pageerror", (e) => failures.push(e.message));
  const results = async (count) => {
    await page.locator("#table[aria-busy=false]").waitFor();
    assert.match(await page.locator("#meta").innerText(), new RegExp(`\\b${count} lines\\b`));
    assert.equal(await page.locator(".winner").count(), 1);
  };

  await page.goto(base);
  await results(26);
  await page.locator("#take").click();
  await page.locator("#detail[open]").waitFor();
  await page.keyboard.press("Escape");
  await page.setViewportSize({ width: 390, height: 844 });
  for (const [game, lines] of [
    ["blackjack", 4],
    ["cribbage", 15],
    ["hearthstone", 0],
  ]) {
    await page.locator("#games").click();
    await page.locator(`[data-game=${game}]`).click();
    if (lines) await results(lines);
    assert(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
  }

  await page.locator("#start").click();
  await context.unrouteAll({ behavior: "wait" });
  await context.setOffline(true);
  context.on("request", (request) => {
    if (request.url().startsWith("http")) failures.push(request.url());
  });
  const cards = Array.from({ length: 28 }, (_, i) => ({
    id: `FIXTURE_${i}`,
    type: "MINION",
    collectible: true,
    cost: 1 + (i % 7),
    attack: 2,
    health: 3,
  }));
  await page.locator("#file").setInputFiles({
    name: "fixture.42.json",
    mimeType: "application/json",
    buffer: Buffer.from(JSON.stringify(cards)),
  });
  await page.locator("#inspect").click();
  await page.locator("#decks-step button[type=submit]").click();
  await results(3);
  await page.locator("#position").click();
  await page.locator("#table[aria-busy=false]").waitFor();
  await page.locator("#rows .winner").waitFor();
  assert.equal(await page.locator("#error").isVisible(), false);

  await page.goto(new URL("../output/Deckapod.html", import.meta.url).href);
  await results(26);
  assert.deepEqual(failures, []);
  console.log("Browser checks passed for all four studies and the offline bundle.");
} finally {
  await browser.close();
}
