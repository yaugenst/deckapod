// Run the built site at a Pages subpath, then disconnect before importing a fixture.
import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright-core";

// Play the duel far enough to use every way of moving a card, on a phone-sized
// page. The engine's own tests cover the rules.
async function duel(page, fits) {
  const ready = () => page.locator(".duel[aria-busy=false]").waitFor();
  await page.locator("#tabs [href='#duel']").click();
  await page.locator(".duel-setup").waitFor();
  await fits();
  // Generated rules text has to fit on its card.
  await page.locator(".deck-list details").click();
  const decks = page.locator("[name=mine]");
  for (let i = 0; i < (await decks.count()); i++) {
    await decks.nth(i).check({ force: true });
    await page.locator(".deck-list details").evaluate((d) => {
      d.open = true;
    });
    const tight = await page.locator(".deck-list .dcard").evaluateAll((cards) =>
      cards
        .filter((c) => {
          const [text, foot] = [".text", ".tribe"].map((q) => c.querySelector(q).getBoundingClientRect());
          return text.bottom > foot.top + 1 || foot.bottom > c.getBoundingClientRect().bottom;
        })
        .map((c) => c.textContent),
    );
    assert.deepEqual(tight, [], "Card text overflows");
  }
  await page.locator("[name=level]").first().check({ force: true });
  await page.locator(".duel-setup .primary").click();
  await page.locator("[data-swap='0']").click();
  await page.locator("[data-do=keep]", { hasText: "Replace 1" }).click();
  await ready();

  // Leave while the crab is thinking. The setup must stay, and the match resumes.
  await page.locator("[data-do=end]").click();
  await page.locator("[data-do=setup]").click();
  await page.waitForTimeout(1500);
  await page.locator(".duel-setup").waitFor();
  await page.locator("[data-do=resume]").click();
  await page.locator(".duel-table").waitFor();
  await ready();

  // Play whatever is possible, first by clicking and then by dragging.
  const used = new Set();
  for (let step = 0; step < 60 && used.size < 2; step++) {
    await ready();
    if (await page.locator("[data-do=again]").count()) break;
    const pick = page.locator(".offer [data-act]");
    if (await pick.count()) {
      await pick.first().click();
      await page.waitForTimeout(50);
      continue;
    }
    const cards = page.locator(".grip-card.can, .shelf .piece.can");
    const lines = await page.locator(".log li").count();
    if (!(await cards.count())) {
      await page.locator("[data-do=end]").click();
      await page.waitForTimeout(50);
      continue;
    }
    const at = { x: 12, y: 30 };
    const way = used.has("click") ? "drag" : "click";
    if (way === "click") {
      await cards.first().click({ position: at });
      await page.waitForTimeout(50);
      if (await page.locator(".aim").count()) await page.locator(".aim").first().click();
    } else {
      const box = await cards.first().boundingBox();
      await page.mouse.move(box.x + at.x, box.y + at.y);
      await page.mouse.down();
      await page.mouse.move(box.x + at.x, box.y - 20, { steps: 3 });
      const aim = page.locator(".aim").first();
      const to = (await aim.count()) ? await aim.boundingBox() : { ...box, y: box.y - 150 };
      await page.mouse.move(to.x + to.width / 2, to.y + to.height / 2, { steps: 3 });
      await page.mouse.up();
    }
    await page.waitForTimeout(50);
    await ready();
    const moved = (await page.locator(".log li").count()) > lines;
    const choosing = await page.locator(".offer, [data-do=again]").count();
    assert(moved || choosing, `The ${way} did nothing`);
    used.add(way);
  }
  assert.equal(used.size, 2, "Never found a move to try");
  await fits();

  // A reload brings back the same table.
  await ready();
  const table = () => page.locator(".mat").innerText();
  const before = await table();
  await page.reload();
  await page.locator("[data-do=resume]").click();
  await page.locator(".duel-table").waitFor();
  await ready();
  assert.equal(await table(), before);
  const hint = page.locator("[data-do=hint]:enabled");
  if (await hint.count()) {
    await hint.click();
    await page.locator(".advice li").first().waitFor();
  }
}

