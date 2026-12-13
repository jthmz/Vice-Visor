// Offline checks for the sightings board's starter list and checkpoint export.
'use strict';
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const assert = require('node:assert/strict');
const html = fs.readFileSync(path.join(__dirname, '../../tools/leonida-sightings.html'), 'utf8');
const scripts = [...html.matchAll(/<script>([\s\S]*?)<\/script>/g)].map(m => m[1]);
assert.equal(scripts.length, 2);
// The first script is the list and the pure helpers. It needs no page.
const ctx = vm.createContext({});
vm.runInContext(scripts[0] + '\nthis.api={KINDS,STATUS,SPOTS,matches,coordinate,position,label,serialize,custom,shareText};', ctx);
const {KINDS, STATUS, SPOTS, matches, coordinate, serialize, custom, shareText} = ctx.api;

const ids = new Set();
for (const s of SPOTS) {
  assert.ok(/^[a-z-]+$/.test(s.id) && !ids.has(s.id), s.id);
  ids.add(s.id);
  assert.ok(KINDS.includes(s.kind) && STATUS[s.status] && s.status !== 'mine', s.id);
  assert.ok(s.name && s.where && s.when && s.name.length <= 30, s.id);
  // Every starter entry names where the report came from, over HTTPS.
  assert.ok(s.sources.length >= 1, s.id);
  for (const [name, url] of s.sources) assert.ok(name && /^https:\/\/[^\s"<>]+$/.test(url), url);
  // The board must never ship positions. Players supply their own.
  for (const key of ['x', 'y', 'z', 'xyz', 'coords', 'position']) assert.equal(s[key], undefined);
}
assert.ok(SPOTS.length >= 5 && KINDS.every(k => SPOTS.some(s => s.kind === k)));
// No network access, script includes or external assets in an offline tool.
assert.ok(!/<script[^>]+src=|<link[^>]+href=|fetch\(|XMLHttpRequest|<img/i.test(html));

assert.equal(SPOTS.filter(s => matches(s, 'Ghost', '', false, {})).length, 1);
assert.equal(SPOTS.filter(s => matches(s, '', 'kelly', false, {})).length, 3);
assert.equal(SPOTS.filter(s => matches(s, '', '', true, {ufo:true})).length, SPOTS.length - 1);

for (const bad of ['', ' ', 'abc', '1e3', '0x10', '1,5', 'NaN', 'Infinity', '1000001', '--1', '1.']) assert.equal(coordinate(bad), null, bad);
assert.equal(coordinate(' -12.5 '), -12.5);
assert.equal(coordinate('1000000'), 1000000);

assert.equal(serialize(SPOTS, {}), '');
assert.equal(serialize(SPOTS, {ufo:['1', '2', ''], bunker:['a', '1', '2']}), '');
const text = serialize(SPOTS, {ufo:['120.5', '-32', '5'], 'radio-nest':['1', '2', '3'], nowhere:['1', '2', '3']});
assert.equal(text, "# Leonida sightings from the Vice Visor board\nUFO abduction|120.5|-32|5|0\nBird's nest with eggs|1|2|3|0\n");
// Rows match the F10 reader: a name, three numbers, a heading, no extra pipes.
for (const row of text.split('\n').filter(r => r && !r.startsWith('#'))) assert.ok(/^[^|]{1,30}(\|-?\d+(\.\d+)?){4}$/.test(row), row);
const many = Array.from({length:80}, (_, i) => ({id:'p' + i, name:'Place ' + i}));
const places = Object.fromEntries(many.map(p => [p.id, ['1', '2', '3']]));
assert.equal(serialize(many, places).trim().split('\n').length, 65);

const mine = custom({name:'  Glowing | lights\n over the bay ', kind:'UFO', where:'x'.repeat(300), when:''}, ['ufo']);
assert.equal(mine.name, 'Glowing lights over the bay');
assert.equal(mine.id, 'my-glowing-lights-over-the-bay');
assert.equal(mine.where.length, 120);
assert.deepEqual([mine.status, mine.sources.length], ['mine', 0]);
assert.equal(custom({name:'Glowing lights over the bay', kind:'UFO'}, [mine.id]).id, mine.id + '-2');
assert.equal(custom({name:' | ', kind:'UFO'}, []), null);
assert.equal(custom({name:'Thing', kind:'Dragon'}, []), null);
assert.equal(serialize([mine], {[mine.id]:['1', '2', '3']}).split('\n')[1], 'Glowing lights over the bay|1|2|3|0');
assert.equal(shareText([mine]).split(' / ')[0], 'UFO: Glowing lights over the bay');
console.log('Sightings board: ' + SPOTS.length + ' sourced entries, filters, custom finds and checkpoint export passed.');
