import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {execFileSync} from 'node:child_process';
const module=await WebAssembly.compile(await readFile(new URL('../dist/drag_engine.wasm',import.meta.url)));
const open=()=>new WebAssembly.Instance(module).exports;
const snapshot=x=>Array.from({length:21},(_,i)=>x.de_frame(i));
const save=x=> new TextDecoder().decode(Uint8Array.from({length:x.de_save_len()},(_,i)=>x.de_save_byte(i)));
const load=(x,raw)=>{x.de_load_reset();for(const c of new TextEncoder().encode(raw))x.de_load_byte(c);return x.de_load();};
function pass(x) {
  x.de_step(1);
  let ticks=0;
  for(let i=0;i<11000&&x.de_career(0)===0;i++){
    const p=x.de_frame(1),r=x.de_frame(3);
    let action=0;
    if(p===1 && x.de_frame(2) && ++ticks===15)action=2;
    if(p===2 && x.de_frame(13)<6 && r>=7100*.858)action=3;
    x.de_step(action);
  }
  assert.notEqual(x.de_career(0),0);
}
const x=open(),y=open();
x.de_new(123,0);y.de_new(123,0);pass(x);pass(y);
assert.deepEqual(snapshot(x),snapshot(y));assert.equal(x.de_frame(16),1);assert.equal(x.de_frame(18),5);
const native=process.argv[2];
if(native){
  const expected=Number(execFileSync(native,['check'],{encoding:'utf8'}).match(/([\d.]+) s/)[1]);
  assert.ok(Math.abs(x.de_frame(10)-expected)<0.01,'Native and WASM timing agree');
}
const saved = save(x), offer=x.de_offer(0);
assert.ok(load(y,saved));assert.equal(y.de_offer(0),offer);assert.equal(y.de_career(0),1);
assert.equal(x.de_reward(1),1);assert.equal(x.de_draft(0),0);assert.equal(x.de_career(1),1);
while(x.de_career(1)<3){pass(x);assert.equal(x.de_frame(16),1);assert.equal(x.de_draft(0),1);}
assert.equal(x.de_career(0),4);
const fork=save(x);assert.ok(load(y,fork));assert.equal(y.de_career(0),4);
assert.equal(x.de_fork(0),1);assert.equal(y.de_fork(1),1);assert.notEqual(x.de_frame(20),y.de_frame(20));
x.de_step(1);x.de_step(2);assert.equal(x.de_frame(17),1);assert.equal(x.de_career(0),2);
const chips=x.de_career(2);assert.equal(x.de_spend(),1);assert.equal(x.de_continue(),1);
assert.equal(x.de_career(1),0);assert.equal(x.de_career(2),chips-20);assert.equal(x.de_career(5),1);
assert.equal(x.de_detail(2,0,0),Math.fround(.018));assert.equal(load(x,'bad'),0);
const d=open();d.de_audio_init(48000,1);let p=d.de_audio_block(128);
assert.ok(new Float32Array(d.memory.buffer,p,128).every(v=>v===0));
d.de_audio_update(1500,.7,0,1,3);
p=d.de_audio_block(128);let wave=[...new Float32Array(d.memory.buffer,p,128)];
assert.ok(wave.some(v=>v!==0)&&wave.every(v=>Number.isFinite(v)&&Math.abs(v)<=1));
console.log('WASM smoke passed: deterministic opener, native timing check when supplied, save/draft/fork/loss/reset/spend and audio PCM');
