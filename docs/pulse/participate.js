// Set only after the aggregate service has been deployed and reviewed.
// Also allow that exact HTTPS origin in the page's connect-src policy.
(() => {
  "use strict";
  const endpoint = "";
  if (!endpoint || !/^https:\/\/[a-z0-9.-]+$/.test(endpoint) ||
      location.origin !== "https://jthmz.github.io" || !window.vicePulse) return;
  const id = name => document.getElementById(name);
  const key = "vice-visor.pulse.day.v1";
  const source = new URLSearchParams(location.search).get("from");
  const surface = ["site","launcher"].includes(source) ? source : "guides";
  const day = () => new Date().toISOString().slice(0,10);
  const fresh = rec => rec && rec.day === day() && /^[a-f0-9]{32}$/.test(rec.token);
  const tell = message => { id("feedback").textContent = message; };
  let record = null, participating = false, sending, timer, readBusy = false;
  let nextRead = 0, nextSend = 0, failures = 0;
  function stored() {
    try {
      const r = JSON.parse(localStorage.getItem(key));
      if (fresh(r)) return r;
      if (r) localStorage.removeItem(key);
    } catch { /* No consent can be inferred from inaccessible storage. */ }
    return null;
  }
  function buttons() {
    id("area").disabled = participating;
    id("join").hidden = participating;
    id("forget").hidden = !record;
  }
  function stop(message) {
    record = null;
    participating = false;
    buttons();
    tell(message);
  }
  async function call(path, body) {
    const abort = new AbortController();
    const limit = setTimeout(() => abort.abort(), 8000);
    try {
      const result = await fetch(endpoint + path, {
        method: body ? "POST" : "GET",
        headers: body ? {"Content-Type":"application/json"} : {},
        body: body ? JSON.stringify(body) : undefined,
        signal: abort.signal, cache: "no-store", credentials: "omit",
        referrerPolicy: "no-referrer", redirect: "error"
      });
      if (result.status !== (body ? 204 : 200)) throw Error("Unavailable");
      if (!body) return await result.json();
    } finally { clearTimeout(limit); }
  }
  async function read() {
    if (readBusy || document.hidden || Date.now() < nextRead) return;
    readBusy = true;
    try {
      window.vicePulse.showPresence(await call("/summary"));
      failures = 0;
    } catch {
      window.vicePulse.showPresence(null);
      failures = Math.min(failures+1,4);
    } finally {
      nextRead = Date.now() + Math.min(60000 * 2 ** failures,600000);
      readBusy = false;
    }
  }
  async function send() {
    if (!participating || sending || document.hidden || Date.now() < nextSend) return;
    if (!fresh(record) || stored()?.token !== record.token) {
      stop("Check-ins have ended. Join again to be counted.");
      return;
    }
    nextSend = Date.now() + 120000;
    const token = record.token;
    sending = call("/check-in",{token,surface,region:id("area").value || null});
    try {
      await sending;
      if (!participating) return;
      tell("You're in for this visit. Closing the tab stops check-ins.");
      nextRead = 0;
      await read();
    } catch {
      if (participating) {
        participating = false;
        buttons();
        tell("Check-in unavailable. Automatic check-ins stopped.");
      }
    } finally { sending = null; }
  }
  id("join").addEventListener("click", () => {
    if (participating || sending || document.hidden) return;
    try {
      const existing = stored();
      const token = existing?.token || Array.from(crypto.getRandomValues(new Uint8Array(16)),
        byte => byte.toString(16).padStart(2,"0")).join("");
      localStorage.setItem(key,JSON.stringify({day:day(),token}));
      record = stored();
      if (record?.token !== token) throw Error("Disabled");
    } catch {
      stop("Browser storage is unavailable. No check-in was sent.");
      return;
    }
    participating = true;
    nextSend = 0;
    buttons();
    send();
  });
  id("forget").addEventListener("click",async () => {
    if (!record) return;
    const token = record.token;
    participating = false;
    id("forget").disabled = true;
    id("join").disabled = true;
    try {
      if (sending) await sending.catch(() => {});
      await call("/forget",{surface,token,region:null});
      if (stored()?.token === token) localStorage.removeItem(key);
      stop("Removed from today's count.");
      nextRead = 0;
      await read();
    } catch {
      buttons();
      tell("Check-ins stopped here. Removal could not be confirmed. Try again or wait for midnight UTC.");
    } finally {
      id("forget").disabled = false;
      id("join").disabled = false;
    }
  });
  function tick() {
    clearTimeout(timer);
    if (record && !fresh(record)) {
      stored();
      stop("Daily check-ins expired. Join again to be counted.");
    }
    if (document.hidden) return;
    send();
    read();
    timer = setTimeout(tick,15000);
  }
  window.addEventListener("storage", event => {
    if (record && (event.key === key || event.key === null) && stored()?.token !== record.token)
      stop("Check-ins ended in another tab.");
  });
  document.addEventListener("visibilitychange",tick);
  // Returning participants can forget their record without rejoining.
  record = stored();
  buttons();
  id("participation").hidden = false;
  tick();
})();
