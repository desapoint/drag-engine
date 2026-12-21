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

const {fitRig,rigAngles}=require('../web/f-dyno.js');
const sprite=require('../web/civic-sprite/manifest.json');
const geometry={
 short:{width:820,height:320,axles:[153,655],axleY:[238,232],radii:[63,68],tireRadiiMetres:[.272,.303]},
 long:{width:1550,height:395,axles:[236,1286],axleY:[296,288],radii:[82,91],tireRadiiMetres:[.34,.38]},
};
const configs=[
 [{kind:'fwd'},[false,true]], [{kind:'rwd'},[true,false]], [{kind:'awd'},[true,true]],
 [{kind:'4wd',engaged:true},[true,true]], [{kind:'4wd',engaged:false},[true,false]],
 [{kind:'4wd',engaged:false,primary:'front'},[false,true]]
];
for(const shape of Object.values(geometry))for(const [mode,mask] of configs){
 const r=fitRig(shape,mode);
 assert.deepEqual(r.axles.map(a=>Boolean(a.drums)),mask);
 assert(r.x>=130&&r.x+r.width<=970&&r.y>=100&&r.y+r.height<=550);
 const span=r.width*(shape.axles[1]-shape.axles[0])/shape.width;
 assert(Math.abs(r.axles[1].x-r.axles[0].x-span)<1e-9);
 for(const a of r.axles)if(a.drums){
  assert(a.drums[0].x<a.x&&a.drums[1].x>a.x);
  for(const d of a.drums)assert(Math.abs(Math.hypot(d.x-a.x,d.y-a.y)-d.r-a.r)<1e-9);
 }
 const angles=rigAngles(r,.01);
 assert(angles.roller<0);
 for(const [i,a] of r.axles.entries())assert(Math.abs(angles.wheels[i]*a.metres-(a.drums ? .01 : 0))<1e-10);
}
assert.deepEqual(fitRig(sprite,{kind:'rwd'}).axles.map(a=>Boolean(a.drums)),[false,true]); // Active axle metadata wins.
assert.equal(fitRig({...geometry.long,radii:[0,91]},{kind:'awd'}),null);
const repeat=()=>{const s=start();for(let i=0;i<4000&&s.phase==='pull';i++)stepBench(s,car,1);return s.samples;};
assert.deepEqual(repeat(),repeat());
console.log('Rig: short/long wheelbases, unequal tire radii, FWD/RWD/AWD/4×4, tangent contact and equal surface speed verified; repeated pulls match.');
