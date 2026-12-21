// Optional browser test. Run with Playwright and Chrome from the project root.
const { chromium } = require("playwright");
const assert = require("node:assert/strict");
const { pathToFileURL } = require("node:url"),
  { resolve } = require("node:path");
(async () => {
  const browser = await chromium.launch({ channel: "chrome", headless: true });
  try {
    const url = process.argv.includes("--live")
      ? "https://stackpaca.pages.dev/"
      : pathToFileURL(resolve("docs/index.html")).href;
    const page = await browser.newPage({
      viewport: { width: 1400, height: 960 },
      offline: !process.argv.includes("--live"),
    });
    page.setDefaultTimeout(5000);
    const errors = [];
    page.on("pageerror", (e) => errors.push(e.message));
    await page.goto(url, { waitUntil: "load", timeout: 20000 });
    await page.waitForSelector("#cards .project");
    await page.evaluate(() => document.fonts.ready);
    assert.equal(await page.locator("#cards .project").count(), 12);
    assert.ok(
      await page.evaluate(
        () => document.fonts.check("700 28px Space") && document.fonts.check("400 15px DM"),
      ),
    );
    assert.equal(await page.locator("#cards canvas").count(), 12);
    await page.click("#start");
    await page.waitForSelector("#handoff[open]");
    assert.match(await page.inputValue("#instructions"), /INSTALL.md/);
    await page.keyboard.press("Escape");
    await page.click('[data-group="Agents"]');
    assert.equal(await page.locator("#cards .project").count(), 3);
    await page.fill("#find", "Neon");
    assert.equal(await page.locator("#cards .project").count(), 3);
    await page.fill("#find", "no-service-like-this");
    await page.click("#clear");
    assert.equal(await page.locator("#cards .project").count(), 12);
    await page.click("#browse");
    await page.waitForSelector("#mixer[open]");
    assert.match(await page.innerText("#idea"), /contradictions/);
    await page.selectOption("#first", "memory");
    assert.notEqual(await page.inputValue("#first"), await page.inputValue("#second"));
    await page.click("#roll");
    await page.selectOption("#first", "atlas");
    await page.selectOption("#second", "research");
    await page.click("#pairLink");
    await page.waitForSelector('[data-key="service/tavily"]');
    await page.waitForSelector('[data-key="service/maptiler"]');
    assert.match(await page.innerText("#description"), /venues/);
    await page.click("#load a:last-child");
    await page.waitForSelector("#delta.over");
    await page.click("#showPrompt");
    assert.match(await page.inputValue("#instructions"), /load was blocked/);
    await page.click("#switchPrompt");
    assert.match(await page.inputValue("#instructions"), /INSTALL.md/);
    await page.click("#dismiss");
    await page.click("#back");
    await page.click('[href="#example/monitor"].project');
    await page.waitForSelector('[data-key="service/cloudflare-browser-run"]');
    await page.click("#load a:nth-of-type(2)");
    await page.waitForSelector('.changed[data-key="service/browserless"]');
    assert.match(await page.innerText("#delta"), /Browserless/);
    await page.click("#mapLink");
    await page.waitForSelector('[data-key="service/supabase"]');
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
      const allPlans = [...Object.keys(ownerOf), ...Object.keys(mixIdeas)];
      if (allPlans.length !== Object.keys(d.examples).length || allPlans.some((k) => !d.examples[k]))
        throw Error("missing example");
      for (const a of Object.keys(blueprints))
        for (const b of Object.keys(blueprints)) {
          if (a >= b) continue;
          const id = a + "+" + b;
          const expected = new Set([
            ...Object.keys(d.examples[a][0].pick),
            ...Object.keys(d.examples[b][0].pick),
          ]);
          if (
            !mixIdeas[id] ||
            d.examples[id].some(
              (p) =>
                Object.keys(p.pick).length !== expected.size ||
                Object.keys(p.pick).some((k) => !expected.has(k)),
            )
          )
            throw Error("bad project pair " + id);
        }
      for (const key of Object.keys(d.examples))
        for (const load of [1, 2, 3]) {
          const v = exampleView(key, load);
          check(v, key);
          const plan = d.examples[key][load - 1];
          if (!v.prompt.includes(JSON.stringify({ goal: plan.goal, no_card: true, load })))
            throw Error("inaccurate agent prompt " + key);
          if (
            v.blocked !== v.prompt.includes("load was blocked") ||
            v.blocked !== v.columns[2][1].some((q) => q.ratio > 1)
          )
            throw Error("incorrect status " + key);
          if (v.mixed && !v.description.includes(mixIdeas[key])) throw Error("missing pairing");
          if (v.columns[1][1].some((item) => !services[item.key.slice(8)].free))
            throw Error("missing recurring offer");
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
    await page.click("#load a:first-of-type");
    await page.click('#examples a[href="#example/neon"]');
    await page.waitForSelector('[data-key="service/neon"]');
    assert.match(await text("summary"), /6 combinations/);
    await page.goto(url + "#example/reports");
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
      await page.goto(url + "#blueprints");
      await page.waitForSelector(".project");
      assert.ok(
        await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth),
        "homepage " + width,
      );
      await page.click("#browse");
      assert.ok(
        await page.evaluate(
          () => document.querySelector("#mixer").scrollWidth <= document.querySelector("#mixer").clientWidth,
        ),
        "mixer " + width,
      );
      await page.click("#pairDismiss");
      for (const hash of [
        "#example/atlas+research",
        "#example/sandbox-tigris/2",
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
    await page.waitForSelector("#notice");
    await page.click("#showPrompt");
    await page.click("#take");
    await page.waitForFunction(() => document.querySelector("#take").textContent === "Copied");
    await page.click("#dismiss");
    assert.match(await page.evaluate(() => window.copied), /Supabase/);
    await page.evaluate(() => Object.defineProperty(navigator, "clipboard", { value: null }));
    await page.click("#copy");
    await page.waitForSelector("#promptFallback textarea");
    assert.match(await page.inputValue("#prompt"), /Supabase/);
    await page.click("#rules summary");
    assert.ok(await page.isVisible("#rules ol"));
    await page.click("#homeLink");
    await page.click("#shuffle");
    await page.waitForSelector("#examples");
    assert.equal(await page.evaluate(() => Boolean(view.owner)), true);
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
