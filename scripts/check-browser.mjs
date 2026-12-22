// Run the built site at a Pages subpath, then disconnect before importing a fixture.
import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright-core";

// Play the duel far enough to use every way of moving a card, on a phone-sized
// page. The engine's own tests cover the rules.
const cardFile = fileURLToPath(new URL("../cards/test-file.json", import.meta.url));

// Bring a file, build a deck from its cards and use a weapon and a secret.
async function hearthstone(page, fits) {
  await page.locator(".bring input").setInputFiles(cardFile);
  const bench = page.locator(".bench");
  const search = bench.locator(".search input");
  await search.evaluate((input) => {
    const clipboardData = new DataTransfer();
    clipboardData.setData("text", "### Pond\n10x Fishing Spear\n10x Hollow Log\n9x Toad\n1x Fog\n1x Kraken");
    input.dispatchEvent(new ClipboardEvent("paste", { clipboardData, bubbles: true, cancelable: true }));
  });
  await bench.locator(".note", { hasText: "Fog, Kraken" }).waitFor();
  await search.fill("toa");
  await page.keyboard.press("Enter");
  await bench.getByText("30 cards").waitFor();
  await fits();
  await bench.locator("[data-keep]").click();
  await page.locator(".deck:has(:checked)", { hasText: "Pond" }).waitFor();
  await page.locator("[name=level]").first().check({ force: true });
  await page.locator(".duel-setup [type=submit]").click();
  await page.locator("[data-do=keep]").click();

  const end = page.locator(".duel[aria-busy=false] .end:enabled");
  const over = page.locator(".finale");
  for (const [card, sign] of [
    ["Fishing Spear", ".ours .weapon"],
    ["Hollow Log", ".ours .secret"],
  ]) {
    const play = page.locator(`.grip-card.can[aria-label^="${card}"]`).first();
    await end.waitFor({ timeout: 30000 });
    for (let turn = 0; turn < 12 && !(await play.count()); turn++) {
      await end.click({ timeout: 30000 });
      await end.or(over).first().waitFor({ timeout: 30000 });
    }
    await play.focus();
    await page.keyboard.press("Enter");
    await page.locator(sign).waitFor();
    await fits();
  }
}

// Take a card out of the hand with the mouse, and tell where it was.
async function lift(page, card) {
  await card.scrollIntoViewIfNeeded();
  // Cards in a fan overlap, and one that is pointed at or focused covers its
  // neighbors. Leave them all alone, then take the middle of what shows.
  await page.mouse.move(1, 1);
  const at = await card.evaluate((el) => {
    document.activeElement.blur();
    const box = el.getBoundingClientRect();
    const y = box.top + 30;
    const free = [];
    for (let x = Math.ceil(box.left); x < box.right; x++)
      if (el.contains(document.elementFromPoint(x, y))) free.push(x);
    return { x: free[free.length >> 1], y };
  });
  await page.mouse.move(at.x, at.y);
  await page.mouse.down();
  await page.mouse.move(at.x, at.y - 20, { steps: 3 });
  return at;
}

