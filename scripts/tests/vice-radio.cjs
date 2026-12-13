'use strict';

const assert = require('node:assert/strict');
const { readFileSync } = require('node:fs');
const { join } = require('node:path');
const vm = require('node:vm');

const html = readFileSync(join(__dirname, '../../tools/vice-radio.html'), 'utf8');
const scripts = [...html.matchAll(/<script>([\s\S]*?)<\/script>/g)].map(m => m[1]);
assert.equal(scripts.length, 2);
assert.match(html, /default-src 'none';.*img-src blob:; media-src blob:/);
assert.doesNotMatch(html, /\b(?:fetch|XMLHttpRequest|WebSocket|sendBeacon|indexedDB|localStorage|sessionStorage|innerHTML)\b|(?:href|src)="(?!#)|@import/);
const ids = [...html.matchAll(/\bid="([^"]+)"/g)].map(m => m[1]);
assert.equal(new Set(ids).size, ids.length);
for (const [, id] of scripts[1].matchAll(/el\('([^']+)'\)/g)) assert.ok(ids.includes(id), id);

const context = vm.createContext({});
vm.runInContext(scripts[0] + '\nthis.api={Queue,LIMIT,song,clock}', context);
const { Queue, LIMIT, song, clock } = context.api;
const file = (name, type = '', size = 100) => ({ name, type, size });
const songs = [file('DJ - Sunset.MP3'), file('Dawn.wav'), file('<b>Night</b>.flac')];
assert.equal(clock(NaN), '–:––');
assert.equal(clock(3603.2), '1:00:03');
assert.equal(song(songs[0]).artist, 'DJ');
assert.equal(song(songs[0]).title, 'Sunset');
assert.equal(song(file('broken.mp3','audio/mpeg',0)), null);
assert.equal(song(file('other.txt')), null);

const q = new Queue('test');
assert.equal(q.advance(1), false);
assert.equal(q.append(songs), 3);
q.select(1);
const current = q.current;
assert.ok(q.move(1, 1));
assert.equal(q.advance(1, true), false);
assert.equal(q.current, current);
q.repeat = true;
assert.ok(q.advance(1, true));
assert.equal(q.index, 0);
q.select(2);
q.shuffle(() => 0);
assert.equal(q.current, current);
assert.equal(q.index, 0);
assert.equal(new Set(q.tracks).size, 3);
assert.equal(q.remove(2), false);
assert.equal(q.remove(0), true);
assert.equal(q.index, 0);
assert.equal(q.append(Array(LIMIT).fill(songs[0])), LIMIT - 1);
assert.equal(q.tracks.length, LIMIT);

// Exercise the page's actual click handlers without any browser, files or sound.
class Element {
  constructor() {
    this.children = [];
    this.dataset = {};
    this.classList = { toggle() {}, add() {}, remove() {} };
    this.paused = true;
    this.offsetTop = 0;
    this.load();
  }
  load() { this.currentTime = 0; this.ended = false; this.duration = NaN; this.error = null; }
  append(...items) { this.children.push(...items); }
  prepend(item) { this.children.unshift(item); }
  replaceChildren() { this.children = []; }
  querySelector(key) { return key === 'button' ? this.children[0] : null; }
  setAttribute(k, v) { this[k] = v; }
  removeAttribute(k) { delete this[k]; }
  focus() {}
  click() { if (!this.disabled) this.onclick?.(); }
  pause() { this.paused = true; this.onpause?.(); }
  play() { this.paused = false; this.onplay?.(); return Promise.resolve(); }
}
const ui = Object.fromEntries(ids.map(id => [id, new Element()]));
const tabs = [new Element(), new Element(), new Element()];
const actions = {}, events = {}, blobs = new Set();
class MediaMetadata {
  constructor(fields) { Object.assign(this, fields); }
}
let serial = 0;
Object.assign(context, {
  document: {
    body: new Element(),
    getElementById: id => ui[id],
    querySelectorAll: selector => selector === '.stations button' ? tabs : [],
    createElement: () => new Element(),
    createElementNS: () => new Element(),
    addEventListener: (k, f) => { events[k] = f; }
  },
  MediaMetadata,
  window: { MediaMetadata, addEventListener: (k, f) => { events[k] = f; } },
  navigator: { mediaSession: { setActionHandler: (k, f) => { actions[k] = f; } } },
  URL: {
    createObjectURL() {
      const id = 'blob:' + ++serial;
      blobs.add(id);
      return id;
    },
    revokeObjectURL(id) { assert.ok(blobs.delete(id)); }
  },
  Image: class { set src(value) { this.naturalWidth = 200; this.onload(); } }
});
vm.runInContext(scripts[1], context);
assert.ok(ui.play.disabled);
ui.music.onchange({ target: { files: songs } });
assert.equal(ui.list.children.length, 3);
assert.equal(ui.now.textContent, 'Sunset');
assert.equal(context.navigator.mediaSession.metadata.artist, 'DJ');
assert.ok(ui.audio.paused);
ui.play.click();
assert.equal(ui.mode.textContent, 'Now playing');
actions.pause();
assert.equal(ui.mode.textContent, 'Paused');
events.keydown({ key:'k', target:{tagName:'BODY'}, preventDefault() {} });
assert.equal(ui.mode.textContent, 'Now playing');
ui.next.click();
assert.equal(ui.now.textContent, 'Dawn');
actions.nexttrack();
assert.equal(ui.now.textContent, '<b>Night</b>');
ui.audio.duration = 85;
ui.audio.onloadedmetadata();
actions.seekto({ seekTime: 400 });
assert.equal(ui.audio.currentTime, 85);
ui.seek.oninput({ target: { value: '15' } });
assert.equal(ui.elapsed.textContent, '0:15');
ui.volume.oninput({ target: { value: '17' } });
assert.equal(ui.audio.volume, 0.17);
ui.mute.click();
assert.equal(ui.audio.muted, true);
ui.art.onchange({ target: { files: [file('album.png', 'image/png')] } });
assert.equal(blobs.size, 2);
const artwork = context.navigator.mediaSession.metadata.artwork[0].src;
assert.ok(blobs.has(artwork));
ui.art.onchange({ target: { files: [file('too-large.png', 'image/png', 13 * 1024 * 1024)] } });
assert.equal(ui.cover.src, artwork);
tabs[1].click();
assert.ok(ui.audio.paused && ui.cover.hidden && ui.play.disabled);
assert.equal(context.navigator.mediaSession.metadata, null);
assert.equal(blobs.size, 0);
ui.queue.ondrop({ preventDefault() {}, dataTransfer: { files: [songs[0]] } });
tabs[0].click();
ui.audio.duration = 85;
ui.audio.onloadedmetadata();
assert.equal(ui.audio.currentTime, 15);
assert.equal(ui.cover.hidden, false);
assert.equal(ui.list.children.length, 3);
ui.resetArt.click();
assert.equal(blobs.size, 1);
ui.audio.ended = true;
ui.audio.onended();
assert.match(ui.message.textContent, /End of queue/);
ui.repeat.click();
ui.audio.onended();
assert.equal(ui.now.textContent, 'Sunset');
ui.list.children[0].children[2].click();
assert.equal(ui.position.textContent, 'Track 2 / 3');
ui.list.children[1].children[3].click();
assert.equal(ui.now.textContent, '<b>Night</b>');
assert.ok(!ui.audio.paused);
ui.clear.click();
events.keydown({ key:'Escape', target:{tagName:'BUTTON'} });
ui.clear.click();
assert.equal(ui.list.children.length, 2);
ui.clear.click();
assert.equal(ui.list.children.length, 0);
assert.equal(blobs.size, 0);
tabs[1].click();
assert.equal(ui.list.children.length, 1);
actions.play();
events.pagehide({ persisted: true });
assert.ok(ui.audio.paused);
assert.equal(blobs.size, 1);
events.pagehide({ persisted: false });
assert.equal(blobs.size, 0);

// Browsers without Media Session should still provide working local controls.
const basic = vm.createContext({
  document: context.document, navigator: {}, window: {addEventListener() {}}, URL: context.URL
});
for (const script of scripts) vm.runInContext(script, basic);
ui.music.onchange({ target: { files: songs } });
ui.play.click();
assert.equal(ui.mode.textContent, 'Now playing');
ui.audio.error = {code: 4};
ui.audio.onerror();
assert.equal(ui.mode.textContent, 'Unavailable');
ui.next.click();
assert.equal(ui.now.textContent, 'Dawn');
ui.clear.click();
ui.clear.click();
assert.equal(blobs.size, 0);
console.log('Vice Radio passed offline, queue, playback, media key, station and artwork checks.');
