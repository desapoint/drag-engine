import {readFile} from 'node:fs/promises';
import assert from 'node:assert/strict';
const bytes = await readFile(new URL('../dist/drag_engine.wasm',import.meta.url));
const {instance:{exports:x}} = await WebAssembly.instantiate(bytes);
const a=(op,id=0)=>x.de_f_action(op,id), s=(k,i=0)=>x.de_f_status(k,i), f=k=>x.de_f_frame(k);
function drive() {
  let gear=false;
  for(let i=0;i<5000 && s(1);i++) {
    const phase=f(0), cmd=phase===0 ? 1 :
      phase===1 && f(1) && !gear ? 2 : phase===2 && f(2)>=f(11) && f(9)<5 ? 2 : 0;
    if(phase===1&&cmd===2) gear=true;
    x.de_f_tick(cmd,1);
  }
  assert.equal(s(1),0,'pass must finish');
  return s(8);
}
x.de_f_new(123);
assert.equal(a(1,1),1);
x.de_f_tick(1,0);x.de_f_tick(2,0);
assert.equal(f(9),1);
for(let i=0;i<100;i++) x.de_f_tick(0,0);
assert.equal(f(0),1,'no red light until movement');
for(let i=0;i<55;i++) x.de_f_tick(0,1);
assert.equal(s(0),5,'moving through the beam before green must foul');
x.de_f_new(123);
assert.equal(a(1,1),1);assert.equal(drive(),1);
assert.equal(s(18),42);assert.equal(s(20,2),88);
assert.equal(a(1,3),1);assert.equal(drive(),1);
assert.equal(s(23),3);const removed=s(24,0);
assert.equal(a(9,removed),1);assert.equal(s(23),2);
assert.equal(a(2),0,'pending reward must be resolved');
assert.equal(a(10),1);assert.equal(s(23),3);
assert(![0,1,2].map(i=>s(24,i)).includes(removed));
const selected=s(24,0);
assert.equal(s(60),0);
const forecast=[s(61,selected),s(62,selected),s(63,selected)];
assert(forecast[0]<s(36),'forecast must include the card effect');
assert.equal(s(60),0,'preview must not apply the effect');
assert.equal(a(8,selected),1);assert.equal(s(23),0);
assert.equal(s(60),selected);
assert.deepEqual([s(36),s(35),s(37)],forecast,'forecast must match installed reward');
assert.equal(a(6,2),1);assert.equal(s(29,2),16);
for(let i=0;i<8;i++) assert.equal(a(5),1);
assert.equal(s(21,2),1);assert.equal(a(7,2),1);assert.equal(s(20,2),100);
assert.equal(s(21,2),0);assert.equal(a(7,2),0);
x.de_f_new(123);
assert.equal(s(25),3);assert.equal(s(26),1);
assert.equal(a(2),1);assert.equal(a(5),0);
const placements=[];
for(let i=0;i<3;i++){assert.equal(a(3),1);placements.push(drive());}
assert.deepEqual(placements,[1,2,1]);assert.equal(s(0),4);
const samples=variant=>{
  x.de_audio_civic(48000,variant);
  x.de_audio_update(4500,0.8,0,1,0);
  const ptr=x.de_audio_block(1536);
  return Array.from(new Float32Array(x.memory.buffer,ptr,1536));
};
const first=samples(0), second=samples(1);
assert(first.some(n=>n!==0));assert.notDeepEqual(first,second);
console.log('F WASM: beam, route, wear, draft, order, recovery, 2/3 championship and A/B PCM verified.');
x.de_f_new(120);
let shelf=()=>[0,1,2,3].map(i=>s(38,i));
const starting=shelf();
assert.equal(a(13,2),0,'starter cannot afford the performance car');
assert.equal(s(18),24);
assert.equal(a(1,1),1);assert.equal(drive(),1);
assert.equal(s(35),1);assert(s(37)>s(36),'wear slows current estimate but keeps rank');
const rotated=shelf();
assert(starting.filter((id,i)=>id!==rotated[i]).length<=1);
for(let i=0;i<6;i++) assert.equal(a(5),1);
const carSlot=shelf().indexOf(6);
assert(carSlot>=0);
const price=s(39,carSlot), balance=s(18);
assert.equal(a(13,carSlot),1);
assert.equal(s(18),balance-price);assert.equal(a(13,carSlot),0);
const stockHealth=s(20,2), stockET=s(36);
assert.equal(a(14,1),1);
assert.equal(s(20,2),100);assert(s(36)<stockET);
assert.equal(a(14,0),1);assert.equal(s(20,2),stockHealth);
const beforeRefresh=shelf();
assert.equal(a(12),1);
assert(beforeRefresh.filter((id,i)=>id!==shelf()[i]).length<=1);
x.de_f_new(120);
assert.equal(a(6,4),1);assert.equal(a(11),1);assert.equal(a(11),1);
assert.equal(a(2),1);assert.equal(a(15,4),0,'pit service only between heats');
assert.equal(a(3),1);assert.equal(drive(),1);assert.equal(s(43),1);
assert.equal(a(15,0),0,'no engine overhaul in the pit window');
assert.equal(a(15,4),1);assert.equal(s(20,4),100);assert.equal(s(21,4),0);
assert.equal(a(15,4),0);assert.equal(a(5),0);
console.log('F WASM: gradual market, car purchase, wear-independent rank, mounted condition and pit window verified.');
function collectF(seed=123,route=0) {
  x.de_f_new(seed);assert.equal(a(16),0);
  for(const id of [1,2].slice(0,route)){assert.equal(a(1,id),1);assert.equal(drive(),1);}
  assert.equal(a(2,2),0,'F car must not enter E');
  assert.equal(a(2,1),1);
  for(let i=0;i<3;i++){assert.equal(a(3),1);drive();}
  assert.equal(s(46),1);
  const snapshot=[s(18),s(19),s(20,2),s(25),s(26),s(40)];
  assert.equal(a(16),1);
  assert.deepEqual([s(18),s(19),s(20,2),s(25),s(26),s(40)],snapshot);
  assert.equal(s(44),2);assert.equal(s(5),0);assert.equal(s(2),1);
  assert.equal(a(1,1),0,'old tree is closed');
  assert.equal(a(16),0,'cannot revisit or regenerate the tree');
  const next=[s(3,0),s(47)];
  const displayedTree=()=>[s(3,0),s(47),
    ...Array.from({length:20},(_,i)=>[s(64,i),s(65,i)]),
    ...Array.from({length:80},(_,i)=>s(66,i))];
  const graph=displayedTree();
  assert.equal(a(11),1);
  assert.deepEqual(displayedTree(),graph,'displayed tree does not change with time');
  assert.equal(a(1,next[0]),1);assert.equal(drive(),1);
  return graph;
}
// The legacy generator has four ID buckets; matching first/rival IDs
// does not guarantee identical reward ordering or edges. Check the
// entire graph, deterministic replay, and actual path/seed diversity.
assert.notDeepEqual(collectF(123),collectF(123,1),'distinct histories can share IDs but change the full displayed graph');
const transitionSeeds=[6,95,120,123];
const transitions=transitionSeeds.map(seed=>[collectF(seed),collectF(seed,2)]);
for(const [i,seed] of transitionSeeds.entries())
  assert.deepEqual(transitions[i],[collectF(seed),collectF(seed,2)],'same seed and route reproduce the E transition');
