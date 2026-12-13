// Offline UI and policy checks for the steady-state Auto example.
'use strict';
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const assert = require('node:assert/strict');
const html = fs.readFileSync(path.join(__dirname, '../../tools/auto-budget.html'), 'utf8');
const nodes = Object.fromEntries([...html.matchAll(/ id="(\w+)"/g)].map(m => [
  m[1], {id:m[1],style:{},addEventListener(event,fn){this[event]=fn;}}
]));
const buttons = [...html.matchAll(/data-example="(\d+)"/g)].map(()=>({
  setAttribute(k,v){this[k]=v;}, addEventListener(k,fn){this[k]=fn;}
}));
const ctx=vm.createContext({document:{
  getElementById:id=>nodes[id],querySelectorAll:()=>buttons
}});
for (const match of html.matchAll(/<script>([\s\S]*?)<\/script>/g)) vm.runInContext(match[1],ctx);
assert.equal(nodes.amount.textContent,'125 GiB');
assert.equal(buttons.length,5);
for(const [i,n] of [125,32,32,20,0].entries()){
  buttons[i].click();
  assert.equal(nodes.amount.textContent,n+' GiB');
  assert.equal(buttons[i]['aria-pressed'],'true');
  assert.equal(buttons.filter(b=>b['aria-pressed']==='true').length,1);
}
buttons[3].click();
assert.equal(nodes.trim.textContent,'12 GiB');
nodes.commit.value=8;
nodes.commit.input();
assert.equal(nodes.amount.textContent,'0 GiB');
assert.equal(nodes.capBar.style.width,'0%');
const {budget}=ctx;
assert.equal(budget(128,96,56,0,false).cap,12);
assert.equal(budget(128,96,96,32,true).cap,48);
assert.equal(budget(32,14,60,0,false).cap,0);
assert.equal(budget(32,14,60,0,true).cap,1);
let cases=0;
for(const total of [16,24,32,64,96,128,256,512,1024]){
  for(let free=0;free<=total;free++){
    for(const commit of [8,12,16,56,256,2048]){
      const held=Math.min(125,total-free);
      const b=budget(total,free,commit,held,true);
      assert.ok(Number.isInteger(b.cap) && b.cap>=0 && b.cap<=125);
      assert.ok(b.cap<=Math.max(0,(b.room-b.reserve)/2));
      assert.ok(b.trim>=0 && b.trim<=held);
      if(Math.min(free,commit)<12) assert.equal(b.cap,0);
      cases++;
    }
  }
}
console.log('Auto budget examples, editor interaction and '+cases+' headroom cases passed.');
