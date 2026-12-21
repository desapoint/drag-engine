import {readFile} from 'node:fs/promises';
import assert from 'node:assert/strict';
const bytes=await readFile(new URL('../dist/drag_engine.wasm',import.meta.url));
const x=(await WebAssembly.instantiate(bytes)).instance.exports;
const s=(k,i=0)=>x.de_f_status(k,i),f=x.de_f_frame,a=(k,i=0)=>x.de_f_action(k,i),t=x.de_f_tick;
const stat=(id,key)=>x.de_f_vehicle_stat(id,key);
function drive(op,id=0){
 assert(a(op,id));t(1,1);let launch=false;
 for(let i=0;i<6200&&s(1);i++){
  const phase=f(0),gear=f(9);
  const cmd=phase===1&&!launch&&f(1)?(launch=true,2):phase===2&&gear<5&&f(2)>=5500?2:0;
  t(cmd,1);
 }
 assert.equal(s(1),0);return s(8);
}
function offer(){return Array.from({length:s(23)},(_,i)=>s(24,i));}
function setup(seed=2,model=2){
 assert.equal(x.de_f_configure_route(seed,1,0,2),1);
 assert.equal(x.de_f_reward_model(model),1);
 assert.equal(x.de_f_launch_model(2),1);
 assert.equal(drive(1,1),1);
}
setup();
assert.equal(drive(1,205),1);
assert.deepEqual(offer(),[9,12,18]);
assert(stat(9,1)>stat(0,1),'carto adds usable drive torque');
assert(stat(9,3)>stat(0,3),'carto increases peak wheelspin');
assert(stat(9,10)>stat(0,10),'carto wears the clutch faster');
assert(stat(12,3)<stat(0,3),'launch tires control wheelspin');
assert(stat(12,9)>stat(0,9),'launch tires wear faster');
assert.equal(stat(18,16),1,'kit is banked, not automatically spent');
assert.equal(stat(18,1),stat(0,1),'kit adds no hidden power');
assert.equal(a(8,18),1);
assert.equal(s(69),1);
assert.equal(a(2,1),1,'eligible to enter rank F');
drive(3);
const before=[s(18),s(19),s(43),s(69)];
assert.equal(a(18,3),1,'kit can be spent in the championship pit');
assert.equal(s(20,3),100);
assert.deepEqual([s(18),s(19),s(43),s(69)],[before[0],before[1],before[2],before[3]-1]);
assert.equal(a(18,3),0);
setup();
assert.equal(drive(1,205),1);
const preview=[1,3,10].map(k=>stat(9,k));assert.equal(a(8,9),1);
assert.deepEqual([1,3,10].map(k=>stat(0,k)),preview,'preview matches installed behavior');
assert.equal(a(1,Array.from({length:s(2)},(_,i)=>s(3,i))[0]),1);
assert.equal(a(18,3),0,'no repair while a pass is running');
setup(2,1);
assert.equal(drive(1,205),1);
assert(offer().every(id=>id<9),'old sessions keep the old pool');
assert.equal(stat(0,16),0);
console.log('Perk tradeoffs, real installation, compatibility and free zero-time championship repair verified.');