assert(transitions.some(([direct,viaTree])=>JSON.stringify(direct)!==JSON.stringify(viaTree)),'path affects E generation for at least one tested seed');
assert(new Set(transitions.map(([direct])=>JSON.stringify(direct))).size>=2,'different seeds produce distinct E trees');
x.de_f_new(120);
const slot=[0,1,2,3].find(i=>s(38,i)===6);
assert.notEqual(slot,undefined);
for(let i=0;i<6;i++)assert.equal(a(5),1);
assert.equal(a(13,slot),1);assert.equal(a(14,1),1);assert.equal(s(35),2);
assert.equal(a(2,1),0,'E car must not enter F');
assert.equal(a(2,2),1,'E entry can skip F');
const e=[];
for(let i=0;i<3;i++){assert.equal(a(3),1);e.push(drive());}
assert.deepEqual(e,[1,2,1]);assert.equal(s(46),2);assert.equal(a(16),1);assert.equal(s(137),2);assert.equal(a(16),0);
console.log('F/E: qualifying opens a frozen new tree, preserves the run, and allows direct E entry with a qualifying car.');
assert.equal(x.de_f_configure(123,3,0),0);
const times=[], rivals=[];
for(let difficulty=0;difficulty<3;difficulty++){
  assert.equal(x.de_f_configure(123,difficulty,3),1);
  assert.equal(s(52),difficulty);assert.equal(s(53),3);
  assert.equal(a(1,1),1);
  x.de_f_tick(1,1);x.de_f_tick(2,1);
  assert.equal(f(9),0,'assist cannot select first before the light');
  let held=false;
  for(let i=0;i<5000&&s(1);i++){
    if(f(0)===2&&f(9)>1)held=true;
    x.de_f_tick(0,1);
  }
  assert.equal(s(1),0);assert(held,'auto shift should work without shift button');
  assert.equal(f(13),0);
  times.push(f(7));rivals.push(f(14));
}
assert.deepEqual(times,[times[0],times[0],times[0]]);
assert(Math.abs(rivals[0]/rivals[1]-1.08)<0.001);
assert(Math.abs(rivals[2]/rivals[1]-0.92)<0.001);
console.log('F/E save settings: validated presets and independent automatic launch/shift path.');
x.de_f_new(123);assert.equal(a(1,1),1);x.de_f_tick(1,0);
const lights=new Set();
for(let i=0;i<500&&!f(1);i++){lights.add(f(15));x.de_f_tick(0,0);}
assert.deepEqual([...lights],[0,1,2,3]);
assert.equal(f(15),0);assert.equal(f(1),1);
console.log('Start tree: three sequential ambers and green derived from the Rust race clock.');

