import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { DatabaseSync } from "node:sqlite";
import test from "node:test";
import { DailyVisits, handle } from "./pulse.mjs";

const origin = "https://jthmz.github.io";
const base = "https://pulse.invalid";
const token = n => n.toString(16).padStart(32, "0");
const payload = { surface: "site", token: token(42) };
const midnight = Date.UTC(2026, 0, 2);

// Replace Cloudflare's transport and clock, but exercise the production SQL.
function fixture(t) {
  let now = midnight - 600_000;
  t.mock.method(Date, "now", () => now);
  const db = new DatabaseSync(":memory:");
  t.after(() => db.close());
  const operations = [], alarms = [], buckets = [];
  const storage = {
    sql: { exec: (sql, ...args) => db.prepare(sql).all(...args) },
    async setAlarm(time) { alarms.push(time); }
  };
  let object = new DailyVisits(storage);
  const env = {
    TRAFFIC: { async limit({ key }) { buckets.push(key); return { success: true }; } },
    PULSE: { getByName(name) {
      assert.equal(name, "community-v1");
      return { async receive(op) { operations.push(op); return object.receive(op); } };
    } }
  };
  const request = (path, init) => handle(new Request(base + path, init), env);
  const post = (body, path = "/check-in", extra) => request(path, {
    method: "POST", body: JSON.stringify(body),
    headers: { origin, "content-type": "application/json", ...extra }
  });
  return {
    request, post, env, storage, operations, alarms, buckets,
    summary: async () => (await request("/summary")).json(),
    rows: () => storage.sql.exec("SELECT * FROM visits"),
    set: value => { now = value; },
    restart: () => { object = new DailyVisits(storage); },
    expire: () => object.expire(),
    receive: op => object.receive(op)
  };
}

test("public summary, strict writes, no credentials, distinct rate buckets", async t => {
  const s = fixture(t);
  const res = await s.request("/summary");
  assert.equal(res.headers.get("access-control-allow-origin"), "*");
  assert.equal(res.headers.get("cache-control"), "no-store");
  assert.deepEqual(await res.json(), {
    schema: 1, asOf: Date.now(), active: 0, windowSeconds: 300,
    dailyBySurface: { site: 0, guides: 0, launcher: 0 }, regionBands: {}
  });
  const options = headers => s.request("/check-in", {
    method: "OPTIONS", headers: { origin, "access-control-request-method": "POST", ...headers }
  });
  const preflight = await options({ "access-control-request-headers": "Content-Type" });
  assert.equal(preflight.status, 204);
  assert.equal(preflight.headers.get("access-control-allow-origin"), origin);
  assert.equal(preflight.headers.has("access-control-allow-credentials"), false);
  assert.equal((await options({ "access-control-request-headers": "x-location" })).status, 403);
  for (const host of ["", "null", origin + ".example", "https://vice-visor.lovable.app"]) {
    const denied = await s.post(payload, "/check-in", { origin: host });
    assert.equal(denied.status, 403);
    assert.equal(denied.headers.has("access-control-allow-origin"), false);
    assert.equal((await s.post(payload, "/forget", { origin: host })).status, 403);
  }
  assert.equal((await s.request("/summary?x=1")).status, 400);
  assert.equal((await s.request("/check-in", { headers: { origin } })).status, 405);
  assert.equal((await s.request("/private")).status, 404);
  assert.equal((await s.post(payload)).status, 204);
  assert.equal((await s.post(payload, "/forget")).status, 204);
  assert.deepEqual(s.buckets, ["/summary", "/check-in", "/forget"]);
});

test("malformed, extra, oversized and unexpected fields never reach the counter", async t => {
  const s = fixture(t);
  for (const body of [null, [], {}, 1, { ...payload, token: "A".repeat(32) },
    { ...payload, token: "a".repeat(33) }, { ...payload, token: ["a".repeat(32)] },
    { ...payload, surface: "__proto__" }, { ...payload, region: "US" },
    { ...payload, region: false }, { ...payload, ip: "example" }, { ...payload, time: 0 }]) {
    assert.equal((await s.post(body)).status, 400);
  }
  assert.equal((await s.post(payload, "/check-in", { "content-type": "text/plain" })).status, 415);
  assert.equal((await s.post(payload, "/forget", { "content-length": "257" })).status, 413);
  assert.equal((await s.post({ ...payload, token: "b".repeat(260) })).status, 413);
  assert.equal((await s.request("/check-in", { method: "POST", body: "{",
    headers: { origin, "content-type": "application/json; charset=UTF-8" } })).status, 400);
  assert.equal(s.operations.length, 0);
});

