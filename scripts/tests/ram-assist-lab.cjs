// Run with Node.js. No packages or game files required.
'use strict';
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const assert = require('node:assert/strict');
const page = fs.readFileSync(path.join(__dirname,'../../tools/ram-assist-lab.html'),'utf8');
const ctx = vm.createContext({});
const [logic, ui] = [...page.matchAll(/<script[^>]*>([\s\S]*?)<\/script>/g)].map(match=>match[1]);
vm.runInContext(logic, ctx);
const {parseLog,summarize,segments,cautions,exportRows,demoRun}=ctx;
const at=(s,t)=>new Date(Date.UTC(2025,0,1,0,0,s)).toISOString()+' INFO '+t;
const frame=(s,n=20,d=900)=>at(s,'times between presents over 100 frames: shortest 4 ms, median 10, 95th percentile 15, 99th '+n+', longest 55')+'\n'+at(s,d+' draws/frame');
const memory=(s,on=true,guard=0)=>at(s,'card memory summary ram_cache='+on+' extra_copy_reserve_mb='+guard+' card_mb=8192 budget_mb=16384 level=0');
const cache=(s,n,h,r)=>at(s,'RAM assist archive stats file_cap_mib=13312 file_used_mib=4000 file_reused_mib='+r+' hits='+h+' requests='+n);
const log=[at(0,'C:\\private\\<script>secret'),at(0,'swap chain: presenting to a window width=3840 height=2160'),
  at(0,'DLSS frame generation: on'),frame(1,22,2),frame(6),memory(7),cache(8,100,10,12),
  frame(11,26),cache(13,140,20,55),frame(16,21)].join('\r\n');
const run=parseLog(log.replace(/median/g,'\x1b[32mmedian\x1b[0m'));
const result=summarize(run,true,0,0);
const splitLog=[frame(0),memory(1,false),frame(5),at(8,'RAM assist selection mode=1'),at(8,'RAM assist archive cache archive_gib=13'),
  frame(10),frame(15),memory(16),frame(20),at(21,'RAM assist selection mode=2'),frame(25),frame(30),memory(31,true,2048),frame(35)].join('\n');
const mixed=parseLog(splitLog);
const parts=segments(mixed);
const checks=[
  ['public page starts empty',()=>assert.match(ui,/const embedded = null;/)],
  ['no network calls',()=>assert.doesNotMatch(page,/fetch\(|XMLHttpRequest|sendBeacon|https?:\/\/|localStorage/)],
  ['no raw strings retained',()=>assert.doesNotMatch(JSON.stringify(run),/secret|script|2025|private/)],
  ['draw filter',()=>assert.equal(result.samples,3)],
  ['filter disabled',()=>assert.equal(summarize(run,false,0,0).frameCount,400)],
  ['range relative to first eligible sample',()=>assert.equal(summarize(run,true,5,1).p99,26)],
  ['empty range',()=>assert.equal(summarize(run,true,20,0),null)],
  ['window percentiles',()=>assert.equal(result.p99,21)],
  ['monotonic counter deltas',()=>assert.equal(result.hit,25)],
  ['reused bytes in MiB',()=>assert.equal(result.reused,43)],
  ['counter reset',()=>assert.equal(summarize(parseLog(log+'\n'+cache(16,120,15,30)),true,0,0).hit,null)],
  ['no archive samples',()=>assert.equal(summarize(parseLog(frame(0)),true,0,0).retained,null)],
  ['peak DXGI usage',()=>assert.equal(result.budgetPct,50)],
  ['mode changes invalidate aggregate',()=>assert.equal(summarize(mixed,true,0,0).mode,'Changed')],
  ['paired menu events, crossing windows removed',()=>assert.equal(parts.map(r=>r.frames.length).join(','),'2,2,2')],
  ['guard active',()=>assert.equal(summarize(parts[2],true,0,0).mode,'Cache + guard')],
  ['different output and generation warnings',()=>assert.match(cautions(result,summarize(demoRun(0),true,0,0)).join(' '),/sizes differ.*only one/)],
  ['invalid log',()=>assert.throws(()=>parseLog('invalid'),/No VODKA/)],
  ['backwards clock',()=>assert.throws(()=>parseLog(frame(5)+'\n'+frame(0)),/overlapping/)],
  ['CSV data restricted to labeled numbers',()=>assert.ok(exportRows([result,null]).trim().split('\r\n').slice(1).every(row=>/^A,[0-9,.]+$/.test(row)))],
  ['guard guidance',()=>assert.match(ctx.guidance(null,summarize(parts[2],true,0,0)),/plain 16/)],
  ['pressure takes priority',()=>assert.match(ctx.guidance({...result,budgetPct:101}),/exceeded/)],
  ['sampled occupancy',()=>assert.equal(result.occupancy,100*4000/13312)],
  ['no automatic upgrade',()=>assert.match(ctx.guidance({...result,occupancy:95}),/repeat misses/)],
  ['demo is labeled',()=>assert.match(ui,/Synthetic demo/)]
];
for (const [name,test] of checks) {
  try {test();} catch(err) {console.error(name);throw err;}
}
console.log(checks.length+' RAM Assist Lab checks passed.');

const guide = fs.readFileSync(path.join(__dirname,'../../tools/second-lap.html'),'utf8');
const model = guide.match(/<script id="model">([\s\S]*?)<\/script>/)[1];
vm.runInContext(model,ctx);
const {simulate} = ctx;
// Matched by route_order_and_admission_tradeoffs in asset_cache.rs.
for(const [preset,route,stride,hits] of [
  [16,'loop',1,0], [16,'return',1,13], [16,'loop',4,11], [16,'switch',4,5],
  [32,'loop',1,20], [32,'switch',1,11], [32,'switch',4,8], [64,'switch',1,20]
]) assert.equal(simulate(20,preset,route,stride).hits,hits);
let cases=0;
for(const size of Array.from({length:160},(_,i)=>i+1)) {
  for(const preset of [16,32,64,128]) {
    for(const route of ['loop','return','switch']) {
      for(const stride of [1,4]) {
        const r=simulate(size,preset,route,stride);
        assert.equal(r.outcome.length,size);
        assert.ok(r.hits>=0 && r.hits<=Math.min(size,preset-3));
        if(route==='return' && stride===1) assert.equal(r.hits,Math.min(size,preset-3));
        if(route!=='switch' && size<=preset-3) assert.equal(r.hits,size);
        cases++;
      }
    }
  }
}
console.log('8 Rust reference results and '+cases+' teaching model combinations passed.');
