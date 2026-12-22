const assert=require('node:assert/strict'),{pathToFileURL}=require('node:url'),{resolve}=require('node:path');
const {newRaceSuspension,advanceRaceSuspension}=require('../web/f-sprites.js');

const dt=1/120, s=newRaceSuspension();
let speed=0;
const drive=(acceleration,n)=>{
 for(let i=0;i<n;i++){
  speed=Math.max(0,speed+acceleration*dt);advanceRaceSuspension(s,speed,dt);
 }
};
drive(0,1);drive(6,100);
assert(s.pitch<-.008&&s.pitch>-.024,'longitudinal acceleration raises the nose subtly');
const loaded=s.pitch;
drive(0,42);
assert(Math.abs(s.pitch)<Math.abs(loaded)*.62,'shift cut releases pitch gradually');
drive(5,90);assert(s.pitch<-.008,'chassis reacts again when power comes back');
drive(-5,115);assert(s.pitch>.007,'braking loads the nose');
drive(-5,200);drive(0,240);
assert.deepEqual([s.pitch,s.heave,s.pitchRate,s.heaveRate],[0,0,0,0],'parked rendering returns to the exact static pose');
const resume=newRaceSuspension();advanceRaceSuspension(resume,30,dt);
assert.equal(resume.pitch,0,'resuming a rolling pass has no artificial acceleration spike');
console.log('Race suspension model: load, shift release, braking, exact rest and resuming verified.');

if(process.env.DRAG_SUSPENSION_UNIT_ONLY!=='1')(async()=>{
 const {chromium}=require('playwright');
 const browser=await chromium.launch({executablePath:process.env.CHROMIUM_PATH});
 try{
  const page=await browser.newPage({viewport:{width:1920,height:1080},offline:true});
  const errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.addInitScript(()=>{
   let pending=[],id=0,now=1;
   window.requestAnimationFrame=f=>{pending.push([++id,f]);return id;};
   window.cancelAnimationFrame=n=>{pending=pending.filter(pair=>pair[0]!==n)};
   window.suspensionAdvance=n=>{
    for(let i=0;i<n;i++){
     const frame=pending;pending=[];now+=1000/120;
     for(const [,next] of frame)next(now);
    }
   };
   const p=CanvasRenderingContext2D.prototype,translate=p.translate,rotate=p.rotate;
   const tracks=window.suspensionDraws={player:[],rival:[],axles:new Set()};
   const chassis=new WeakMap();
   p.translate=function(x,y){
    const id=this.canvas.parentElement?.id;
    if(tracks[id] instanceof Array){
     chassis.delete(this);
     if(x===480)chassis.set(this,{id,heave:y-220});
     if(x===156||x===774)tracks.axles.add(id+'/'+x+'/'+y);
    }
    return translate.call(this,x,y);
   };
   p.rotate=function(pitch){
    const marked=chassis.get(this);
    if(marked){tracks[marked.id].push([pitch,marked.heave]);chassis.delete(this);}
    return rotate.call(this,pitch);
   };
  });
  const q=s=>page.locator(s),url=process.env.DRAG_TEST_URL??pathToFileURL(resolve(__dirname,'../dist/Drag-Engine-F-Offline.html')).href;
  async function prepare(name){
   await page.goto(url);
   await q('#open-create:enabled').click();await q('#save-name').fill(name);
   await q('#create-save summary').click();await q('#create-seed').fill('6');await q('#create-start').click();
   await q('[data-race-id="1"]').click();await q('#stage-dialog').waitFor();
   await q('body.civic-art-ready').waitFor();
   await page.evaluate(()=>suspensionAdvance(2));
   assert(await page.evaluate(()=>document.querySelector('#player canvas').toDataURL()===window.dragCivicRouteCar(0).toDataURL()),'initial parked car matches unposed route art pixel for pixel');
   await q('#shift').click();await page.keyboard.down('w');
  }
  async function launch(frames){
   await page.evaluate(count=>{
    const $=id=>document.getElementById(id),key=()=>window.dispatchEvent(new KeyboardEvent('keydown',{key:'e',code:'KeyE'}));
    const race=document.querySelector('[data-screen=race]');
    for(let i=0;i<550&&$('start-tree').dataset.signal!=='green';i++)suspensionAdvance(1);
    if($('start-tree').dataset.signal!=='green')throw Error('The start tree did not reach green.');
    key();
    for(let i=0;i<count&&race.dataset.active==='true';i++){
     const gear=Number($('gear').textContent),rpm=Number($('rpm').textContent.replace(/[^0-9]/g,''));
     if(gear>0&&gear<5&&rpm>=5500)key();
     suspensionAdvance(1);
    }
   },frames);
   await page.keyboard.up('w');
  }
  await prepare('Suspension test');await launch(4200);
  const race=()=>page.evaluate(()=>{const d=window.suspensionDraws;return {player:d.player,rival:d.rival,axles:[...d.axles]};});
  const loaded=await race();
  assert(loaded.player.some(v=>v[0]<-.005)&&loaded.rival.some(v=>v[0]<-.002),'both actual race lanes pitch on acceleration');
  assert.deepEqual(loaded.axles.sort(),['player/156/270','player/774/269','rival/156/270','rival/774/269']);
  const elapsed=await q('#elapsed').textContent(),stripe=()=>document.querySelector('[data-screen=race]').dataset.finish;
  assert.equal(await page.evaluate(stripe),'braking','normal-motion runoff after the stripe');
  await page.evaluate(()=>suspensionAdvance(2900));
  const braking=(await race()).player.slice(loaded.player.length);
  assert(braking.some(v=>v[0]>.004),'actual runoff speed derivative causes nose dive');
  assert.equal(await q('#elapsed').textContent(),elapsed,'presentation does not change scored time');
  assert.equal(await page.evaluate(stripe),'stopped');
  const parked=await q('#player canvas').evaluate(c=>c.toDataURL());
  await page.evaluate(()=>suspensionAdvance(120));
  assert.equal(await q('#player canvas').evaluate(c=>c.toDataURL()),parked,'no stopped-car jitter');
  await page.emulateMedia({reducedMotion:'reduce'});
  await prepare('Reduced suspension test');await launch(340);
  assert.equal((await race()).player.length,0,'reduced motion skips chassis transforms while remaining playable');
  assert.equal((await race()).rival.length,0);
  assert.deepEqual(errors,[]);
  console.log('Offline actual race: planted hubs, separate sprung pose, launch, brake, rest and reduced motion verified.');
 }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1);});
