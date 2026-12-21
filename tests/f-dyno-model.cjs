const assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path');
const {newState,stepBench,coast}=require('../web/f-dyno.js');
const exe=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(path.resolve(__dirname,'../dist/drag_engine.wasm')))).exports;
assert.equal(exe.de_f_configure_route(2,1,0,2),1);
const car={
 redline:exe.de_f_dyno(0,0),idle:828,firstSample:1500,reduction:exe.de_f_dyno(1,0),wheelTorque:r=>exe.de_f_dyno(2,r)
};
const start=()=>({...newState(car),phase:'pull'});
const sweep=start();
// Check signed projected direction and no-slip tangential distance before either
// angle wraps. Dynamics are unchanged; positive roller speed is a magnitude.
const rolling=start();for(let i=0;i<30;i++)stepBench(rolling,car,1);
assert.ok(rolling.wheelAngle>0&&rolling.rollerAngle<0);
assert.ok(Math.abs(rolling.wheelAngle*.285+rolling.rollerAngle*.193)<1e-10);

const mechanics=()=>[sweep.rpm,sweep.rollers,sweep.wheelAngle,sweep.rollerAngle,sweep.load,sweep.pitch,sweep.heave,sweep.wheelNm,sweep.hp];
for(let i=0;i<4000&&sweep.phase==='pull';i++){stepBench(sweep,car,1);assert(mechanics().every(Number.isFinite));}
assert.equal(sweep.phase,'coast');assert.ok(sweep.samples.length>20);
assert.ok(sweep.samples.every((p,i)=>!i||p.rpm>sweep.samples[i-1].rpm));
assert.ok(sweep.samples.some(p=>p.hp>50&&p.nm>100));
assert.ok(sweep.pitch<0&&sweep.rollers>0);
const redline=sweep.rpm,fast=sweep.rollers;
for(let i=0;i<600;i++)stepBench(sweep,car,0);
assert.ok(sweep.rpm<redline&&sweep.rpm>car.idle&&sweep.rollers<fast&&sweep.rollers>0);
function idle(s){for(let i=0;i<6500&&s.phase!=='idle';i++)stepBench(s,car,0);assert.equal(s.phase,'idle');assert.equal(s.rollers,0);assert.equal(s.rpm,car.idle);}
idle(sweep);
const early=start();for(let i=0;i<250;i++)stepBench(early,car,1);assert(early.rollers>0);
coast(early,false);assert.equal(early.phase,'coast');idle(early);
assert.equal(exe.de_f_status(19,0),0,'bench leaves campaign time alone');
console.log('Dyno: live-car torque, shaft output, suspension torque reaction, gradual automatic and manual coast verified.');
