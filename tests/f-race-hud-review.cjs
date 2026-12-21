const {chromium}=require('playwright');
const assert=require('node:assert/strict');
const {pathToFileURL}=require('node:url'),{resolve}=require('node:path'),{readFileSync}=require('node:fs');
(async()=>{
const browser=await chromium.launch({executablePath:process.env.CHROMIUM_PATH,args:['--autoplay-policy=no-user-gesture-required']});
try{
const page=await browser.newPage({viewport:{width:1920,height:1080},deviceScaleFactor:1,offline:true});
page.setDefaultTimeout(12000);
const errors=[];page.on('pageerror',e=>errors.push(e.message));
await page.addInitScript(()=>{
  const probe=window.reviewAudio={frames:[]};
  window.AudioWorkletNode=class extends AudioWorkletNode {
    constructor(...a){super(...a);const send=this.port.postMessage.bind(this.port);
      this.port.postMessage=m=>{if(m.frame)probe.frames.push(m.frame);send(m);};}
  };
  let fn,t=1;window.requestAnimationFrame=f=>{fn=f;return 1;};
  window.step=n=>{for(let i=0;i<n;i++){const cb=fn;fn=null;cb?.(t+=1000/120);}};
});
const url=pathToFileURL(resolve(__dirname,'../dist/Drag-Engine-F-Offline.html')).href;
const q=s=>page.locator(s);
await page.goto(url);await q('#open-create:enabled').click();await q('#save-name').fill('HUD review');
await q('#create-save summary').click();await q('#create-seed').fill('6');await q('#create-start').click();
await q('[data-race-id="1"]').click();
await q('#stage-dialog').waitFor();
await q('body.civic-art-ready').waitFor();
await q('#shift').click();await page.evaluate(()=>step(4));
await q('#stage-dialog').waitFor({state:'hidden'});
await page.evaluate(()=>step(4));
assert.equal(await q('#tire-smoke').getAttribute('data-active'),null,'not smoking while standing neutral');
const bounds=await page.evaluate(()=>{
  const get=id=>document.getElementById(id).getBoundingClientRect();
  const car=get('player'),tree=get('start-tree'),line=get('track-start'),back=get('race-back');
  const axle=car.left+car.width*774/963;
  // The near contact is at the lower end of the skewed start stripe.
  const nearLine=line.right-(line.height-3)*Math.tan(10*Math.PI/180);
  return {gap:nearLine-axle,treeHeight:tree.height,treeBottom:tree.bottom,playerGround:car.bottom,
    backTop:back.top,progress:get('progress-player').height,screenScroll:document.documentElement.scrollHeight};
});
assert(bounds.gap>16&&bounds.gap<55,JSON.stringify(bounds));
assert(bounds.treeHeight>220&&bounds.treeBottom<bounds.playerGround&&bounds.backTop>=7&&bounds.progress>=4,JSON.stringify(bounds));
assert(bounds.screenScroll<=1081);
const dressing=()=>page.evaluate(()=>{
  const get=id=>document.getElementById(id).getBoundingClientRect();
  const a=get('player'),b=get('rival'),tree=get('start-tree'),pad=get('tree-ground');
  const center=r=>r.left+r.width/2;
  const p=get('progress-player'),r=get('progress-rival'),gear=get('gear');
  return {sameCenters:Math.abs(center(a)-center(get('player-ground')))<1&&Math.abs(center(b)-center(get('rival-ground')))<1,
    planted:Math.abs(center(tree)-center(pad))<2&&Math.abs(tree.bottom-(pad.top+pad.height/2))<3,
    ratio:b.width/a.width,bottomBar:p.top>r.top,width:p.width,gearY:gear.top/innerHeight,
    marks:Array.from(document.querySelectorAll('#rubber-start i'),e=>[e.style.cssText,e.getBoundingClientRect().left]),
    barrier:document.querySelector('.track-barrier').getBoundingClientRect().bottom,
    camera:[...['--road-scroll','--horizon-scroll','--stands-scroll','--barrier-scroll','--strip-ppm'].map(k=>parseFloat(document.getElementById('lanes').style.getPropertyValue(k)))],
    opponentWorld:parseFloat(document.getElementById('rival').style.getPropertyValue('--world'))};
});
const stage=await dressing();
assert(stage.sameCenters&&stage.planted&&stage.bottomBar&&stage.width===0&&stage.gearY>.87&&stage.barrier>420,JSON.stringify(stage));
assert(Math.abs(stage.ratio-.88)<.002);
assert(stage.marks.some(x=>x[1]>25),'at least one of these marks should start on screen');
assert(await page.evaluate(()=>{
  const tree=document.getElementById('start-tree'),head=tree.querySelector('.tree-head'),anchor=document.getElementById('tree-ground');
  const pos=head.getBoundingClientRect(), island=document.getElementById('tree-island');
  const slab=island.getBoundingClientRect(),car=document.getElementById('player').getBoundingClientRect();
  if(!(slab.left<car.left&&slab.right>pos.right&&slab.top<tree.getBoundingClientRect().bottom&&
       slab.bottom>tree.getBoundingClientRect().bottom&&
       island.style.getPropertyValue('--world')===tree.style.getPropertyValue('--world')))return false;
  const cabinetShadow=getComputedStyle(anchor,'::after'), mastShadow=getComputedStyle(anchor,'::before');
  const deckCast=document.getElementById('island-deck-cast');
  if(!(anchor.nextElementSibling===island&&getComputedStyle(anchor).zIndex===getComputedStyle(island).zIndex&&
       deckCast?.parentElement.getAttribute('clip-path')==='url(#island-deck-clip)'&&
       deckCast.getAttribute('filter')==='url(#island-cast-soft)'))return false;
  const cast=new DOMMatrixReadOnly(cabinetShadow.transform);
  const angle=Math.atan2(cast.b,cast.a)*180/Math.PI;
  return getComputedStyle(head).transform==='none'&&pos.width>=104&&pos.width<=112&&
    Math.abs(angle+18)<.05&&cast.e>60&&cast.f<-20&&
    getComputedStyle(anchor).backgroundImage==='none'&&cabinetShadow.clipPath==='none'&&
    parseFloat(cabinetShadow.filter.slice(5))>parseFloat(mastShadow.filter.slice(5))+3&&
    getComputedStyle(document.querySelector('.track-aggregate')).backgroundImage.startsWith('url(');
}),'A1 uses an enlarged straight cabinet and an anchored shallow cast shadow without an oval below');
assert.equal(await q('.tree-bank .tree-staging i').count(),4);
assert.equal(await q('#distance-end').count(),0);
assert.equal(await q('#distance-label').innerText(),'—');
assert(await q('#distance-label').evaluate(e=>Math.abs(e.getBoundingClientRect().left+e.getBoundingClientRect().width/2-innerWidth/2)<1));
assert(await q('#elapsed').evaluate(e=>Math.abs(e.getBoundingClientRect().left+e.getBoundingClientRect().width/2-innerWidth/2)<1));
const image=process.env.DRAG_REVIEW_PNG;
if(image){
  await page.screenshot({path:image,scale:'css'});
  const png=readFileSync(image);assert.deepEqual([png.readUInt32BE(16),png.readUInt32BE(20)],[1920,1080]);
}
const cockpitBounds=()=>q('#telemetry').evaluate(e=>[e,...e.querySelectorAll('.civic-dash-skin,.dash-cluster,.dial,.dash-center')].map(n=>{
  const r=n.getBoundingClientRect();
  return [r.x,r.y,r.width,r.height];
}));
const stationaryCockpit=await cockpitBounds();
await page.keyboard.down('w');
await page.evaluate(()=>{for(let i=0;i<550&&document.getElementById('start-tree').dataset.signal!=='green';i++)step(1);});
assert.equal(await q('#start-tree').getAttribute('data-signal'),'green');
await page.evaluate(()=>step(48)); // Give the rival a reproducible lead.
await page.keyboard.press('e');await page.evaluate(()=>step(70));
assert.equal(await q('#tire-smoke').getAttribute('data-active'),'true');
assert(await q('#tire-smoke').evaluate(c=>c.getContext('2d').getImageData(0,0,c.width,c.height).data.some((v,i)=>i%4===3&&v>10)));
assert.deepEqual(await cockpitBounds(),stationaryCockpit,'cockpit and gauges stay fixed while accelerating');
assert(await page.evaluate(()=>reviewAudio.frames.some(frame=>frame[2]>.1&&frame[5]>0)),'audio gets tire slip and road speed');
await page.evaluate(()=>step(95));
assert.match(await q('#distance-label').innerText(),/^\+\d+,\d s$/,'a late launch displays a positive same-distance gap');
const moving=await dressing();
assert(moving.sameCenters&&moving.planted&&moving.width>0&&moving.opponentWorld!==stage.opponentWorld);
const [road,horizon,stands,barrier]=moving.camera;
assert(0>horizon&&horizon>stands&&stands>barrier&&barrier>road);
assert.deepEqual(moving.marks.map(x=>x[0]),stage.marks.map(x=>x[0]),'tire dressing stays fixed during a pass');
const readRpm=()=>page.evaluate(()=>Number(document.getElementById('rpm').textContent.replace(/[^0-9]/g,'')));
const rpmAtShift=await page.evaluate(()=>{
  const rpm=()=>Number(document.getElementById('rpm').textContent.replace(/[^0-9]/g,''));
  for(let i=0;i<250 && rpm()<5400;i++) step(1);
  return rpm();
});
assert(rpmAtShift>=5400 && rpmAtShift<5500);
const audioBefore=await page.evaluate(()=>reviewAudio.frames.length);
await page.keyboard.press('e');
await page.evaluate(()=>step(1));
assert.equal(await q('#gear').textContent(),'2');
const initial=await readRpm();
assert(initial<rpmAtShift && initial>rpmAtShift-100,'tach starts to coast instead of jumping');
const curve=await page.evaluate(()=>{
  const angle=()=>parseFloat(document.getElementById('needle-rpm').getAttribute('transform').slice(7));
  const rpm=()=>Number(document.getElementById('rpm').textContent.replace(/[^0-9]/g,''));
  const samples=[];
  for(let i=0;i<34;i++){step(1);samples.push([rpm(),angle()]);}
  return samples;
});
assert(curve.some(([rpm])=>rpm<rpmAtShift-850),'clutch settles to the new gear speed');
assert(curve.every(([rpm,angle])=>Math.abs(angle-(-128+256*rpm/7000))<.2),'needle reads the simulation RPM');
const cutFrames=await page.evaluate(i=>reviewAudio.frames.slice(i).filter(f=>f[1]<.2).map(f=>f[0]),audioBefore);
assert(cutFrames.length>=6 && cutFrames[0]>rpmAtShift-180 && Math.min(...cutFrames)<rpmAtShift-800,
  'the audio worklet receives intermediate revs during the torque cut');
await page.keyboard.up('w');await q('#race-back').click();await q('#map-back').click();
await q('.setup-link').click();
await q('#distance-units').selectOption('miles');
assert.equal(await q('#track-length').textContent(),'¼ mi');
assert.equal(await q('#speed-unit').textContent(),'km/h');
await q('#speed-units').selectOption('mph');
assert.equal(await q('.dial-speed svg text').last().textContent(),'150');
await page.reload();await q('#open-slots:enabled').click();await page.getByRole('button',{name:/HUD review/}).click();
assert.equal(await q('#track-length').textContent(),'¼ mi');
assert.equal(await q('#speed-unit').textContent(),'mph');
const savedMarks=()=>q('#rubber-start i').evaluateAll(ns=>ns.map(e=>e.style.cssText));
assert.deepEqual(await savedMarks(),stage.marks.map(x=>x[0]),'the same pass reloads the same tire marks');
await page.keyboard.press('Escape');await q('#map-back').click();
await q('#open-menu').click();await q('#open-create').click();await q('#save-name').fill('Different road marks');
if(!await q('#create-seed').isVisible())await q('#create-save summary').click();await q('#create-seed').fill('27');await q('#create-start').click();
await q('[data-race-id="1"]').click();
assert.notDeepEqual(await savedMarks(),stage.marks.map(x=>x[0]),'a different seed gets different marks');
assert.deepEqual(errors,[]);
console.log('1080p HUD and fill bars, depth projection, planted shadows, variable tire marks, race feedback, and units verified.');
}finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1)});
