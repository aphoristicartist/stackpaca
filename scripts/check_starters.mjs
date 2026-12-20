// Run the generated Workers locally. No Wrangler, cloud credentials or network.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { pathToFileURL } from "node:url";

const cli = resolve(process.argv[2] ?? "target/debug/stackpaca");
const home = mkdtempSync(join(tmpdir(), "stackpaca-starters-"));
const env = { HOME: home, PATH: home, STACKPACA_CONFIG: join(home, "config.toml") };
const run = (...args) => JSON.parse(execFileSync(cli, [...args, "--json"], { cwd: home, env }));
function starter(kind) {
  const { created, preview_argv: [command, ...args] } = run("new", kind, kind);
  assert.equal(command, "stackpaca");
  const result = run(...args, "--local");
  assert.equal(result.status, "local");
  assert.equal(result.config.workers_dev, kind !== "pipeline");
  assert.equal(result.config.preview_urls, false);
  if (kind === "pipeline") assert.deepEqual(result.config.triggers.crons, ["0 * * * *"]);
  return pathToFileURL(join(home, created));
}

try {
  assert.match(readFileSync(starter("web"), "utf8"), /<h1>It works\.<\/h1>/);
  const { default: api } = await import(starter("api"));
  const health = await api.fetch(new Request("https://example.test/health"));
  assert.equal(health.status, 200);
  assert.deepEqual(await health.json(), { ok: true });
  assert.equal((await api.fetch(new Request("https://example.test/missing"))).status, 404);

  const { default: job } = await import(starter("pipeline"));
  await job.scheduled({ scheduledTime: 0 }, {});
  const db = new DatabaseSync(":memory:");
  try {
    // Match D1's prepare().bind().run() interface, executing the actual SQL.
    const DB = {
      prepare(sql) {
        const stmt = db.prepare(sql);
        const bind = (...values) => ({ run: () => stmt.run(...values) });
        return { bind, ...bind() };
      },
    };
    for (const scheduledTime of [0, 3599999, 3600000]) {
      await job.scheduled({ scheduledTime }, { DB });
    }
    const rows = db.prepare("SELECT hour, total FROM hourly ORDER BY hour").all();
    assert.deepEqual(rows.map(r => [r.hour, r.total]), [[0, 16], [1, 16]]);
  } finally {
    db.close();
  }
  console.log("Web, API and pipeline starters passed, including hourly retries.");
} finally {
  rmSync(home, { recursive: true, force: true });
}
