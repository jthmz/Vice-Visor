// node --test tools/pulse/client.test.mjs
// Exercise the shipping browser script, replacing only its endpoint in memory.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { setImmediate as settle } from "node:timers/promises";
import vm from "node:vm";

const page = new URL("../../docs/pulse/", import.meta.url);
const script = readFileSync(new URL("participate.js", page), "utf8");
const html = readFileSync(new URL("index.html", page), "utf8");
const endpoint = "https://pulse.invalid";
const origin = "https://jthmz.github.io";
const key = "vice-visor.pulse.day.v1";
const start = Date.UTC(2026, 0, 1, 23, 50);
const token = "000102030405060708090a0b0c0d0e0f";
const today = JSON.stringify({ day: "2026-01-01", token });

// One isolated tab, fake UTC clock and manual browser events. Only the fake
// transport below is in scope in the VM, even if an endpoint is configured.
async function tab(options = {}) {
  let now = start;
  const timers = new Map(), store = new Map(), requests = [], shown = [];
  if (options.saved) store.set(key, options.saved);
  const element = () => ({
    events: {}, value: "", disabled: false,
    addEventListener(name, fn) { this.events[name] = fn; }
  });
  const el = {};
  const window = { ...element(), vicePulse: { showPresence: data => shown.push(data) } };
  const document = {
    ...element(), hidden: options.hidden ?? false,
    getElementById(id) {
      assert.ok(html.includes('id="' + id + '"'), "Missing control " + id);
      return el[id] ??= element();
    }
  };
  const context = {
    window, document, URLSearchParams, AbortController,
    location: { origin: options.origin ?? origin, search: options.search ?? "" },
    localStorage: {
      getItem: name => store.get(name) ?? null,
      setItem(name, value) {
        if (options.blocked) throw new Error("Storage disabled");
        store.set(name, value);
      },
      removeItem: name => store.delete(name)
    },
    crypto: { getRandomValues(bytes) { return bytes.map((_, index) => index); } },
    Date: class extends Date {
      constructor() { super(now); }
      static now() { return now; }
    },
    setTimeout(fn, delay) { timers.set(fn, now + delay); return fn; },
    clearTimeout(fn) { timers.delete(fn); },
    async fetch(url, init) {
      const path = url.slice(endpoint.length);
      const body = init.body === undefined ? undefined : JSON.parse(init.body);
      requests.push({ url, path, init, body });
      const status = await options.reply?.(path) ?? (path === "/summary" ? 200 : 204);
      return { status, json: async () => ({ asOf: now }) };
    }
  };
  const marker = /const endpoint = "[^"]*";/;
  assert.match(script, marker);
  const code = script.replace(marker, 'const endpoint = "' + (options.endpoint ?? endpoint) + '";');
  vm.runInNewContext(code, context, { filename: "participate.js", timeout: 1000 });
  await settle();
  return {
    el, requests, shown, store,
    writes: () => requests.filter(r => r.init.method === "POST").map(r => [r.path, r.body]),
    async click(name) {
      assert.ok(!el[name].hidden && !el[name].disabled, name + " must be available");
      el[name].events.click();
      await settle();
    },
    async advance(ms) {
      const end = now + ms;
      while (timers.size) {
        const due = Math.min(...timers.values());
        if (due > end) break;
        now = due;
        for (const [fn, at] of timers) {
          if (at !== due) continue;
          timers.delete(fn);
          fn();
        }
        await settle();
      }
      now = end;
    },
    async visibility(hidden) {
      document.hidden = hidden;
      document.events.visibilitychange();
      await settle();
    },
    clearElsewhere() {
      store.clear();
      window.events.storage({ key: null });
    }
  };
}

test("disabled endpoint, HTTP collector or non-Pages origin leaves the form inert", async () => {
  assert.match(html, /id="participation" hidden/);
  for (const config of [{ endpoint: "" }, { endpoint: "http://pulse.invalid" }, { origin: "null" }]) {
    const s = await tab(config);
    assert.deepEqual(s.requests, []);
    assert.equal(s.store.size, 0);
    assert.deepEqual(Object.keys(s.el), []);
  }
});