test("one daily ID across tabs and entry points, no personal headers or raw token in RPC/SQL", async t => {
  const s = fixture(t);
  const privateHeaders = { "cf-connecting-ip": "192.0.2.1", "cf-ipcountry": "US",
    "user-agent": "ExampleBrowser", cookie: "secret=value" };
  for (const surface of ["guides", "site", "site", "launcher"]) {
    assert.equal((await s.post({ ...payload, surface }, "/check-in", privateHeaders)).status, 204);
  }
  assert.equal(s.rows().length, 1);
  assert.equal(s.rows()[0].region, null);
  assert.match(s.rows()[0].id, /^[a-f0-9]{64}$/);
  const wire = JSON.stringify([s.operations, s.rows(), s.buckets]);
  for (const value of [payload.token, ...Object.values(privateHeaders)]) assert.ok(!wire.includes(value));
  s.restart();
  const result = await s.summary();
  assert.equal(result.active, 1);
  assert.deepEqual(result.dailyBySurface, { site: 1, guides: 1, launcher: 1 });
  assert.equal(JSON.stringify(result).includes(s.rows()[0].id), false);
  for (let i = 0; i < 2; ++i) assert.equal((await s.post(payload, "/forget")).status, 204);
  s.restart();
  assert.equal(s.rows().length, 0);
  assert.deepEqual((await s.summary()).dailyBySurface, { site: 0, guides: 0, launcher: 0 });
});

test("only active opt-ins contribute to bands, with explicit and implicit withdrawal", async t => {
  const s = fixture(t);
  const bounds = new Map([[4, undefined], [5, "5–9"], [9, "5–9"], [10, "10–24"],
    [24, "10–24"], [25, "25–49"], [49, "25–49"], [50, "50–99"], [99, "50–99"], [100, "100+"]]);
  for (let n = 1; n <= 100; n++) {
    assert.equal((await s.post({ ...payload, token: token(n), region: "Europe" })).status, 204);
    if (bounds.has(n)) assert.equal((await s.summary()).regionBands.Europe, bounds.get(n));
  }
  await s.post({ ...payload, region: null });
  assert.deepEqual((await s.summary()).regionBands, { Europe: "50–99" });
  await s.post({ ...payload, region: "Europe" });
  await s.post(payload);
  assert.deepEqual((await s.summary()).regionBands, { Europe: "50–99" });
  s.set(Date.now() + 299_999);
  assert.equal((await s.summary()).active, 100);
  s.set(Date.now() + 1);
  const aged = await s.summary();
  assert.equal(aged.active, 0);
  assert.equal(aged.dailyBySurface.site, 100);
  assert.deepEqual(aged.regionBands, {});
});

test("an alarm expires idle rows, a late alarm preserves today's data and IDs change daily", async t => {
  const s = fixture(t);
  await s.post(payload);
  const old = s.operations[0];
  assert.deepEqual(s.alarms, [midnight]);
  s.set(midnight);
  assert.equal((await s.summary()).active, 0);
  assert.equal(await s.receive(old), 409);
  await s.post(payload);
  assert.notEqual(s.rows()[0].id, old.id);
  await s.expire();
  assert.equal(s.rows().length, 1);
  s.set(midnight + 86_400_000);
  s.restart();
  await s.expire();
  assert.equal(s.rows().length, 0);
});

test("bounded table admits refreshes and forget at capacity, service failures stay unavailable", async t => {
  const s = fixture(t);
  const check = id => s.receive({ route: "/check-in", day: midnight - 86_400_000,
    id: id.toString(16).padStart(64, "0"), region: null, bit: 1 });
  for (let i = 0; i < 2048; ++i) assert.equal(await check(i), 204);
  assert.equal(await check(2048), 429);
  assert.equal(await check(0), 204);
  assert.equal(await s.receive({ route: "/forget", day: midnight - 86_400_000, id: "0".repeat(64) }), 204);
  assert.equal(await check(2048), 204);
  s.env.TRAFFIC.limit = async () => ({ success: false });
  assert.equal((await s.request("/summary")).status, 429);
  s.env.TRAFFIC.limit = async () => { throw Error("private detail"); };
  const failed = await s.request("/summary");
  assert.equal(failed.status, 503);
  assert.equal(await failed.text(), "");
});

test("deployment config uses one SQLite object, no observability or preview URLs", () => {
  const config = JSON.parse(readFileSync(new URL("./wrangler.jsonc", import.meta.url), "utf8"));
  assert.deepEqual(config.exports, { Pulse: { storage: "sqlite" } });
  assert.deepEqual(config.durable_objects.bindings, [{ name: "PULSE", class_name: "Pulse" }]);
  assert.equal(config.observability.enabled, false);
  assert.equal(config.preview_urls, false);
  assert.equal(config.ratelimits[0].name, "TRAFFIC");
});