// Extra branches are enforced by the game, not only drawn in the browser.
for(const [fork,allowed,wrong] of [[2,101,102],[3,102,101]]){
  x.de_f_new(123);
  assert.equal(s(48),5);
  assert.deepEqual(Array.from({length:5},(_,i)=>s(49,i)),[1,2,3,3,3]);
  assert.equal(a(1,1),1);assert.equal(drive(),1);
  assert.equal(a(1,fork),1);assert.equal(drive(),1);
  if(s(23))assert.equal(a(8,s(24,0)),1);
  assert.equal(s(54,1),fork);
  assert.equal(s(2),2);assert([s(3,0),s(3,1)].includes(allowed));
  assert([s(3,0),s(3,1)].includes(4),'Legacy branch remains playable');
  assert.equal(a(1,wrong),0,'Unlinked branch cannot be entered');
  assert.equal(a(1,allowed),1);assert.equal(drive(),1);
}
console.log('Seven-column route preserves the old paths and enforces distinct new branches.');

const graph=()=>({widths:Array.from({length:5},(_,i)=>s(49,i)),
  links:Array.from({length:64},(_,i)=>s(66,i)),
  nodes:Array.from({length:20},(_,i)=>[s(64,i),s(65,i)])});
assert.equal(x.de_f_configure_route(6,1,0,3),0,'unknown route models are invalid');
assert.equal(x.de_f_configure_route(6,1,0,2),1);
assert.equal(s(67),2);
const map6=graph();
assert.deepEqual(map6.widths,[1,4,3,2,1]);
assert.equal(a(1,1),1);assert.equal(drive(),1);assert.equal(s(2),4);
const forced=Array.from({length:4},(_,j)=>j).find(j=>map6.links.slice(16+j*4,20+j*4).filter(Boolean).length===1);
assert(forced!==undefined);
const forcedId=s(3,forced);
assert.equal(a(1,forcedId),1);assert.equal(drive(),1);
if(s(23))assert.equal(a(8,s(24,0)),1);
assert.equal(s(2),1);
const other=map6.nodes.slice(8,11).map(([id])=>id).find(id=>id!==s(3,0));
assert.equal(a(1,other),0,'engine must reject the other race in a multi-node stage');
assert.deepEqual(graph(),map6,'racing does not regenerate the visible tree');
assert.equal(x.de_f_configure_route(3,1,0,2),1);
assert.notDeepEqual(graph(),map6);
assert.equal(x.de_f_configure_route(6,1,0,2),1);
assert.deepEqual(graph(),map6);
assert.equal(a(2,1),1);
for(let i=0;i<3;i++){assert.equal(a(3),1);drive();}
assert.equal(s(46),1);assert.equal(a(16),1);assert.equal(s(67),2);assert.equal(s(44),2);
assert.notDeepEqual(graph(),map6);
assert.equal(a(1,1),0);
console.log('Seeded route v2: four choices, forced follow-up, replay stability, and F→E generation verified.');