test("a reader sends only public summary reads, including after a previous visit", async () => {
  for (const saved of [undefined, today]) {
    const s = await tab({ saved });
    await s.advance(150_000);
    assert.ok(s.requests.length >= 2);
    for (const r of s.requests) {
      assert.equal(r.url, endpoint + "/summary");
      assert.equal(r.init.method, "GET");
      assert.equal(r.init.body, undefined);
    }
    assert.equal(s.store.get(key), saved);
    assert.equal(s.el.forget.hidden, !saved);
    if (saved) {
      await s.click("forget");
      assert.deepEqual(s.writes(), [["/forget", { surface: "guides", token, region: null }]]);
      assert.equal(s.store.size, 0);
    }
  }
});

test("opt-in sends only a daily token, known surface and optional region, without credentials", async () => {
  for (const [source, surface, region] of [
    ["site", "site", null], ["launcher", "launcher", "Europe"], ["untrusted", "guides", null]
  ]) {
    const s = await tab({ search: "?from=" + source + "&other=private" });
    s.el.area.value = region ?? "";
    await s.click("join");
    assert.deepEqual(s.writes(), [["/check-in", { token, surface, region }]]);
    assert.equal(s.store.get(key), today);
    assert.ok(s.el.join.hidden && s.el.area.disabled);
    await s.click("forget");
    assert.deepEqual(s.writes()[1], ["/forget", { token, surface, region: null }]);
    assert.equal(s.store.size, 0);
    assert.equal(s.el.forget.hidden, true);
    await s.advance(180_000);
    assert.equal(s.writes().length, 2);
    for (const r of s.requests) {
      assert.equal(r.url, endpoint + r.path);
      assert.equal(r.init.credentials, "omit");
      assert.equal(r.init.referrerPolicy, "no-referrer");
      assert.equal(r.init.redirect, "error");
      assert.equal(r.init.cache, "no-store");
    }
  }
});

test("only a visible, consenting tab can renew, and midnight UTC ends consent", async () => {
  const s = await tab({ hidden: true });
  assert.deepEqual(s.requests, []);
  await s.visibility(false);
  await s.click("join");
  await s.advance(119_999);
  assert.equal(s.writes().length, 1);
  await s.advance(1);
  assert.equal(s.writes().length, 2);
  await s.visibility(true);
  const before = s.requests.length;
  await s.advance(240_000);
  assert.equal(s.requests.length, before);
  await s.visibility(false);
  assert.equal(s.writes().length, 3);
  await s.advance(240_000);
  assert.equal(s.writes().length, 4);
  assert.equal(s.store.size, 0);
  assert.ok(s.el.forget.hidden && !s.el.join.hidden);
  assert.match(s.el.feedback.textContent, /expired/i);
});

test("blocked storage never joins, failed reads clear stale activity, another tab can stop renewal", async () => {
  const blocked = await tab({ blocked: true, reply: () => 503 });
  await blocked.click("join");
  assert.deepEqual(blocked.writes(), []);
  assert.deepEqual(blocked.shown, [null]);
  const s = await tab();
  await s.click("join");
  s.clearElsewhere();
  await s.advance(180_000);
  assert.equal(s.writes().length, 1);
  assert.ok(s.el.forget.hidden && !s.el.join.hidden);
});

test("Forget waits for any pending check-in, then removes the daily code", async () => {
  const pending = Promise.withResolvers();
  const s = await tab({ reply: path => path === "/check-in" ? pending.promise : undefined });
  await s.click("join");
  await s.click("forget");
  assert.ok(s.el.join.disabled && s.el.forget.disabled);
  assert.equal(s.writes().length, 1);
  pending.resolve(204);
  await settle();
  assert.deepEqual(s.writes().map(([path]) => path), ["/check-in", "/forget"]);
  assert.equal(s.store.size, 0);
  assert.ok(!s.el.join.disabled && !s.el.join.hidden);
});

test("failed check-in stops retries and a failed Forget remains available for retry", async () => {
  let fail = true;
  const s = await tab({ reply: path => path !== "/summary" && fail ? 429 : undefined });
  await s.click("join");
  await s.advance(180_000);
  assert.equal(s.writes().length, 1);
  await s.click("forget");
  assert.equal(s.store.get(key), today);
  assert.match(s.el.feedback.textContent, /could not be confirmed/i);
  fail = false;
  await s.click("forget");
  assert.equal(s.store.size, 0);
  assert.deepEqual(s.writes().map(([path]) => path), ["/check-in", "/forget", "/forget"]);
});
