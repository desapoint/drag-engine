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

const {units,sampleAtRpm,chartMaximum}=require('../web/f-dyno.js');
assert.equal(units({torque:'lbft'}).torque.label,'lb·pi');
assert(Math.abs(units({power:'kw'}).power.scale-.745699872)<1e-9);
assert.equal(units({boost:'bar'}).boost.label,'bar');
assert.equal(units({torque:'lbft',power:'ps',boost:'kpa'}).power.label,'ch');
assert(Math.abs(units({boost:'kpa'}).boost.scale-6.89475729)<1e-8);
assert.equal(sampleAtRpm([{rpm:1500,nm:100,hp:25},{rpm:1600,nm:110,hp:31}],1550).nm,105);
assert.equal(sampleAtRpm([{rpm:1500,nm:100,hp:25}],1400),null);
assert(chartMaximum(142)>142);
function sweepVersion(version){
 const m=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(path.resolve(__dirname,'../dist/drag_engine.wasm')))).exports;
 assert.equal(m.de_f_configure_route(2,1,0,2),1);
 assert.equal(m.de_f_reward_model(2),1);
 assert.equal(m.de_f_torque_model(version),1);
 const c={redline:m.de_f_dyno(0,0),idle:828,firstSample:1500,reduction:m.de_f_dyno(1,0),wheelTorque:r=>m.de_f_dyno(2,r)};
 const t={...newState(c),phase:'pull'};for(let i=0;i<6000&&t.phase==='pull';i++)stepBench(t,c,1);
 assert.equal(t.phase,'coast');
 assert.equal(m.de_f_status(35,0),1,'free starter remains rank F');
 assert.equal(m.de_f_status(96,0),version);
 assert(t.samples.every(p=>Math.abs(p.nm*p.rpm*2*Math.PI/60/745.699872-p.hp)<1e-7),'power and engine-RPM-referenced torque must satisfy P=Tω');
 return t.samples;
}
const old=sweepVersion(1),modern=sweepVersion(2);
const jump=arr=>Math.max(...arr.slice(1).map((p,i)=>Math.abs(p.nm-arr[i].nm)));
assert(jump(modern)<2&&jump(old)>10,'new model smoothly varies rather than hard jumping between bands');
const tq=modern.reduce((a,b)=>a.nm>b.nm?a:b),hp=modern.reduce((a,b)=>a.hp>b.hp?a:b);
assert(tq.rpm>4000&&tq.rpm<6000&&tq.nm>120&&tq.nm<160);
assert(hp.hp>95&&hp.hp<135);
assert.deepEqual(modern,sweepVersion(2));
console.log('Versioned smooth I4 envelope, equivalent torque and power identity, unit conversions and sample interpolation verified.');

// Exercise actual reward offers, not injected engine values. Verify all three
// engine/gearbox cards yield gradual curves under model 2 and check that the
// previous model can be deliberately changed after already-scored passes.
const model=new WebAssembly.Module(fs.readFileSync(path.resolve(__dirname,'../dist/drag_engine.wasm')));
function rewardRun(seed,version,wanted){
 const x=new WebAssembly.Instance(model).exports;
 assert(x.de_f_configure_route(seed,0,0,2));assert(x.de_f_reward_model(2));assert(x.de_f_torque_model(version));assert(x.de_f_launch_model(3));
 const s=(k,i=0)=>x.de_f_status(k,i),f=k=>x.de_f_frame(k), events=[['m',3]];
 const doAction=(op,arg)=>{assert(x.de_f_action(op,arg));events.push(['a',op,arg]);};
 const acquired=new Set();
 for(let pass=0;pass<5;pass++){
   if(!s(3))break;doAction(1,s(3));let launched=false;
   for(let j=0;j<12000&&s(1);j++){
     let cmd=0;if(!j)cmd=1;else if(!launched&&f(1)){cmd=2;launched=true;}else if(launched&&f(9)>0&&f(9)<5&&f(2)>=5500)cmd=2;
     const e=events.at(-1);if(e[0]==='t'&&e[2]===cmd)e[1]++;else events.push(['t',1,cmd,100]);x.de_f_tick(cmd,1);
   }
   assert.equal(s(8),1);
   if(s(23)){
     const offer=Array.from({length:s(23)},(_,i)=>s(24,i));
     const card=offer.find(c=>wanted.includes(c)&&!acquired.has(c))||offer.find(c=>c===18)||offer[0];
     doAction(8,card);
     if(wanted.includes(card)&&!acquired.has(card)){
       acquired.add(card);
       const redline=x.de_f_dyno(0,0);
       const c={redline,idle:Math.max(600,Math.min(900,redline*.12)),firstSample:1500,reduction:x.de_f_dyno(1,0),wheelTorque:r=>x.de_f_dyno(2,r)};
       const sweep={...newState(c),phase:'pull'};for(let k=0;k<7200&&sweep.phase==='pull';k++)stepBench(sweep,c,1);
       assert.equal(sweep.phase,'coast');
       if(version===2)assert(jump(sweep.samples)<2,'upgraded model has no abrupt jumps: card '+card);
     }
   }
 }
 assert(wanted.every(c=>acquired.has(c)),[seed,version,[...acquired]]);
 return {x,events};
}
rewardRun(1,2,[11,10]);rewardRun(2,2,[9]);
const prior=rewardRun(2,1,[9]);
const et=prior.x.de_f_slip(5,0),credits=prior.x.de_f_status(18,0),clock=prior.x.de_f_status(19,0);
assert(prior.x.de_f_action(26,2),'explicit upgrade is available after a scored legacy pass');
prior.events.push(['a',26,2]);
assert.equal(prior.x.de_f_status(96,0),2);
assert.equal(prior.x.de_f_slip(5,0),et);assert.equal(prior.x.de_f_status(18,0),credits);assert.equal(prior.x.de_f_status(19,0),clock);
assert.equal(prior.x.de_f_action(26,2),0);
const restored=new WebAssembly.Instance(model).exports;restored.de_f_configure_route(2,0,0,2);restored.de_f_reward_model(2);
for(const e of prior.events){if(e[0]==='m')assert(restored.de_f_launch_model(e[1]));else if(e[0]==='a')assert(restored.de_f_action(e[1],e[2]));else for(let i=0;i<e[1];i++)restored.de_f_tick(e[2],e[3]/100)}
assert.equal(restored.de_f_status(96,0),2);assert.equal(restored.de_f_slip(5,0),et);assert.equal(restored.de_f_status(18,0),credits);
console.log('All three engine cards have smooth measured traces; legacy rule opt-in replays and retains old results, credits and calendar.');