async function duel(page, fits) {
  const over = page.locator(".finale");
  const choice = page.locator(".duel[aria-busy=false] .offer [data-act]");
  const end = page.locator(".duel[aria-busy=false] .end:enabled");
  // The crab takes its time over a long turn.
  const ready = () => end.or(choice).or(over).first().waitFor({ timeout: 30000 });
  await page.locator("#tabs [href='#duel']").click();
  await page.locator(".duel-setup").waitFor();
  await fits();
  // Generated rules text has to fit on its card.
  const decks = page.locator("[name=mine]");
  for (let i = 0; i < (await decks.count()); i++) {
    await decks.nth(i).check({ force: true });
    const list = page.locator("#duel-list details");
    await list.evaluate((d) => {
      d.open = true;
    });
    const tight = await list.locator(".dcard").evaluateAll((cards) =>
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
  await page.locator("[name=style][value=brawler]").check({ force: true });
  await page.locator(".duel-setup [type=submit]").click();
  await page.locator("[data-swap='0']").click();
  await page.locator("[data-do=keep]", { hasText: "Replace 1" }).click();
  await ready();

  // Leave while the crab is thinking. The setup must stay, and the match resumes.
  await end.click();
  await page.locator("[data-do=setup]").click();
  await page.waitForTimeout(1500);
  await page.locator(".duel-setup").waitFor();
  await page.locator("[data-do=resume]").click();
  await ready();

  // Play whatever is possible, first by clicking and then by dragging.
  const moves = page.locator("#stage .timeline .you");
  const used = new Set();
  for (let step = 0; step < 60 && used.size < 2 && !(await over.count()); step++) {
    if (await choice.count()) {
      await choice.first().click();
      await ready();
      continue;
    }
    const cards = page.locator(".grip-card.can, .shelf[data-row='0'] .can");
    if (!(await cards.count())) {
      await end.click();
      await ready();
      continue;
    }
    const before = await moves.count();
    const way = used.has("click") ? "drag" : "click";
    const aim = page.locator(".aim").first();
    const card = cards.first();
    if (way === "click") {
      await card.focus();
      await page.keyboard.press("Enter");
      if (await aim.count()) await aim.click();
    } else {
      const at = await lift(page, card);
      const to = (await aim.count())
        ? await aim.boundingBox()
        : { x: at.x, y: at.y - 160, width: 0, height: 0 };
      await page.mouse.move(to.x + to.width / 2, to.y + to.height / 2, { steps: 4 });
      await page.mouse.up();
    }
    await ready();
    const moved = (await moves.count()) > before;
    assert(moved || (await choice.or(over).count()), `The ${way} did nothing`);
    used.add(way);
  }
  assert.equal(used.size, 2, "Never found a move to try");
  await fits();

  // A reload brings back the same table and the moves so far.
  const table = async () => [await page.locator(".mat").innerText(), await moves.count()];
  const before = await table();
  await page.reload();
  await page.locator("[data-do=resume]").click();
  await ready();
  assert.deepEqual(await table(), before);
  // The analysis shows by itself, because the box was ticked at another table.
  if (await end.count()) await page.locator("#stage .winner").waitFor();
}

// Beat a tide with the moves the analysis likes, shop, then lose on purpose.
async function highTide(page, fits) {
  const idle = page.locator(".tide:not(.busy)");
  const cards = page.locator(".ht-hand [data-card]");
  const stall = page.locator(".ht-wares");
  const end = page.locator(".ht-end");
  // A click on the table while a hand is counted hurries it along.
  const counted = async () => {
    await page.locator(".ht-count").click();
    await idle.waitFor({ timeout: 30000 });
  };
  await page.locator(".tide .lounge").waitFor();
  await fits();
  await page.locator("[name=level]").first().check({ force: true });
  await page.locator(".duel-setup [type=submit]").click();
  await cards.nth(7).waitFor();
  await fits();

  // A sixth card stays where it is. The sum of the picked ones shows at once.
  for (let i = 0; i < 6; i++) await cards.nth(i).click();
  assert.equal(await page.locator(".ht-hand [aria-pressed=true]").count(), 5);
  await page.locator(".ht-sum:not(.empty)").waitFor();
  await page.locator("[data-do=discard]").click();
  await idle.waitFor();
  assert.equal(await cards.count(), 8);

  await page.locator("#stage [data-early]").check();
  for (let moves = 0; !(await stall.count()); moves++) {
    assert(moves < 8 && !(await end.count()), "The best moves did not beat the first tide");
    await page.locator("#stage .winner > [aria-expanded=false]").click();
    await page.locator("#stage .winner [data-act=play]").click();
    if (await page.locator(".tide.busy .ht-sand [data-card]").count()) await counted();
    await idle.waitFor({ timeout: 30000 });
  }
  await fits();
  const purse = page.locator(".ht-money b");
  const pearls = await purse.textContent();
  await page.locator("[data-buy]:enabled").first().click();
  await page.waitForFunction((was) => document.querySelector(".ht-money b").textContent !== was, pearls);
  await fits();

  // A reload brings back the same table.
  const table = async () => [await page.locator(".ht-side").innerText(), await stall.innerText()];
  await idle.waitFor();
  const before = await table();
  await page.reload();
  await page.locator("[data-do=resume]").click();
  await stall.waitFor();
  assert.deepEqual(await table(), before);
  await page.locator("[data-do=leave]").click();
  for (let hands = 0; !(await end.count()); hands++) {
    assert(hands < 5, "Single cards beat a tide");
    await cards.last().click();
    await page.locator("[data-do=play]:enabled").click();
    await counted();
  }
  // The crab plays on until it is done, and only then somebody has won.
  await end.locator("[role=status]", { hasText: /You win|wins/ }).waitFor({ timeout: 30000 });
  await fits();
  await page.locator("[data-do=again]").click();
  await cards.nth(7).waitFor();
}

async function riptide(page, fits) {
  const over = page.locator(".finale");
  const idle = page.locator(".riptide[aria-busy=false]");
  const main = page.locator(".riptide .end");
  const lands = page.locator(".riptide .rt-field").last().locator(".rt-sum");
  const ready = () => idle.waitFor({ timeout: 30000 });
  await page.locator(".riptide .lounge").waitFor();
  await fits();
  await page.locator("[name=mine]").nth(3).check({ force: true });
  await page.locator("[name=theirs]").nth(1).check({ force: true });
  await page.locator("[name=level]").first().check({ force: true });
  await page.locator(".duel-setup [type=submit]").click();
  await page.locator("[data-do=keep]").waitFor();
  await fits();
  await page.locator("[data-do=keep]").click();
  await ready();

  // One land a turn, laid by a click and then by dragging it onto the table.
  const land = page.locator(".grip-card.can:has(.rt-land)");
  for (const way of ["click", "drag"]) {
    for (let i = 0; !(await land.count()); i++) {
      assert(i < 12 && !(await over.count()), "Never drew a land to play");
      await main.click();
      await ready();
    }
    const before = await lands.textContent();
    if (way === "click") await land.last().click();
    else {
      const at = await lift(page, land.last());
      await page.mouse.move(at.x, at.y - 200, { steps: 4 });
      await page.mouse.up();
    }
    await page.waitForFunction(
      (was) => [...document.querySelectorAll(".rt-sum")].at(-1).textContent !== was,
      before,
    );
    await ready();
  }

  // A reload brings back the same table.
  const table = () => page.locator(".riptide .mat").innerText();
  const before = await table();
  await page.reload();
  await page.locator("[data-do=resume]").click();
  await ready();
  assert.equal(await table(), before);

  // The best moves for a while: spells, attacks, blocks and answers.
  await page.locator("#stage [data-early]").check();
  const best = page.locator("#stage .winner");
  for (let moves = 0; moves < 30 && !(await over.count()); moves++) {
    await best.locator("> [aria-expanded=false]").click();
    await best.locator("[data-act=play]").click();
    await ready();
  }
  await fits();
  const listed = await page.locator("#stage .timeline").innerText();
  for (const word of [/Attack with/, / on /, /Lay /]) assert.match(listed, word);

  // Then let the crab have it.
  await page.locator("#stage [data-early]").uncheck();
  const discard = page.locator(".grip-card.can");
  for (let moves = 0; !(await over.count()); moves++) {
    assert(moves < 150, "The match never ends");
    await main.or(discard).or(over).first().waitFor();
    if (await main.isEnabled()) await main.click();
    else if (!(await over.count())) await discard.first().click();
    await ready();
  }
  await over.locator("[data-do=again]").click();
  await page.locator("[data-do=keep]").waitFor();
}

// Dive through the first rooms with the moves the analysis likes, then stop fighting.
async function deepDive(page, fits) {
  const scene = page.locator(".dive[aria-busy=false] .scene");
  const mode = async () => {
    await scene.waitFor({ timeout: 30000 });
    return scene.getAttribute("data-mode");
  };
  const best = page.locator("#stage .winner");
  const cards = page.locator(".dd-near [data-hand]");
  await page.locator(".dive .lounge").waitFor();
  await fits();
  await page.locator("[name=level]").first().check({ force: true });
  await page.locator(".duel-setup [type=submit]").click();
  assert.equal(await mode(), "map");
  await fits();
  await page.locator(".dd-room.open").first().click();
  await cards.nth(4).waitFor();
  assert.equal(await mode(), "fight");
  await fits();

  // The first attack is dragged onto a creature, and shows what it will do on the way.
  const health = () => page.locator(".dd-foes").innerText();
  const at = await lift(page, page.locator(".dd-near [data-hand]:has(.crew-dd-attack)").first());
  const target = await page.locator(".dd-target").first().boundingBox();
  await page.mouse.move(target.x + target.width / 2, target.y + target.height / 2, { steps: 4 });
  assert(at && (await page.locator(".dd-foe .dd-bar", { hasText: "→" }).count()), "No forecast");
  const was = await health();
  await page.mouse.up();
  await scene.waitFor({ timeout: 30000 });
  assert.notEqual(await health(), was);

  // The draw pile opens in the table's place, and Escape closes it.
  await page.locator('[data-heap="draw"]').click();
  await page.locator(".dd-look .dcard").first().waitFor();
  await fits();
  await page.keyboard.press("Escape");
  await page.locator(".dd-look").waitFor({ state: "hidden" });

  await page.locator("#stage [data-early]").check();
  const seen = new Set();
  const room = page.locator(".dd-where small");
  for (let moves = 0; !/ [5-9] /.test(await room.innerText()); moves++) {
    assert(moves < 160, "The best moves lead nowhere");
    const now = await mode();
    assert.notEqual(now, "over", "The best moves drowned in the first rooms");
    if (!seen.has(now)) await fits();
    seen.add(now);
    await best.locator("> [aria-expanded=false]").click();
    await best.locator("[data-act=play]").click();
  }
  for (const kind of ["map", "fight", "loot"]) assert(seen.has(kind), `Never saw the ${kind}`);

  // A reload brings back the same room and the same deck.
  await scene.waitFor({ timeout: 30000 });
  const table = async () => [
    await page.locator(".dd-top").innerText(),
    await page.locator(".dd-you").innerText(),
  ];
  const before = await table();
  await page.reload();
  await page.locator("[data-do=resume]").click();
  await scene.waitFor({ timeout: 30000 });
  assert.deepEqual(await table(), before);

  // Then walk on, take whatever comes first and never play a card again.
  await page.locator("#stage [data-early]").uncheck();
  for (let moves = 0; (await mode()) !== "over"; moves++) {
    assert(moves < 250, "Nobody drowns down here");
    if ((await mode()) === "fight") await page.locator(".dive .end").click();
    else await page.locator(".dd-room.open, .dd-board [data-act]:enabled").last().click();
  }
  await fits();
  await page.locator(".dd-board .primary").first().click();
  await page.locator(".dd-room.open").first().waitFor();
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
  const fits = async (at = page) => {
    const wide = await at.evaluate(() => {
      if (document.documentElement.scrollWidth <= innerWidth) return [];
      const past = (el) => el.getBoundingClientRect().right > innerWidth + 1;
      const found = [...document.querySelectorAll("body *")].filter(past);
      return ["Page", ...found.map((el) => el.outerHTML.slice(0, 90))];
    });
    assert.deepEqual(wide, [], "Page is too wide");
    // Every crab on the page needs its own ids, or its eyelids lose their shape.
    const ids = await at.locator("[id]").evaluateAll((all) => all.map(({ id }) => id));
    assert.deepEqual(
      ids.filter((id, i) => ids.indexOf(id) !== i),
      [],
      "An id is used twice",
    );
  };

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

  // Poke it a few times. It never answers the same way twice.
  const answers = [];
  for (let i = 0; i < 6; i++) {
    await table.locator("#stage .poke").click();
    answers.push(await table.locator("#stage .bubble").textContent());
    await table.clock.fastForward(2500);
  }
  assert.equal(new Set(answers).size, answers.length, answers.join(" / "));

  // Leaving takes the crab along, and every small table seats its own.
  for (const game of ["draw", "blackjack", "cribbage", "maumau"]) {
    await table.locator(`#tabs [href='#${game}']`).click();
    await table.locator(".rig svg:visible").waitFor();
  }
  await table.locator("#sound [data-sound=effects]").click();
  await table.locator("#sound [data-sound=effects][aria-pressed=false]").waitFor();
  await table.close();

  // High Tide on a phone, with the same luck every time.
  const beach = await context.newPage();
  beach.on("pageerror", (e) => failures.push(e.message));
  await beach.setViewportSize({ width: 390, height: 844 });
  await beach.addInitScript(() => {
    Math.random = () => 0.25;
  });
  await beach.goto(`${base}#tide`);
  await highTide(beach, () => fits(beach));

  // Riptide has many small steps, so the clock runs faster.
  await beach.emulateMedia({ reducedMotion: "reduce" });
  await beach.addInitScript(() => {
    const later = window.setTimeout;
    window.setTimeout = (f, ms, ...rest) => later(f, ms / 6, ...rest);
  });
  await beach.goto("about:blank");
  await beach.goto(`${base}#riptide`);
  await riptide(beach, () => fits(beach));
  await beach.goto("about:blank");
  await beach.goto(`${base}#dive`);
  await deepDive(beach, () => fits(beach));
  await beach.close();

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
  await panel.locator(".which").waitFor();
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

  await hearthstone(page, fits);
  await page.locator("[data-do=setup]").click();
  await page.locator(".source a").click();
  await fits();

  // Chrome asks for the tab icon again after a link within the page.
  await page.waitForTimeout(1000);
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
  await page.locator("#stage .rig svg").waitFor();
  await page.goto(`${offline}#tide`);
  await page.locator(".duel-setup [type=submit]").click();
  await page.locator(".ht-hand .card").nth(7).waitFor();
  await page.goto(`${offline}#riptide`);
  await page.locator(".duel-setup [type=submit]").click();
  await page.locator("[data-do=keep]").click();
  await page.locator(".grip-card").nth(6).waitFor();
  await page.goto(`${offline}#dive`);
  await page.locator(".duel-setup [type=submit]").click();
  await page.locator(".dd-room.open").first().waitFor();
  await page.goto(`${offline}#draw`);
  await page.locator("#take").click();
  await page.locator(".verdict").waitFor();
  await page.locator("#tabs [href='#duel']").click();
  await page.locator(".duel-setup [type=submit]").click();
  await page.locator("[data-do=keep]").click();
  await page.locator(".duel[aria-busy=false] .end:enabled").waitFor();

  // The browser keeps the cards and decks between visits until told to forget.
  await page.locator('#tabs [href="#hearthstone"]').click();
  await hearthstone(page, fits);
  await page.reload();
  await page.locator(".deck", { hasText: "Pond" }).first().waitFor();
  await page.locator("[data-forget]").click();
  await page.locator(".bring").waitFor();
  await page.goto(`${offline}#simulator`);
  await page.locator("#file").setInputFiles(file);
  await board.locator(".arena").waitFor();
  await page.reload();
  await board.locator(".arena").waitFor();
  await page.locator("#decks").click();
  await page.locator("#forget").click();
  await page.locator("#file-step").waitFor();
  assert.deepEqual(failures, []);
  console.log("Browser checks passed for every table and the offline bundle.");
} finally {
  await browser.close();
}
