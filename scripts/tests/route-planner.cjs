// Node 16+, no packages, game files, network or installed trainers required.
'use strict';
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const assert = require('node:assert/strict');
const { TextDecoder, TextEncoder } = require('node:util');
const html = fs.readFileSync(path.join(__dirname,'../../tools/route-planner.html'),'utf8');
const [logic,ui] = [...html.matchAll(/<script[^>]*>([\s\S]*?)<\/script>/g)].map(m => m[1]);
const ctx = vm.createContext({ TextDecoder,TextEncoder });
vm.runInContext(logic,ctx);
const { parseFile, serialize, checkpoint, project } = ctx;
const bookmarks = '\uFEFF# Comment\r\n  Harbor |100.75|-95.2|0|0.27\r\n\nHôtel|1|2|3\r\n';
const world = ['[settings]', 'extra=private', 'Secret|55|66|77', 'slot0=0,0,0', 'slot10=1,2,3,90,1,0',
  'slot1=5,6,7', 'slot1=8,9,10','slot2=0,1,2,3,NaN','slot3=9,8,7,4,1,1,1','slot11=1,2,3'].join('\n');
const parsed = parseFile(bookmarks);
const exported = 'Harbor|100.75|-95.2|0|0.27\nHôtel|1|2|3|0\n';
const tests = [
  ['No network or untrusted HTML',() => assert.doesNotMatch(html,/innerHTML|outerHTML|insertAdjacentHTML|localStorage|https?:\/\/|fetch\(|XMLHttpRequest|sendBeacon|WebSocket/)],
  ['Restricted document',() => assert.match(html,/default-src 'none'/)],
  ['Kerosene BOM, CRLF, spaces, Unicode and optional heading',() => assert.equal(serialize(parsed.points),exported)],
  ['Round trip',() => assert.equal(serialize(parseFile(exported).points),exported)],
  ['WorldSmith slot order, duplicate and unrelated field exclusion',() => assert.equal(serialize(parseFile(world).points),'Slot 1|5|6|7|0\nSlot 10|1|2|3|0\n')],
  ['Flags are never exported',() => assert.equal(serialize(parseFile('slot3=0,0,0,6,7,9','radians').points),'Slot 3|0|0|0|6\n')],
  ['No implicit assumption of degrees',() => assert.equal(parseFile(world).points[1].heading,0)],
  ['Explicit degrees conversion',() => assert.equal(parseFile(world,'degrees').points[1].heading,Math.PI/2)],
  ['Explicit radians',() => assert.equal(parseFile(world,'radians').points[1].heading,90)],
  ['Settings with no bookmarks',() => assert.throws(() => parseFile('private|1|2|3','skip',true))],
  ['Invalid rows skipped',() => assert.equal(parseFile('Empty|0||1\nBad|2|3|4|5|6\nA|1|1|1').skipped,2)],
  ['Text byte limit',() => assert.throws(() => parseFile('ü'.repeat(32769)),/64 KiB/)],
  ['Line byte limit',() => assert.throws(() => parseFile('A|1|1|1'+' '.repeat(506)))],
  ['First 64 valid rows',() => {
    const r = parseFile('x\n'+'A|1|2|3\n'.repeat(66));
    assert.equal(r.points.length,64);
    assert.equal(r.skipped,3);
  }],
  ['Export count limits',() => {
    assert.throws(() => serialize([]));
    assert.throws(() => serialize(Array(65).fill(parsed.points[0])));
  }],
  ['Boundaries and signed zero',() => assert.equal(serialize([checkpoint('É'.repeat(48),-1e6,1e6,'-0',3600)]),'É'.repeat(48)+'|-1000000|1000000|0|3600\n')],
  ['Unsafe labels',() => {
    for (const label of ['', '#comment',';comment','A|B','A\nB','A\u202eB','A\0B','A=B','é'.repeat(49)]) {
      assert.throws(() => checkpoint(label,0,0,0));
    }
  }],
  ['Nonfinite or invalid numbers',() => {
    for (const n of ['',' ','1,2','-','1e400','20meters','0x40','Infinity','NaN',1000001,-1000001]) {
      assert.throws(() => checkpoint('Point',n,2,3));
    }
    assert.throws(() => checkpoint('Point',0,0,0,-3601));
    assert.throws(() => parseFile('slot1=0,1,2,9000','degrees'));
  }],
  ['XY projection preserves scale and ignores Z',() => {
    const sketch = project([checkpoint('a',1,1,1),checkpoint('b',4,5,10)]);
    assert.equal(sketch.distance,5);
    assert.ok(sketch.dots[1].y < sketch.dots[0].y);
    assert.equal((sketch.dots[1].x-sketch.dots[0].x)/(sketch.dots[0].y-sketch.dots[1].y),0.75);
  }],
  ['Coincident points',() => {
    const p = checkpoint('Origin',0,0,0);
    assert.equal(project([p,p]).dots[0].x,270);
    assert.equal(project([p,p]).dots[0].y,127);
  }]
];
for (const [label,run] of tests) {
  try { run(); } catch (error) { console.error(label); throw error; }
}

// Exercise the actual event handlers using a tiny local DOM fixture.
class Element {
  constructor() { this.value=''; this.children=[]; this.disabled=false; this.textContent=''; }
  get value() { return this._value; }
  set value(input) { this._value=String(input); }
  setAttribute(name,value) { this[name]=value; }
  append(child) { this.children.push(child); }
  replaceChildren() { this.children=[]; }
  focus() {}
  click() { if (!this.disabled && this.onclick) this.onclick(); }
}

async function testEditor() {
  const nodes = {};
  for (const [,id] of html.matchAll(/\bid="(\w+)"/g)) nodes[id]=new Element();
  nodes.units.value='skip';
  let download;
  Object.assign(ctx,{
    window:{addEventListener(){}},
    Blob: class { constructor(parts) { this.text=async()=>parts.join(''); } },
    URL:{createObjectURL(blob){download=blob;return 'blob:test';},revokeObjectURL(){}},
    setTimeout:fn=>fn(),
    document:{getElementById:id=>nodes[id],createElement:()=>new Element(),createElementNS:()=>new Element()}
  });
  vm.runInContext(ui,ctx);
  const file = data => ({size:data.length,name:'bookmarks.txt',arrayBuffer:async()=>data});
  const submit = () => nodes.editor.onsubmit({preventDefault(){}});
  const press = (index,action) => nodes.list.children[index].children[3].children[action].click();
  const label = i => nodes.list.children[i].children[1].textContent;
  assert.equal(nodes.save.disabled,true);
  await ctx.loadFile(file(Buffer.from(bookmarks)));
  assert.equal(label(0),'Harbor');
  assert.equal(label(1),'Hôtel');
  press(1,1);
  assert.equal(label(0),'Hôtel');
  press(0,0);
  nodes.name.value='New name';
  submit();
  assert.equal(label(0),'New name');
  press(1,3);
  assert.equal(nodes.list.children.length,1);
  nodes.undo.click();
  assert.equal(nodes.list.children.length,2);
  nodes.clear.click();
  assert.equal(nodes.save.disabled,true);
  nodes.undo.click();
  nodes.name.value='<img onerror=1>';
  nodes.x.value='10'; nodes.y.value='20'; nodes.z.value='30';
  submit();
  assert.equal(nodes.list.children.length,2);
  assert.ok(nodes.error.textContent);
  nodes.name.value='<b>Third</b>';
  submit();
  assert.equal(label(2),'<b>Third</b>');
  await ctx.loadFile(file(Buffer.from([255,254,253])));
  assert.match(nodes.error.textContent,/UTF-8/);
  assert.equal(nodes.list.children.length,3);
  nodes.save.click();
  assert.equal(await download.text(),'New name|1|2|3|0\nHarbor|100.75|-95.2|0|0.27\n<b>Third</b>|10|20|30|0\n');
  console.log(tests.length+' route checks and the editor workflow passed.');
}
testEditor().catch(error=>{console.error(error);process.exitCode=1;});
