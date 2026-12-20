// Optional browser test. Run with Playwright and Chrome from the project root.
const { chromium } = require("playwright");
const assert = require("node:assert/strict");
const { pathToFileURL } = require("node:url"),
  { resolve } = require("node:path");
(async () => {
  const browser = await chromium.launch({ channel: "chrome", headless: true });
  try {
    const url = process.argv.includes("--live")
      ? "https://aphoristicartist.github.io/stackpaca/"
      : pathToFileURL(resolve("docs/index.html")).href;
    const page = await browser.newPage({
      viewport: { width: 1400, height: 960 },
      offline: !process.argv.includes("--live"),
    });
    page.setDefaultTimeout(5000);
    const errors = [];
    page.on("pageerror", (e) => errors.push(e.message));
    await page.goto(url, { waitUntil: "load", timeout: 20000 });
    await page.waitForSelector(".node");
    const text = (id) => page.locator("#" + id).innerText();
    const report = await page.evaluate(() => {
      const d = window.STACKPACA;
      const records = {
        role: d.roles,
        service: d.services,
        quota: d.pools,
        category: d.tags,
        design: d.designs,
        account: accounts,
      };
      let pages = 0,
        connections = 0;
      const check = (v, where) => {
        const points = new Set(v.columns.flatMap(([, items]) => items.map((item) => item.key)));
        if (!v.title || !v.description || !v.prompt || v.prompt.includes("undefined"))
          throw Error(where + " invalid content");
        for (const point of points) {
          const slash = point.indexOf("/"),
            type = point.slice(0, slash),
            id = point.slice(slash + 1);
          if (!Object.hasOwn(records[type], id)) throw Error(where + " invalid " + point);
        }
        for (const [from, to] of v.lines)
          if (!points.has(from) || !points.has(to)) throw Error(where + " missing node");
        if (v.columns.length && points.size !== new Set(v.lines.flat()).size) throw Error(where + " orphan");
        connections += v.lines.length;
        pages++;
      };
      for (const [kind, vals] of Object.entries(records))
        for (const id of Object.keys(vals)) {
          for (let index = 0; ; index++) {
            const v = kind === "service" ? serviceView(id, index) : relatedView(kind, id, index);
            check(v, kind + "/" + id);
            if (index + 1 >= (v.pages || 1)) break;
          }
        }
      for (const key of Object.keys(d.examples))
        for (const load of [1, 2, 3]) {
          const v = exampleView(key, load);
          check(v, key);
          if (v.columns[2][1].some((item) => !Number.isFinite(item.ratio))) throw Error("usage missing");
        }
      return { pages, connections };
    });
    console.log(report);
    const coverage = await page.evaluate(() => ({
      total: Object.keys(window.STACKPACA.services).length,
      free: Object.values(window.STACKPACA.services).filter((s) => s.free).length,
    }));
    assert.equal(await text("count"), coverage.total + " of " + coverage.total + " services");
    assert.match(await text("summary"), /18 combinations/);
    assert.equal(await page.locator("#wires path").count(), 6);
    await page.click("#load a:last-child");
    await page.waitForSelector(".node.exceeded");
    assert.match(await text("explain"), /Setup stops/);
    assert.match(await text("network"), /6 of 5/);
    await page.click("#examples a:nth-child(2)");
    await page.waitForSelector('[data-key="service/neon"]');
    assert.match(await text("summary"), /6 combinations/);
    await page.click("#examples a:nth-child(3)");
    await page.waitForSelector('[data-key="service/resend"]');
    await page.click("#free");
    assert.equal(await text("count"), coverage.free + " of " + coverage.total + " services");
    await page.click("#card");
    const c = await text("count");
    assert.ok(parseInt(c) > 0 && parseInt(c) < coverage.free);
    await page.click("#reset");
    await page.fill("#query", "cloudflare-workflows");
    await page.click("#results a:first-child");
    await page.click('a[href="#quota/cloudflare.worker_requests_day"]');
    await page.waitForSelector('.node.selected[data-key="quota/cloudflare.worker_requests_day"]');
    assert.equal(await page.locator("#graph .service").count(), 2);
    await page.fill("#query", "115-cloud");
    await page.click("#results a:first-child");
    await page.waitForSelector("text=Stackpaca has no quota model");
    await page.selectOption("#type", "category");
    await page.fill("#query", "database");
    await page.click("#results a:first-child");
    await page.click("#hint button:last-child");
    assert.match(await text("hint"), /2 \/ /);
    await page.selectOption("#type", "design");
    await page.fill("#query", "member-portal");
    await page.click("#results a:first-child");
    await page.waitForSelector('[data-key="design/member-portal"]');
    assert.match(await text("network"), /Supabase/);
    for (const width of [320, 390, 640, 885, 1100, 1470]) {
      await page.setViewportSize({ width, height: 860 });
      for (const hash of [
        "#example/gallery/3",
        "#example/reports",
        "#service/supabase",
        "#quota/neon.transfer_gb_month",
        "#design/file-portal/edge/neon/tigris",
        "#category/billing",
      ]) {
        await page.goto(url + hash, { waitUntil: "load", timeout: 15000 });
        const expected = hash.slice(1);
        if (expected === "category/billing")
          await page.waitForSelector("#network[hidden]", { state: "attached" });
        else if (expected.startsWith("example/"))
          await page.waitForFunction((k) => view.key === k, expected.split("/")[1]);
        else await page.waitForSelector('[data-key="' + expected + '"].selected');
        assert.ok(
          await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth),
          width + hash,
        );
      }
    }
    await page.setViewportSize({ width: 375, height: 810 });
    await page.click("#open");
    await page.selectOption("#type", "service");
    await page.fill("#query", "supabase");
    await page.click("#results a:first-child");
    await page.waitForSelector('[data-key="service/supabase"]');
    assert.ok(!(await page.isVisible("#library")));
    await page.evaluate(() =>
      Object.defineProperty(navigator, "clipboard", {
        configurable: true,
        value: { writeText: async (s) => (window.copied = s) },
      }),
    );
    await page.click("#copy");
    await page.waitForFunction(() => document.querySelector("#copy").textContent === "Prompt copied");
    assert.match(await page.evaluate(() => window.copied), /Supabase/);
    await page.evaluate(() => Object.defineProperty(navigator, "clipboard", { value: null }));
    await page.click("#copy");
    await page.waitForSelector("#promptFallback textarea");
    assert.match(await page.inputValue("#prompt"), /Supabase/);
    await page.click("#rules summary");
    assert.ok(await page.isVisible("#rules ol"));
    assert.deepEqual(errors, []);
    console.log(
      "Browser navigation, data integrity, search, controls, prompts and six viewport widths passed",
      url,
    );
  } finally {
    await browser.close();
  }
})().catch((e) => {
  console.error(e);
  process.exit(1);
});
