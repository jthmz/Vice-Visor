const ORIGIN = "https://jthmz.github.io";
const REGIONS = ["North America", "South America", "Europe", "Africa", "Asia", "Oceania"];
const SURFACES = ["site", "guides", "launcher"];
const DAY = 86_400_000;
const WINDOW_SECONDS = 300;
const MAX_BODY = 256;
const MAX_VISITORS = 2048;
const utcDay = ms => Math.floor(ms / DAY) * DAY;

// Limit streamed requests too, even with no trustworthy Content-Length.
async function readBody(request) {
  if (Number(request.headers.get("content-length")) > MAX_BODY) return 413;
  const reader = request.body?.getReader();
  if (!reader) return 400;
  const bytes = new Uint8Array(MAX_BODY);
  let size = 0;
  try {
    for (;;) {
      const { done, value } = await reader.read();
      if (done) break;
      if (size + value.byteLength > MAX_BODY) {
        await reader.cancel();
        return 413;
      }
      bytes.set(value, size);
      size += value.byteLength;
    }
    const data = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes.subarray(0, size)));
    if (!data || typeof data !== "object" || Array.isArray(data) ||
        Object.keys(data).some(k => !["surface", "token", "region"].includes(k)) ||
        !SURFACES.includes(data.surface) ||
        typeof data.token !== "string" || !/^[0-9a-f]{32}$/.test(data.token) ||
        (data.region != null && !REGIONS.includes(data.region))) return 400;
    return data;
  } catch {
    return 400;
  }
}

async function dayHash(day, token) {
  const input = new TextEncoder().encode("vice-visor/pulse/v1/" + day + "/" + token);
  const bytes = new Uint8Array(await crypto.subtle.digest("SHA-256", input));
  return Array.from(bytes, b => b.toString(16).padStart(2, "0")).join("");
}

export async function handle(request, env) {
  const url = new URL(request.url);
  const route = url.pathname;
  const summary = route === "/summary";
  const method = summary ? "GET" : "POST";
  const headers = new Headers({
    "Cache-Control": "no-store",
    "X-Content-Type-Options": "nosniff",
    "Vary": "Origin"
  });
  const empty = status => new Response(null, { status, headers });
  if (url.protocol !== "https:" || url.search) return empty(400);
  if (!summary && route !== "/check-in" && route !== "/forget") return empty(404);
  if (!summary && request.headers.get("origin") !== ORIGIN) return empty(403);
  headers.set("Access-Control-Allow-Origin", summary ? "*" : ORIGIN);
  if (request.method === "OPTIONS") {
    if (request.headers.get("access-control-request-method") !== method ||
        !/^(?:content-type)?$/i.test(request.headers.get("access-control-request-headers") || "")) {
      return empty(403);
    }
    headers.set("Access-Control-Allow-Methods", method);
    headers.set("Access-Control-Allow-Headers", "Content-Type");
    headers.set("Access-Control-Max-Age", "600");
    return empty(204);
  }
  if (request.method !== method) {
    headers.set("Allow", method + ", OPTIONS");
    return empty(405);
  }

  try {
    // One fixed bucket per route per edge location. Never key on IP or token.
    // An influx of check-ins does not consume the separate forget bucket.
    if (!(await env.TRAFFIC.limit({ key: route })).success) {
      headers.set("Retry-After", "60");
      return empty(429);
    }
    let operation = { route };
    if (!summary) {
      if (!/^application\/json(?:\s*;\s*charset=utf-8)?$/i.test(request.headers.get("content-type") || "") ||
          request.headers.has("content-encoding")) return empty(415);
      const body = await readBody(request);
      if (typeof body === "number") return empty(body);
      const day = utcDay(Date.now());
      const id = await dayHash(day, body.token);
      operation = { route, id, day, bit: 1 << SURFACES.indexOf(body.surface), region: body.region ?? null };
    }
    const result = await env.PULSE.getByName("community-v1").receive(operation);
    return summary ? Response.json(result, { headers }) : empty(result);
  } catch {
    // Quota, alarm or database failures must not manufacture zero attendance.
    return empty(503);
  }
}

function band(n) {
  if (n >= 100) return "100+";
  if (n >= 50) return "50–99";
  if (n >= 25) return "25–49";
  if (n >= 10) return "10–24";
  if (n >= 5) return "5–9";
}

// Rehydrate once per cold start. Repeated public reads never rescan SQLite.
// Only one row per token, even with multiple tabs and entry surfaces.
export class DailyVisits {
  constructor(storage) {
    this.storage = storage;
    this.sql = storage.sql;
    this.sql.exec(`CREATE TABLE IF NOT EXISTS visits (
      id TEXT PRIMARY KEY, seen INTEGER NOT NULL, surfaces INTEGER NOT NULL, region TEXT
    ) WITHOUT ROWID`);
  }

  load(day) {
    if (this.day === day) return;
    this.sql.exec("DELETE FROM visits WHERE seen < ?", day);
    this.visitors = new Map();
    for (const row of this.sql.exec("SELECT * FROM visits")) this.visitors.set(row.id, row);
    this.day = day;
  }

  async expire() {
    // Cloudflare can redeliver an alarm. A late alarm leaves today's visits intact.
    this.day = undefined;
    this.load(utcDay(Date.now()));
    if (this.visitors.size) await this.storage.setAlarm(this.day + DAY);
  }

  async receive(op) {
    const day = utcDay(Date.now());
    this.load(day);
    if (op.route === "/summary") return this.summary(Date.now());
    // A check-in which crossed midnight in transit cannot carry yesterday's ID.
    if (op.day !== day) return op.route === "/forget" ? 204 : 409;
    if (op.route === "/forget") {
      if (this.visitors.has(op.id)) {
        this.sql.exec("DELETE FROM visits WHERE id = ?", op.id);
        this.visitors.delete(op.id);
      }
      return 204;
    }
    if (op.route !== "/check-in") return 400;
    if (this.armedDay !== day) {
      await this.storage.setAlarm(day + DAY);
      this.armedDay = day;
    }
    const now = Date.now();
    if (utcDay(now) !== day) return 409;
    const last = this.visitors.get(op.id);
    if (!last && this.visitors.size >= MAX_VISITORS) return 429;
    const surfaces = (last?.surfaces ?? 0) | op.bit;
    if (last && now - last.seen < 15_000 && last.surfaces === surfaces &&
        last.region === op.region) return 204;
    this.sql.exec(`INSERT INTO visits VALUES (?, ?, ?, ?)
      ON CONFLICT(id) DO UPDATE SET seen=excluded.seen,
        surfaces=excluded.surfaces, region=excluded.region`, op.id, now, surfaces, op.region);
    this.visitors.set(op.id, { seen: now, surfaces, region: op.region });
    return 204;
  }

  summary(asOf) {
    const dailyBySurface = { site: 0, guides: 0, launcher: 0 };
    const regions = new Map();
    let active = 0;
    for (const { seen, surfaces, region } of this.visitors.values()) {
      if (surfaces & 1) dailyBySurface.site++;
      if (surfaces & 2) dailyBySurface.guides++;
      if (surfaces & 4) dailyBySurface.launcher++;
      if (seen <= asOf - WINDOW_SECONDS * 1000) continue;
      active++;
      if (region) regions.set(region, (regions.get(region) || 0) + 1);
    }
    const regionBands = {};
    for (const name of REGIONS) {
      const value = band(regions.get(name));
      if (value) regionBands[name] = value;
    }
    return { schema: 1, windowSeconds: WINDOW_SECONDS, active, asOf, dailyBySurface, regionBands };
  }
}
