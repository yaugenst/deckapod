// Run the built site at a Pages subpath, then disconnect before importing a fixture.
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
  // A picture the page may not load only shows up here.
  page.on("console", (entry) => entry.type() === "error" && failures.push(entry.text()));
  const settled = () => page.locator("#workbench[aria-busy=false]").waitFor();
  const results = async (count) => {
    await page.locator("#meta", { hasText: new RegExp(`\\b${count} lines\\b`) }).waitFor();
    await settled();
    assert.equal(await page.locator("#rows .winner").count(), 1);
    assert.equal(await page.locator("#error").isVisible(), false);
  };
  const fits = async () =>
    assert(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), "Page is too wide");

  // The front page leads to every game, and Back returns to it.
  await page.goto(base);
  assert.equal(await page.locator("dialog").count(), 0);
  await page.locator(".tile[href='#draw']").click();
  await results(26);
  await page.goBack();
  await page.locator("#home").waitFor();
  await page.goForward();
  await results(26);

  // Play a whole round of Mau-Mau, leaving the table once on the way.
  const table = await context.newPage();
  table.on("pageerror", (e) => failures.push(e.message));
  await table.addInitScript(() => {
    Math.random = () => 0.25; // The same deal every time.
  });
  await table.clock.install();
  await table.goto(`${base}#maumau`);
  const mine = table.locator(
    [".mm-suits button", ".mm-hand .fits", ".mm-stock button:enabled"]
      .map((button) => `.mm-table[aria-busy=false] ${button}`)
      .join(),
  );
  const over = table.locator(".mm-prompt [data-next]");
  for (let moves = 0; !(await over.count()); ) {
    await table.locator(".mm-table[aria-busy=false]").waitFor();
    if (!(await mine.count())) {
      await table.clock.fastForward(1000);
      continue;
    }
    if (++moves === 3) {
      const held = await table.locator(".mm-hand .card").count();
      await table.locator("#tabs [href='#draw']").click();
      await table.locator("#tabs [href='#maumau']").click();
      await mine.first().waitFor();
      assert.equal(await table.locator(".mm-hand .card").count(), held);
    }
    await mine.first().click();
    assert(moves < 200, "Mau-Mau did not finish");
  }
  assert.match(await table.locator(".mm-score").innerText(), /you 1, crab 0|you 0, crab 1/);
  await over.click();
  await table.locator(".mm-hand .card").nth(4).waitFor();
  await table.close();

  // Play on the table, take the move back, then read a line in the ranking.
  await page.locator("#practice").check();
  assert.equal(await page.locator("#rows").isVisible(), false);
  await page.locator("#take").click();
  await page.locator(".verdict").waitFor();
  assert.equal(await page.locator(".showdown .card").count(), 10);
  assert.equal(await page.locator(".mine").count(), 1);
  await page.locator("#undo").click();
  await page.locator("#practice").uncheck();
  await page.locator("#rows button").nth(1).click();
  await page.locator(".detail .trace").waitFor();

  // Changing the hand happens in the table's place.
  await page.locator("#edit").click();
  assert.equal(await page.locator("#table").isVisible(), false);
  await page.locator("#clear").click();
  for (const card of ["Ace", "King", "Queen", "Jack", "10"]) {
    await page.locator(`#deck [aria-label="${card} of hearts"]`).click();
  }
  await page.locator("#apply-hand").click();
  await page.locator("#table", { hasText: "Royal flush" }).waitFor();
  await page.locator("#seed").fill("-1");
  await page.locator("#seed").blur();
  await page.locator("#error", { hasText: "Seed" }).waitFor();
  await page.locator("#shuffle").click();
  await results(26);

  await page.setViewportSize({ width: 390, height: 844 });
  for (const [game, lines, move] of [
    ["blackjack", 4, "[data-plan=hit19]"],
    ["cribbage", 15, "#take"],
    ["hearthstone"],
  ]) {
    await page.locator(`#tabs [href="#${game}"]`).click();
    await page.locator(`#tabs [href="#${game}"][aria-current]`).waitFor();
    if (lines) {
      await results(lines);
      await fits();
      if (game === "cribbage") for (const i of [0, 5]) await page.locator("#table .card").nth(i).click();
      await page.locator(move).click();
      await page.locator(".verdict").waitFor();
    }
    await fits();
  }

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
  await page.locator("#table .lane").first().waitFor();
  await settled();
  await page.locator("#edit").click();
  await page.locator("#hp").fill("77");
  await page.locator("#edit-form button[type=submit]").click();
  await page.locator("#table .lane", { hasText: "77" }).waitFor();
  await page.locator("#rows .winner").waitFor();
  assert.equal(await page.locator("#error").isVisible(), false);
  await fits();

  await page.goto(new URL("../output/Deckapod.html#maumau", import.meta.url).href);
  await page.locator(".mm-hand .card").nth(4).waitFor();
  assert(await page.locator(".mm-crab img").evaluate((img) => img.decode().then(() => img.naturalWidth > 0)));
  await page.goto(new URL("../output/Deckapod.html#draw", import.meta.url).href);
  await results(26);
  await page.locator("#take").click();
  await page.locator(".verdict").waitFor();
  assert.deepEqual(failures, []);
  console.log("Browser checks passed for Mau-Mau, all four studies and the offline bundle.");
} finally {
  await browser.close();
}