const docs = new URL("../docs/", import.meta.url);
const base = "https://example.test/deckapod/";
const assets = new Set(readdirSync(docs, { recursive: true }));
const browser = await chromium.launch({ channel: "chrome" });
try {
  const context = await browser.newContext();
  const failures = [];
  await context.route("**/*", (route) => {
    const url = route.request().url();
    const file = url.split("?")[0].slice(base.length) || "index.html";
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
    await settled();
    await page.locator("#analysis .meta", { hasText: new RegExp(`^${count} `) }).waitFor();
    assert.equal(await page.locator("#analysis .winner").count(), 1);
    assert.equal(await page.locator("#error").isVisible(), false);
  };
  const fits = async () =>
    assert(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), "Page is too wide");

  // The front page leads to every game, and Back returns to it.
  await page.goto(base);
  assert.equal(await page.locator("dialog").count(), 0);
  await page.locator(".tile[href='#draw']").click();
  const panel = page.locator("#analysis");
  await panel.locator(".covered").waitFor();
  await page.goBack();
  await page.locator("#home").waitFor();
  await page.goForward();
  await panel.locator(".covered").waitFor();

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

  // Play first and compare after, or take the move back and compare before.
  await settled();
  assert.equal(await panel.locator(".ranking").isVisible(), false);
  await page.locator("#take").click();
  await page.locator(".verdict").waitFor();
  assert.equal(await page.locator(".showdown .card").count(), 10);
  await results(26);
  assert.equal(await panel.locator(".mine").count(), 1);
  assert.equal(await panel.locator(".timeline .you b").count(), 1);
  await page.locator("#undo").click();
  assert.equal(await panel.locator(".timeline").isVisible(), false);
  await panel.locator(".rows button").nth(1).click();
  await panel.locator(".detail .trace").waitFor();
  await panel.locator("[data-act=play]").click();
  await page.locator(".verdict").waitFor();

  // The next hand is covered again until you ask. Earlier moves stay listed.
  await page.locator("#next").click();
  await panel.locator(".covered").waitFor();
  await panel.locator("[data-entry]").click();
  await panel.locator(".which", { hasText: "Discard" }).waitFor();
  await panel.locator("[data-back]").click();
  await panel.locator("[data-early]").check();
  await results(26);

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
  await duel(page, fits);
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
    attack: 1 + (i % 7),
    health: 2 + (i % 7),
  }));
  const file = {
    name: "fixture.42.json",
    mimeType: "application/json",
    buffer: Buffer.from(JSON.stringify(cards)),
  };
  await page.locator("#file").setInputFiles(file);

  // A file alone deals a board. Build a turn on it and compare it.
  const board = page.locator("#table");
  await board.locator(".arena").waitFor();
  await panel.locator(".winner").waitFor();
  await settled();
  await fits();
  await board.locator(".hand-cards .can").first().click();
  await board.locator(".turn-bar li").waitFor();
  await board.locator("[data-act=submit]").click();
  await board.locator(".verdict").waitFor();
  assert.equal(await panel.locator(".mine").count(), 1);
  await board.locator("[data-act=again]").click();
  await board.locator(".turn-bar").waitFor();

  // Edit the board in the table's place.
  await page.locator("#edit").click();
  assert.equal(await board.isVisible(), false);
  await page.locator("#hp").fill("77");
  await page.locator("#our-side .search input").first().fill("fixture 13");
  await page.keyboard.press("Enter");
  await page.locator("#edit-form button[type=submit]").click();
  await board.locator("[data-hero=us]", { hasText: "77" }).waitFor();
  await board.locator(".units.us", { hasText: "FIXTURE_13" }).waitFor();
  await settled();
  assert.equal(await page.locator("#error").isVisible(), false);
  await fits();

  // Compare whole games, then step through one.
  await page.locator("#selfplay").click();
  await results(3);
  await board.locator("[data-watch]").click();
  const seen = await board.locator(".said").textContent();
  await board.locator('[data-go="1"]').click();
  assert.notEqual(await board.locator(".said").textContent(), seen);
  await board.locator("[data-go=leave]").click();
  await fits();

  // Paste a list over a deck. An unknown card is named, not dropped in silence.
  await page.locator("#decks").click();
  const deck = page.locator(".deck-builder").first();
  await deck.locator("input[type=text]").evaluate((input) => {
    const clipboardData = new DataTransfer();
    clipboardData.setData("text", "2x FIXTURE_1\n2x FIXTURE_2\n4x FIXTURE_3\n1x Kraken");
    input.dispatchEvent(new ClipboardEvent("paste", { clipboardData, bubbles: true, cancelable: true }));
  });
  await page.locator("#library", { hasText: "Kraken" }).waitFor();
  await deck.getByText("8 cards").waitFor();
  await page.locator("#decks-step button[type=submit]").click();
  await results(3);

  // Another language opens by its link, and switching keeps the place. The
  // offline file carries every language.
  const offline = new URL("../output/Deckapod.html", import.meta.url).href;
  await page.goto(`${offline}?lang=de#about`);
  await page.locator("html[lang=de] #about-title", { hasText: "So geht’s" }).waitFor();
  await page.locator("#languages [lang=en]").click();
  await page.locator("html[lang=en] #about-title", { hasText: "How it works" }).waitFor();

  await page.goto(`${offline}#maumau`);
  await page.locator(".mm-hand .card").nth(4).waitFor();
  assert(await page.locator(".mm-crab img").evaluate((img) => img.decode().then(() => img.naturalWidth > 0)));
  await page.goto(`${offline}#draw`);
  await page.locator("#take").click();
  await page.locator(".verdict").waitFor();
  await page.locator("#tabs [href='#duel']").click();
  await page.locator(".duel-setup .primary").click();
  await page.locator("[data-do=keep]").click();
  await page.locator(".duel[aria-busy=false] [data-do=end]").waitFor();

  // The browser keeps the cards between visits until told to forget them.
  await page.locator('#tabs [href="#hearthstone"]').click();
  await page.locator("#file").setInputFiles(file);
  await board.locator(".arena").waitFor();
  await page.reload();
  await board.locator(".arena").waitFor();
  await page.locator("#decks").click();
  await page.locator("#forget").click();
  await page.locator("#file-step").waitFor();
  assert.deepEqual(failures, []);
  console.log("Browser checks passed for all four studies, the duel, Mau-Mau and the offline bundle.");
} finally {
  await browser.close();
}
