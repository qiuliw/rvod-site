const assert = require("node:assert/strict");
const { chromium } = require("playwright");

const target = new URL(process.argv[2] ?? "http://127.0.0.1:18291/");
assert.match(target.protocol, /^https?:$/);

async function check(browser, width, height) {
  const page = await browser.newPage({
    viewport: { width, height },
    isMobile: width < 500,
    hasTouch: width < 500,
    locale: "zh-CN",
    colorScheme: "light",
  });
  page.setDefaultTimeout(6000);
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  try {
    const response = await page.goto(target.href, { waitUntil: "load" });
    assert(response.ok(), "HTTP " + response.status());
    await page.evaluate(() => document.fonts.ready);
    assert(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth + 1),
      "The page scrolls horizontally at " + width);

    const menu = page.locator("#menu");
    if (width < 500) {
      await menu.click();
      await page.locator("#nav a").first().waitFor();
      assert.equal(await menu.getAttribute("aria-expanded"), "true");
      await menu.click();
      assert.equal(await menu.getAttribute("aria-expanded"), "false");
    }
    async function clickHeader(id) {
      const button = page.locator("#" + id);
      if (width < 500 && !await button.isVisible()) await menu.click();
      await button.click();
    }
    const html = page.locator("html");
    const initial = await html.getAttribute("data-theme");
    await clickHeader("theme");
    const changed = await html.getAttribute("data-theme");
    assert.notEqual(changed, initial);
    assert(["light", "dark"].includes(changed));
    await clickHeader("theme");
    if (initial) assert.equal(await html.getAttribute("data-theme"), initial);

    const diagram = page.locator("figure.peer-explorer");
    const toggle = diagram.locator(".peer-explorer-controls button");
    const before = await diagram.getAttribute("data-playing");
    assert(["true", "false"].includes(before));
    await toggle.click();
    assert.equal(await diagram.getAttribute("data-playing"), String(before !== "true"));
    await toggle.click();
    assert.equal(await diagram.getAttribute("data-playing"), before);

    await clickHeader("search");
    const dialog = page.locator("dialog[open]");
    await dialog.locator("input").fill("直播");
    const result = dialog.locator("#results").locator("a, button, [role=option]").filter({ hasText: "直播" }).first();
    await result.waitFor();
    const href = await result.getAttribute("href");
    if (href) assert.equal(new URL(href, page.url()).origin, new URL(page.url()).origin);
    await result.click();
    await dialog.waitFor({ state: "hidden" });
    if (href?.startsWith("#")) {
      await page.waitForURL(url => url.hash === href);
      await page.locator(href).waitFor({ state: "attached" });
    }

    const demo = page.locator("#demo #piece-demo");
    const play = demo.locator(".piece-play");
    const seek = demo.locator("input[type=range]");
    const meter = demo.locator(".piece-total");
    const originalCache = await meter.textContent();
    await play.click();
    await page.waitForFunction(() => document.querySelector("#piece-demo input").valueAsNumber > 0);
    await play.click();
    assert.equal((await play.textContent()).trim(), "播放");
    await seek.evaluate(el => el.scrollIntoView({ block: "center", behavior: "instant" }));
    const box = await seek.boundingBox();
    const y = box.y + box.height / 2;
    await page.mouse.move(box.x + 4, y);
    await page.mouse.down();
    await page.mouse.move(box.x + box.width * .65, y, { steps: 8 });
    await page.mouse.up();
    assert(Number(await seek.inputValue()) > 50, "Drag failed to seek the demo");
    await demo.locator(".piece-status").filter({ hasText: "本机缓存" }).waitFor();
    assert.notEqual(await meter.textContent(), originalCache);
    await demo.locator(".piece-reset").click();
    assert.equal(await meter.textContent(), originalCache);
    assert.equal(await seek.inputValue(), "0");

    const tabs = page.locator("#api .examples button[data-example]");
    assert(await tabs.count() >= 2, "Missing API example buttons");
    for (const tab of await tabs.all()) {
      await tab.click();
      const id = await tab.getAttribute("data-example");
      assert.equal(await tab.getAttribute("aria-pressed"), "true");
      const panel = page.locator("#api .sample pre:visible");
      assert.equal(await panel.count(), 1);
      assert.equal(await panel.getAttribute("id"), id);
      assert((await panel.textContent()).trim().length > 0);
    }

    const detail = page.locator("#faq details").first();
    const open = await detail.evaluate(el => el.open);
    await detail.locator("summary").click();
    assert.equal(await detail.evaluate(el => el.open), !open);
    assert.deepEqual(errors, []);
    console.log(width + "×" + height + " PASS — navigation, theme, diagram, search, playback, seek, reset, API examples, FAQ");
  } finally {
    if (errors.length) console.error("pageerror", errors);
    await page.close();
  }
}

(async () => {
  const browser = await chromium.launch({ channel: process.env.PW_CHANNEL });
  try {
    for (const [width, height] of [[1440, 900], [390, 844]]) await check(browser, width, height);
  } finally {
    await browser.close();
  }
})().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