// Actual complete seeded route, optional challenge, rival, automatic
// next-tree handoff. Same input events must recreate the fresh map.
function playLoop(seed){
  assert.equal(x.de_f_configure_route(seed,0,3,2),1);
  assert.equal(x.de_f_reward_model(2),1);
  assert.equal(x.de_f_launch_model(3),1);
  const graph=()=>[s(47),...Array.from({length:20},(_,i)=>[s(64,i),s(65,i)]),...Array.from({length:80},(_,i)=>s(66,i))];
  let challenges=0;
  const original=graph();
  for(let stage=0;stage<5;stage++){
    const options=Array.from({length:s(2)},(_,i)=>[s(3,i),s(4,i)]);
    const [id,kind]=options.find(n=>n[1]===3)||options.find(n=>n[1]===2)||options[0];
    const cash=s(18);
    assert.equal(a(1,id),1);
    assert.equal(drive(),1);
    assert.deepEqual(graph(),original,'map never changes mid-tree');
    if(kind===3){
      challenges++;
      assert.equal(s(7),3);
      assert.equal(s(18),cash+s(136),'challenge pays credits once');
      assert.equal(s(23),3,'challenge also offers cards');
      assert.equal(a(1,id),0,'reward cannot be collected by replaying the node');
    }
    if(s(23)){
      const cards=Array.from({length:s(23)},(_,i)=>s(24,i));
      assert.equal(a(8,cards.find(c=>[9,10,11].includes(c))||cards[0]),1);
    }
    if(s(20,2)<35){
      if(s(69))assert.equal(a(19),1);
      else if(a(6,2)){assert.equal(a(11),1);assert.equal(a(11),1);assert.equal(a(7,2),1);}
    }
  }
  assert.equal(challenges,1,'seed 6 includes a challenge');
  const old=s(47),cash=s(18),rep=s(17),draft=[s(25),s(26)],wear=s(20,2);
  assert.equal(s(6),1);
  assert.equal(a(1,old),1);assert.equal(drive(),4);
  assert.equal(s(135),2);assert.equal(s(44),1);assert.equal(s(5),0);
  assert.notEqual(s(47),old);assert.equal(s(2),1);assert.equal(s(6),0);
  assert.equal(s(18),cash+25);assert.equal(s(17),rep);
  assert.deepEqual([s(25),s(26)],draft);assert(s(20,2)<wear);
  const fresh=graph();assert.notDeepEqual(fresh,original);
  assert.equal(a(11),1);assert.deepEqual(graph(),fresh);
  assert.equal(a(1,old),0);
  assert.equal(a(1,s(3)),1);
  assert.equal(drive(),1,'new tree is playable');
  return fresh;
}
assert.deepEqual(playLoop(6),playLoop(6));
console.log('Seeded challenge pays cash and cards; rival opens a new playable tree with deterministic state.');
// Across many seeds, no challenge is forced by the incoming route.
let withChallenge=0;
for(let seed=0;seed<300;seed++){
  assert.equal(x.de_f_configure_route(seed,0,3,2),1);
  let n=0;
  for(let stage=1;stage<5;stage++)for(let i=0;i<s(49,stage);i++)if(s(65,stage*4+i)===3){
    n++;
    for(let p=0;p<s(49,stage-1);p++)if(s(66,(stage-1)*16+p*4+i)){
      assert(Array.from({length:s(49,stage)},(_,j)=>j).some(j=>j!==i&&s(66,(stage-1)*16+p*4+j)&&s(65,stage*4+j)!==3),'challenge must have normal alternative');
    }
  }
  assert(n<=1);
  withChallenge+=n;
}
assert(withChallenge>40&&withChallenge<150);
console.log('Optional challenge distribution: '+withChallenge+'/300 seeded trees.');

// Rank selector allows only a lower rank. Auto cannot instantly switch
// or reroll; the next actual rival victory determines which rank to open.
x.de_f_configure_route(6,0,3,2);x.de_f_reward_model(2);x.de_f_launch_model(3);
assert.equal(a(33,2),0,'locked rank unavailable');
assert.equal(a(33,1),0,'starting rank is not manually selectable');
assert.equal(a(1,s(3)),1);assert.equal(drive(),1);
const snapshotRoute=()=>[s(44),s(135),s(47),s(5),s(17),...Array.from({length:20},(_,i)=>[s(64,i),s(65,i)]),...Array.from({length:80},(_,i)=>s(66,i))];
const fBefore=snapshotRoute();
assert.equal(a(2,1),1);assert.equal(a(33,0),0,'cannot change rank in championship');
for(let i=0;i<3;i++){assert.equal(a(3),1);drive();}
assert.equal(s(46),1);assert.equal(a(16),1);
assert.equal(s(44),2);assert.equal(s(137),2);assert.equal(s(138),0);
const shared=[s(18),s(19),s(20,2),s(25),s(26),s(46)];
assert.equal(a(33,1),1);const fRoute=snapshotRoute();
assert.deepEqual(fRoute.map((v,i)=>i===4?fBefore[i]:v),fBefore,'F tree and completed nodes survive promotion');
assert.equal(fRoute[4],fBefore[4]+35,'championship reputation remains with its rank');
assert.equal(a(33,2),0,'cannot force highest unlocked rank');
assert.deepEqual(snapshotRoute(),fRoute,'rejected selection leaves the map unchanged');
assert.deepEqual([s(18),s(19),s(20,2),s(25),s(26),s(46)],shared);
assert.equal(a(33,3),0,'unimplemented rank unavailable');
assert.equal(a(33,0),1);assert.deepEqual(snapshotRoute(),fRoute);
assert.equal(s(138),0);
console.log('Lower-rank selector preserves the route and shared garage; highest rank cannot be forced and Auto does not reroll.');
