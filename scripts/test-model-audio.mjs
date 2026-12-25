import fs from 'node:fs';
import vm from 'node:vm';
import assert from 'node:assert/strict';
const path=process.argv[2]||'target/wasm32-unknown-unknown/release/drag_engine.wasm';
const module=new WebAssembly.Module(fs.readFileSync(path));
const direct=new WebAssembly.Instance(module).exports;
let Processor;
const context={WebAssembly,Float32Array,sampleRate:48000,
 AudioWorkletProcessor:class{constructor(){this.port={onmessage:null};}},
 registerProcessor:(_,ctor)=>Processor=ctor};
vm.createContext(context);
vm.runInContext(fs.readFileSync('web/audio-worklet.js','utf8'),context);
const p=new Processor({processorOptions:{module,model:1,exhaust:0,mix:[0.84,0.83]}});
const frame=[3000,0.8,0,1,0,0,0,0,1];
function readWorklet(){p.port.onmessage({data:{frame}});const all=[];for(let i=0;i<64;i++){let a=new Float32Array(128);assert.equal(p.process([],[[a]]),true);all.push(...a);}return all;}
function readDirect(model,variant,legacy=false){
 if(legacy)direct.de_audio_civic(48000,variant);else direct.de_audio_model(48000,model,variant);
 direct.de_audio_mix(0.84,0.83);direct.de_audio_induction(0,0);direct.de_audio_induction_mix(1);direct.de_audio_update_with_speed(3000,0.8,0,1,0,0);
 const all=[];for(let i=0;i<64;i++){const ptr=direct.de_audio_block(128);all.push(...new Float32Array(direct.memory.buffer,ptr,128));}return all;
}
const civic=readWorklet();assert.deepEqual(civic,readDirect(1,0,true));
for(const model of [8,18,35,43,46,49,52,54,56,58,62,63,66,68,71,1]){
 p.port.onmessage({data:{model,civicExhaust:0}});
 const actual=readWorklet();assert.deepEqual(actual,readDirect(model,0));
 if(model===1)assert.deepEqual(actual,civic);else assert.notDeepEqual(actual,civic);
}
console.log('actual WASM AudioWorklet: model switches match shared renderer; legacy Civic exact');
