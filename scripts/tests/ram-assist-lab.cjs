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
const marker=(s,event,elapsed=0,leg=0,count=0,point=0)=>
  at(s,'larp_hle::settings::menu::routes: RAM assist route '+event+' elapsed_ms='+elapsed+
    ' split_ms='+leg+' splits='+count+' checkpoint='+point+' checkpoints=12');
const timedLog=[
  frame(0),cache(1,30,10,40),marker(2,'start'),memory(3),cache(4,40,15,48),
  frame(5,40),frame(10,21),marker(11,'split',9123,9123,1,4)+' name=<b>private</b>',
  frame(15,25),marker(16,'split',14123,5000,2),cache(18,60,20,52),
  frame(20,22),marker(21,'finish',19023,4900,2),frame(25,42),
  marker(26,'start'),marker(28,'reset'),marker(29,'finish',3000,3000),
  marker(31,'start'),frame(35,40,5),frame(40,33),marker(41,'finish',10000,10000),
  marker(42,'start'),frame(45)
].join('\n');
const timed=parseLog(timedLog), [first,second]=timed.routes;
const segment=summarize(timed,true,0,0,first);
function smokeRoutes() {
  // Exercise both selects in the actual UI script without a browser or file upload.
  const dom={};
  for(const [,id] of page.matchAll(/ id="(\w+)"/g)) dom[id]={clientWidth:640,setAttribute(){}};
  dom.play.checked=true;dom.skip.value='0';dom.range.value='0';dom.metric.value='p99';
  const env=vm.createContext({document:{getElementById:id=>dom[id]},window:{addEventListener(){}},timed});
  vm.runInContext(logic,env);
  vm.runInContext(ui,env);
  assert.ok(dom.routeBox0.hidden && dom.routeBox1.hidden && dom.timers.hidden);
  vm.runInContext('runs=[timed,timed];render()',env);
  assert.equal(dom.route0.value,'0');
  assert.match(dom.route1.innerHTML,/Route 2/);
  dom.route0.value='1';dom.route0.onchange();
  dom.route1.value='2';dom.route1.onchange();
  assert.ok(!dom.timers.hidden);
  assert.match(dom.splits.innerHTML,/Point 4/);
  assert.match(dom.splits.innerHTML,/0:19\.023/);
  assert.match(dom.splits.innerHTML,/−0:09\.023/);
  assert.match(dom.routeNote.textContent,/differ/);
  assert.doesNotMatch(dom.splits.innerHTML,/private/);
  assert.equal(vm.runInContext('summaries.map(r=>r.samples).join(",")',env),'3,1');
  dom.route0.value='0';dom.route0.onchange();
  assert.equal(vm.runInContext('summaries[1].p99',env),33);
  dom.clear.onclick();
  assert.ok(dom.routeBox0.hidden && dom.timers.hidden);
}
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
  ['unmarked logs have no route selector',()=>assert.equal(run.routes.length,0)],
  ['reset and unfinished routes ignored',()=>assert.equal(timed.routes.length,2)],
  ['checkpoint numbers only',()=>assert.equal(first.points.map(p=>p.checkpoint).join(','),'4,0')],
  ['marker string privacy',()=>assert.doesNotMatch(JSON.stringify(timed),/private|name=|<b>/)],
  ['manual split duration',()=>assert.equal(first.points[1].leg,5000)],
  ['first crossing window excluded',()=>assert.equal(segment.frames.map(f=>f.time).join(','),'10,15,20')],
  ['draw filter after crossing exclusion',()=>assert.equal(summarize(timed,true,0,0,second).p99,33)],
  ['filter relative to route start',()=>assert.equal(summarize(timed,true,8,1,first).p99,21)],
  ['route memory range',()=>assert.equal(segment.hit,25)],
  ['CSV relative to start marker',()=>assert.match(exportRows([segment,null]),/\r\nA,8\.00,/)],
  ['missing split cannot form a complete run',()=>assert.equal(parseLog([frame(0),marker(1,'start'),marker(3,'finish',2000,1000,1)].join('\n')).routes.length,0)],
  ['incomplete timing coverage leaves timer intact',()=>{const short=parseLog([frame(0),marker(1,'start'),frame(2),marker(3,'finish',2000,2000)].join('\n'));assert.equal(short.routes.length,1);assert.equal(summarize(short,false,0,0,short.routes[0]),null);}],
  ['independent A and B timed selections',smokeRoutes],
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
