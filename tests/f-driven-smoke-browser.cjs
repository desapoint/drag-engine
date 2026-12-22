const assert=require('node:assert/strict'),{pathToFileURL}=require('node:url'),{resolve}=require('node:path');
const {advanceDrivenWheelSpin,newRaceSuspension,drivenContactPoints,wheelAnglesForTravel}=require('../web/f-sprites.js');
const manifest=require('../web/civic-sprite/manifest.json');
const rect={left:400,top:510,width:481.5,height:178.5};
assert.deepEqual(drivenContactPoints(manifest,rect),[{axle:1,x:787,y:683.5}]);
assert.deepEqual(drivenContactPoints({...manifest,drivenAxles:[true,false]},rect),[{axle:0,x:478,y:682.5}]);
assert.equal(drivenContactPoints({...manifest,drivenAxles:[true,true]},rect).length,2);
assert.equal(drivenContactPoints({...manifest,drivenAxles:[false,false]},rect).length,0);
const s=newRaceSuspension();for(let i=0;i<15;i++)advanceDrivenWheelSpin(s,2,.6,1/120);
const rolling=wheelAnglesForTravel(manifest,2,0),fwd=wheelAnglesForTravel(manifest,2,s.spinTravel);
assert.equal(rolling[0],fwd[0]);assert.notEqual(rolling[1],fwd[1]);
const rwd=wheelAnglesForTravel({...manifest,drivenAxles:[true,false]},2,s.spinTravel);
assert.notEqual(rolling[0],rwd[0]);assert.equal(rolling[1],rwd[1]);
const awd=wheelAnglesForTravel({...manifest,drivenAxles:[true,true]},2,s.spinTravel);
assert.notEqual(rolling[0],awd[0]);assert.notEqual(rolling[1],awd[1]);
let before=s.spinTravel;advanceDrivenWheelSpin(s,10,0,1/120);assert.equal(before,s.spinTravel,'no snap when spin ends');

(async()=>{const {chromium}=require('playwright'),b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH});
try{
 const p=await b.newPage({viewport:{width:1920,height:1080},offline:true});
 const errors=[];p.on('pageerror',e=>errors.push(e.message));
 await p.addInitScript(()=>{
  let pending=[],clock=1;requestAnimationFrame=f=>(pending.push(f),pending.length);
  window.step=n=>{for(let i=0;i<n;i++){const callbacks=pending;pending=[];clock+=1000/120;for(const f of callbacks)f(clock)}};
  const proto=CanvasRenderingContext2D.prototype,draw=proto.drawImage,tr=proto.translate,rot=proto.rotate;
  const axles=new WeakMap();
  window.tractionDraw={puffs:[],rot:[[],[]]};
  proto.translate=function(x,y){if(this.canvas.parentElement?.id==='player')axles.set(this,x===156?0:x===774?1:-1);return tr.call(this,x,y)};
  proto.rotate=function(a){const i=axles.get(this);if(i>=0){tractionDraw.rot[i].push(a);axles.set(this,-1)}return rot.call(this,a)};
  proto.drawImage=function(...args){
    if(this.canvas.id==='tire-smoke'&&args.length===5){
      const c=document.querySelector('#player canvas').getBoundingClientRect(),l=document.getElementById('lanes').getBoundingClientRect();
      tractionDraw.puffs.push({x:(args[1]+args[3]/2)*2,y:(args[2]+args[4]/2)*2,front:c.left-l.left+c.width*774/963,rear:c.left-l.left+c.width*156/963,contact:c.top-l.top+c.height*347/357});
    }
    return draw.apply(this,args)
  };
 });
 const q=s=>p.locator(s);
 await p.goto(pathToFileURL(resolve(__dirname,'../dist/Drag-Engine-F-Offline.html')).href);
 await q('#open-create:enabled').click();await q('#save-name').fill('Driven smoke');await q('#create-seed').fill('6');await q('#create-start').click();await q('#primary-nav [data-view=map]').click();
 await q('[data-race-id="1"]').click();await q('#stage-dialog').waitFor();await q('body.civic-art-ready').waitFor();await q('#shift').click();
 await p.keyboard.down('w');await p.evaluate(()=>{for(let i=0;i<600&&document.getElementById('start-tree').dataset.signal!=='green';i++)step(1)});
 assert.equal(await q('#start-tree').getAttribute('data-signal'),'green');
 assert.equal(await p.evaluate(()=>tractionDraw.puffs.length),0,'no smoke while neutral at the line');
 await p.keyboard.press('e');await p.evaluate(()=>{for(let i=0;i<100&&!tractionDraw.puffs.length;i++)step(1)});
 const first=await p.evaluate(()=>tractionDraw.puffs[0]);
 assert(first&&Math.abs(first.x-first.front)<10&&Math.abs(first.y-first.contact)<8,JSON.stringify(first));
 assert(Math.abs(first.x-first.rear)>250,'smoke does not start behind the rear wheel');
 await p.evaluate(()=>step(14));
 if(process.env.DRAG_SMOKE_PNG)await p.screenshot({path:process.env.DRAG_SMOKE_PNG});
 const rot=await p.evaluate(()=>tractionDraw.rot.map(a=>a.slice(-3)));
 assert.equal(rot[0][1],0);assert.equal(rot[1][1],0);
 assert.equal(rot[0][0],rot[0][2],'rear wheel and rotor share angle');
 assert.equal(rot[1][0],rot[1][2],'front wheel and rotor share angle');
 assert.notEqual(rot[0][0],rot[1][0],'driven front wheel has excess spin');
 await p.keyboard.up('w');
 await p.evaluate(()=>step(150));assert.equal(await q('#tire-smoke').getAttribute('data-active'),'false','smoke dissipates after releasing throttle');
 // The render paths use the same manifest for different driven axles.
 const contacts=await p.evaluate(()=>{const m=window.dragCivicAssets.manifest,r=document.querySelector('#player canvas').getBoundingClientRect();const old=m.drivenAxles;const results=[];for(const mask of [[true,false],[true,true],[false,true]]){m.drivenAxles=mask;results.push(window.dragCivicRaceMotion.contacts(r).map(c=>c.axle))}m.drivenAxles=old;return results;});
 assert.deepEqual(contacts,[[0],[0,1],[1]]);
 assert.deepEqual(errors,[]);console.log('Actual FWD launch: smoke at front contact, independently rotating driven wheel, fixed calipers; RWD/AWD contact fixtures verified.');
}finally{await b.close()}})().catch(e=>{console.error(e);process.exit(1)})
