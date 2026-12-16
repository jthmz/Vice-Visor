// Public GitHub totals only. No credentials, visitor writes or analytics SDK.
(() => {
  "use strict";
  const byId = id => document.getElementById(id);
  const repo = "jthmz/Vice-Visor";
  const api = "https://api.github.com/repos/" + repo;
  const key = "vice-visor.pulse.public.v1";
  const ttl = 15 * 60 * 1000;
  const count = n => Number.isSafeInteger(n) && n >= 0;
  const fmt = n => n.toLocaleString();
  const date = time => new Date(time).toLocaleString(undefined, {
    month: "short", day: "numeric", year: "numeric", hour: "numeric", minute: "2-digit"
  });
  const setupName = /^Vice-Visor-\d+\.\d+\.\d+-source\.zip$/i;
  const validTag = /^vice-visor-v\d+\.\d+\.\d+$/i;
  const filterButtons = [...document.querySelectorAll("[data-filter]")];
  let filter = "all";
  let snapshot;
  let pending = false;
  let nextRefresh = 0;

  function validSnapshot(item, now) {
    return !!item && count(item.checked) && item.checked <= now &&
      count(item.published) && count(item.stars) && typeof item.tag === "string" &&
      validTag.test(item.tag) && Array.isArray(item.files) && item.files.length <= 1000 &&
      item.files.every(f => f && typeof f.name === "string" && f.name.length > 0 &&
        f.name.length <= 255 && count(f.downloads));
  }

  function readCache() {
    try {
      const item = JSON.parse(sessionStorage.getItem(key));
      if (validSnapshot(item, Date.now())) return item;
    } catch { /* Storage can be unavailable in private browsing. */ }
  }

  function unpack(project, release, now) {
    if (project?.full_name !== repo || release?.draft !== false || release.prerelease !== false ||
        !Array.isArray(release.assets)) throw new Error("Unexpected GitHub response");
    const item = {
      checked: now, stars: project.stargazers_count, tag: release.tag_name,
      published: Date.parse(release.published_at),
      files: release.assets.filter(file => file.state === "uploaded")
        .map(file => ({ name:file.name, downloads:file.download_count }))
        .sort((a,b) => b.downloads - a.downloads || a.name.localeCompare(b.name))
    };
    if (!validSnapshot(item, now)) throw new Error("Incomplete GitHub totals");
    return item;
  }

  function renderFiles() {
    const rows = byId("assets");
    const files = snapshot?.files || [];
    const shown = files.filter(file => filter === "all" ||
      (filter === "app") === (setupName.test(file.name) || /\.(exe|asi)$/i.test(file.name)));
    rows.replaceChildren();
    const top = Math.max(1, ...files.map(file => file.downloads));
    for (const file of shown) {
      const row = rows.insertRow();
      const cell = document.createElement("th");
      cell.scope = "row";
      cell.textContent = file.name;
      row.append(cell);
      const bar = document.createElement("progress");
      bar.max = top;
      bar.value = file.downloads;
      bar.setAttribute("aria-hidden", "true");
      row.insertCell().append(bar, fmt(file.downloads));
    }
    if (!shown.length) {
      const empty = rows.insertRow().insertCell();
      empty.colSpan = 2;
      empty.textContent = snapshot ? "No files in this group." : "GitHub counts are unavailable.";
    }
    byId("files-status").textContent = snapshot && filter !== "all"
      ? "Showing " + shown.length + " of " + files.length + " files" : "";
  }

  function renderSnapshot(data) {
    snapshot = data;
    const zip = data.files.find(f => setupName.test(f.name));
    byId("version").textContent = data.tag.replace(/^vice-visor-v/i, "");
    byId("published").textContent = "Published " + date(data.published);
    byId("release-link").href = "https://github.com/" + repo + "/releases/tag/" + data.tag;
    byId("setup").textContent = zip ? fmt(zip.downloads) : "—";
    byId("stars").textContent = fmt(data.stars);
    renderFiles();
  }

  async function get(url, signal) {
    const response = await fetch(url, {
      signal, credentials:"omit", referrerPolicy:"no-referrer", redirect:"error", cache:"no-store"
    });
    if (!response.ok) {
      if (response.status === 403 || response.status === 429) {
        const until = Number(response.headers.get("X-RateLimit-Reset")) * 1000;
        const retry = Number(response.headers.get("Retry-After")) * 1000;
        nextRefresh = Math.max(nextRefresh, Date.now() + Math.max(60000, retry || 0), until || 0);
      }
      throw new Error("GitHub unavailable");
    }
    return response.json();
  }

  async function refresh() {
    if (pending) return;
    const status = byId("refresh-status");
    if (Date.now() < nextRefresh) {
      status.textContent = "Try after " + date(nextRefresh) + (snapshot ? " · Saved counts shown" : "");
      return;
    }
    pending = true;
    const button = byId("refresh");
    button.disabled = true;
    status.textContent = "Checking GitHub…";
    const abort = new AbortController();
    const timeout = setTimeout(() => abort.abort(), 8500);
    try {
      const [project, release] = await Promise.all([
        get(api, abort.signal), get(api + "/releases/latest", abort.signal)
      ]);
      const data = unpack(project, release, Date.now());
      renderSnapshot(data);
      try { sessionStorage.setItem(key, JSON.stringify(data)); } catch { /* Optional cache. */ }
      status.textContent = "Checked " + date(data.checked);
      nextRefresh = data.checked + 60000;
    } catch {
      abort.abort();
      if (!snapshot) renderFiles();
      status.textContent = snapshot ?
        "GitHub unavailable · Saved " + date(snapshot.checked) : "Couldn’t reach GitHub. Try again later.";
      nextRefresh = Math.max(nextRefresh, Date.now() + 30000);
    } finally {
      clearTimeout(timeout);
      pending = false;
      button.disabled = false;
    }
  }

  for (const button of filterButtons) {
    button.addEventListener("click", () => {
      filter = button.dataset.filter;
      for (const b of filterButtons) b.setAttribute("aria-pressed", String(button === b));
      if (!pending || snapshot) renderFiles();
    });
  }
  const hosted = ["http:", "https:"].includes(location.protocol);
  byId("refresh").addEventListener("click", refresh);
  const cached = hosted && readCache();
  if (cached) renderSnapshot(cached);
  if (!hosted) {
    byId("refresh-status").textContent = "Open the published page for public GitHub counts.";
    renderFiles();
  } else if (cached && Date.now() - cached.checked < ttl) {
    byId("refresh-status").textContent = "Saved " + date(cached.checked);
    byId("refresh").disabled = false;
    nextRefresh = cached.checked + 60000;
  } else refresh();

  // An optional, pre-aggregated 14-day GitHub snapshot. Never add daily
  // uniques to estimate the window total or fill missing days with zero.
  function traffic(data) {
    const valid = o => o && count(o.count) && count(o.uniques) && o.uniques <= o.count;
    if (!valid(data) || data.schema !== 1 || !count(data.asOf) || data.asOf > Date.now() ||
        !Array.isArray(data.views) || data.views.length > 15) return;
    const days = new Map();
    for (const row of data.views) {
      if (!valid(row) || row.count > data.count || row.uniques > data.uniques ||
          typeof row.timestamp !== "string" || !/^\d{4}-\d\d-\d\dT00:00:00(?:\.000)?Z$/.test(row.timestamp)) return;
      const day = Date.parse(row.timestamp);
      if (!count(day) || day > data.asOf || days.has(day) ||
          new Date(day).toISOString().slice(0,10) !== row.timestamp.slice(0,10)) return;
      days.set(day, row);
    }
    if (!days.size && data.count) return;
    // GitHub can lag the retrieval time. Validate the reported window
    // against its own first and last buckets, and show both dates.
    const ordered = [...days].sort(([a],[b]) => a-b);
    if (days.size && ordered[days.size-1][0] - ordered[0][0] > 14 * 86400000) return;
    const stamp = day => new Date(day).toLocaleDateString(undefined,
      {month:"short",day:"numeric",year:"numeric",timeZone:"UTC"});
    const range = days.size ? stamp(ordered[0][0]) + " – " + stamp(ordered[days.size-1][0]) + " UTC" : "";
    byId("views").textContent = fmt(data.count);
    byId("visitors").textContent = fmt(data.uniques);
    byId("traffic-date").textContent = range;
    if (range) byId("traffic-date").append(document.createElement("br"));
    byId("traffic-date").append("Retrieved " + date(data.asOf));
    const chart = byId("chart"), detail = byId("day-count");
    const peak = Math.max(1, ...data.views.map(d => d.count));
    const ns = "http://www.w3.org/2000/svg";
    function bar(pair, x, value, name) {
      const rect = document.createElementNS(ns,"rect");
      const h = 100 * value / peak;
      for (const [k,v] of Object.entries({x,y:100-h,width:42,height:h,class:name})) rect.setAttribute(k,v);
      pair.append(rect);
    }
    for (const [day,row] of ordered) {
      const when = new Date(day);
      const label = when.toLocaleDateString(undefined,{month:"short",day:"numeric",timeZone:"UTC"});
      const unique = fmt(row.uniques) + " unique " + (row.uniques === 1 ? "visitor" : "visitors");
      const total = fmt(row.count) + (row.count === 1 ? " view" : " views");
      const button = document.createElement("button");
      button.type = "button";
      button.setAttribute("aria-label", label + " · " + unique + " · " + total);
      button.setAttribute("aria-pressed","false");
      const pair = document.createElementNS(ns,"svg");
      pair.setAttribute("viewBox","0 0 100 100");
      pair.setAttribute("preserveAspectRatio","none");
      pair.setAttribute("aria-hidden","true");
      bar(pair,2,row.uniques,"unique-count");
      bar(pair,56,row.count,"total-count");
      button.append(pair,String(when.getUTCDate()));
      button.addEventListener("click", () => {
        for (const b of chart.children) b.setAttribute("aria-pressed", String(b === button));
        const u = document.createElement("span"), t = document.createElement("span");
        u.className = "unique-count";
        t.className = "total-count";
        u.textContent = unique;
        t.textContent = total;
        detail.replaceChildren(label + " · ", u, " · ", t);
      });
      chart.append(button);
    }
    if (chart.lastElementChild) chart.lastElementChild.click();
    else detail.textContent = "No daily activity reported.";
    byId("visits").hidden = false;
  }
  if (hosted) {
    fetch("./traffic.json", {mode:"same-origin",credentials:"omit",redirect:"error",referrerPolicy:"no-referrer"})
      .then(response => response.ok ? response.json() : null)
      .then(traffic).catch(() => { /* Snapshot is optional. */ });
  }

  // Only anonymous, suppressed aggregates are renderable. No endpoint
  // is configured. An empty feed must never masquerade as zero visitors.
  const centers = {
    "North America":[-102,44], "South America":[-62,-15], Europe:[18,53],
    Africa:[20,5], Asia:[92,39], Oceania:[140,-22]
  };
  const surfaces = {site:"Player site", guides:"Guides", launcher:"Dashboard"};
  const bands = ["5–9","10–24","25–49","50–99","100+"];
  const regionBands = new Map();
  const offlineNote = byId("world-note").textContent;
  let expire, redraw = () => {};
  function showPresence(summary) {
    clearTimeout(expire);
    const list = byId("regions"), badge = byId("feed-status");
    list.replaceChildren();
    list.hidden = true;
    regionBands.clear();
    delete byId("reach").dataset.loaded;
    byId("recent").textContent = byId("reach").textContent = "—";
    delete badge.dataset.feed;
    badge.textContent = "No visitor feed";
    byId("world-note").textContent = byId("participation").hidden ? offlineNote :
      "Visitor counts are temporarily unavailable. The globe shows geography only. Your check-in choice still applies.";
    if (!summary || summary.schema !== 1 || summary.windowSeconds !== 300 ||
        !count(summary.asOf) || summary.asOf > Date.now() || Date.now()-summary.asOf >= 120000 ||
        !count(summary.active) || !summary.dailyBySurface || !summary.regionBands) return redraw();
    const daily = Object.entries(surfaces)
      .filter(([key]) => count(summary.dailyBySurface[key]))
      .map(([key,label]) => label + " · " + fmt(summary.dailyBySurface[key]));
    badge.dataset.feed = "ready";
    badge.textContent = "Opt-in sessions";
    byId("recent").textContent = fmt(summary.active);
    if (daily.length) {
      byId("reach").dataset.loaded = "true";
      byId("reach").textContent = daily.join("\n");
    }
    for (const name of Object.keys(centers)) {
      const band = summary.regionBands[name];
      if (summary.active < 5 || !bands.includes(band)) continue;
      regionBands.set(name, band);
      const li = document.createElement("li");
      li.textContent = name + " · " + band;
      list.append(li);
    }
    list.hidden = regionBands.size === 0;
    byId("world-note").textContent = "Snapshot from " + date(summary.asOf) +
      ". Regions appear at five or more participating sessions. Daily estimates use UTC.";
    expire = setTimeout(() => showPresence(null), summary.asOf + 120000 - Date.now());
    redraw();
  }
  window.vicePulse = Object.freeze({showPresence});

  // Hand-drawn longitude/latitude outlines. Only geography is in the
  // atlas. A marker is allowed solely for an observed regional band.
  const land = [
    [[-168,66],[-156,72],[-128,70],[-111,74],[-93,73],[-82,68],[-95,61],[-78,53],[-76,63],[-57,53],[-62,46],[-72,43],[-81,31],[-80,25],[-84,28],[-90,30],[-97,27],[-97,19],[-87,22],[-83,14],[-77,8],[-82,8],[-92,15],[-104,19],[-116,32],[-124,43],[-129,53],[-142,59],[-157,57],[-153,64]],
    [[-73,76],[-56,82],[-24,82],[-17,77],[-21,69],[-43,59],[-54,66],[-56,73]],
    [[-85,23],[-78,22],[-74,20],[-82,21]],
    [[-81,8],[-71,12],[-61,9],[-50,1],[-35,-6],[-40,-17],[-45,-24],[-52,-28],[-58,-38],[-66,-47],[-65,-55],[-74,-53],[-73,-37],[-70,-19],[-80,-5]],
    [[-17,15],[-17,26],[-6,36],[10,37],[19,32],[32,31],[43,12],[51,12],[42,-1],[40,-15],[31,-26],[26,-34],[17,-34],[10,-16],[13,-6],[8,4],[-5,5]],
    [[45,-13],[50,-15],[46,-26],[43,-23]],
    [[-9,36],[-9,44],[0,45],[-5,49],[9,54],[5,59],[15,68],[27,71],[32,66],[47,68],[65,73],[78,71],[100,76],[123,73],[141,71],[158,67],[177,67],[166,59],[158,52],[151,60],[140,54],[131,42],[126,33],[121,39],[120,25],[107,18],[105,10],[100,15],[104,2],[96,10],[91,23],[82,15],[77,7],[69,22],[61,25],[56,27],[55,18],[44,13],[35,30],[37,36],[26,39],[19,40],[14,45],[16,38],[8,43],[2,42],[-1,37]],
    [[-8,50],[-5,58],[0,57],[2,51]], [[-24,64],[-19,67],[-13,65],[-16,63]],
    [[130,32],[141,45],[145,44],[139,35]],
    [[96,5],[104,0],[107,-6],[102,-5]], [[108,7],[119,5],[117,-3],[109,-3]],
    [[110,-6],[119,-8],[125,-9],[114,-9]], [[131,-2],[142,-2],[151,-10],[141,-8]],
    [[112,-21],[121,-16],[136,-12],[138,-18],[143,-11],[153,-25],[150,-35],[143,-39],[132,-32],[116,-35]],
    [[166,-46],[173,-39],[178,-36],[176,-41],[169,-47]]
  ];
  const globe = byId("globe");
  const ctx = globe.getContext?.("2d");
  if (!ctx) return;
  const rad = Math.PI/180;
  let longitude = -40;
  const tilt = 14*rad;
  const point = (lon, lat) => {
    const t = (lon-longitude)*rad;
    const p = lat*rad;
    const depth = Math.cos(p)*Math.cos(t);
    return [Math.cos(p)*Math.sin(t), Math.sin(tilt)*depth-Math.cos(tilt)*Math.sin(p),
      Math.cos(tilt)*depth+Math.sin(tilt)*Math.sin(p)];
  };
  // Orthographic tile rows make one crisp, faceted surface. No random
  // points and no idle animation or dependency on external map tiles.
  const strips = [];
  for (const polygon of land) {
    for (let lat=-56;lat<84;lat+=2) {
      const scan = lat+1, hits = [];
      polygon.forEach(([x,y],i) => {
        const [a,b] = polygon[(i+1)%polygon.length];
        if ((b>scan)!==(y>scan)) hits.push(x+(a-x)*(scan-y)/(b-y));
      });
      hits.sort((a,b)=>a-b);
      for (let j=0;j<hits.length-1;j+=2) strips.push([lat,hits[j],hits[j+1]]);
    }
  }
  function draw() {
    ctx.setTransform(1,0,0,1,0,0);
    ctx.clearRect(0,0,680,680);
    ctx.setTransform(297,0,0,297,340,340);
    ctx.save();
    const sea = ctx.createRadialGradient(-.35,-.48,0,0,0,1);
    sea.addColorStop(0,"#275071");
    sea.addColorStop(.78,"#122549");
    sea.addColorStop(1,"#102341");
    ctx.beginPath();
    ctx.arc(0,0,1,0,2*Math.PI);
    ctx.fillStyle=sea;
    ctx.fill();
    ctx.clip();
    function trace(points) {
      let pen=false;
      for (const [lon,lat] of points) {
        const [x,y,d]=point(lon,lat);
        if (d<0) {pen=false; continue;}
        if (pen) ctx.lineTo(x,y); else ctx.moveTo(x,y);
        pen=true;
      }
    }
    const enamel = ctx.createLinearGradient(-.82,-.98,.89,.93);
    enamel.addColorStop(0,"#84fde1");
    enamel.addColorStop(.6,"#35b1b5");
    enamel.addColorStop(1,"#566ac0");
    ctx.fillStyle=enamel;
    for (const [lat,low,high] of strips) {
      const row=[];
      for(let a=low;a<high;a+=2) row.push(a);
      row.push(high);
      // Clip strips at the front horizon before connecting their edges.
      let part=[];
      const paint=()=>{
        if (part.length>1) {
          ctx.beginPath();
          for(const a of part) ctx.lineTo(...point(a,lat-.08).slice(0,2));
          for(const a of part.reverse()) ctx.lineTo(...point(a,lat+2.08).slice(0,2));
          ctx.closePath();
          ctx.fill();
        }
        part=[];
      };
      for(const a of row) {
        if(point(a,lat+1)[2]>=0) part.push(a);
        else paint();
      }
      paint();
    }
    ctx.beginPath();
    for(let lat=-75;lat<=75;lat+=15) trace(Array.from({length:181},(_,i)=>[i*2-180,lat]));
    for(let lon=-180;lon<180;lon+=15) trace(Array.from({length:91},(_,i)=>[lon,i*2-90]));
    ctx.strokeStyle="#8de8ff4b";
    ctx.lineWidth=.0035;
    ctx.stroke();
    const edge=ctx.createRadialGradient(0,0,.50,0,0,1);
    edge.addColorStop(0,"#0d213200");
    edge.addColorStop(.88,"#0a112655");
    edge.addColorStop(1,"#a7edff38");
    ctx.fillStyle=edge;
    ctx.fillRect(-1,-1,2,2);
    for(const [region] of regionBands) {
      const [x,y,d] = point(...centers[region]);
      if(d<.05) continue;
      ctx.fillStyle="#ffafca";
      ctx.beginPath();
      ctx.arc(x,y,.03,0,Math.PI*2);
      ctx.fill();
    }
    ctx.restore();
    ctx.beginPath();
    ctx.arc(0,0,1,0,2*Math.PI);
    ctx.lineWidth=.007;
    ctx.strokeStyle="#acecfa";
    ctx.stroke();
    ctx.beginPath();
    ctx.arc(0,0,1.065,2.12,4.20);
    ctx.strokeStyle="#ffaac9";
    ctx.stroke();
    ctx.beginPath();
    ctx.arc(0,0,1.065,-.92,.92);
    ctx.strokeStyle="#77eadf";
    ctx.stroke();
    byId("longitude").textContent = Math.abs(longitude) + "° " +
      (longitude < 0 ? "W" : longitude > 0 ? "E" : "meridian");
  }
  for (const [id,delta] of [["west",-30],["east",30]]) {
    byId(id).addEventListener("click", () => {
      longitude = (longitude + delta + 540)%360 - 180;
      draw();
    });
  }
  redraw = draw;
  draw();
  document.querySelector(".turn").hidden = false;
})();
