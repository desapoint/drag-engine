const {chromium}=require('playwright'),assert=require('node:assert/strict'),fs=require('node:fs'),{pathToFileURL}=require('node:url'),{resolve}=require('node:path');
(async()=>{
const browser=await chromium.launch({executablePath:process.env.CHROMIUM_PATH,args:['--autoplay-policy=no-user-gesture-required']});
try{
 const page=await browser.newPage({viewport:{width:1920,height:1080},deviceScaleFactor:1,offline:true});
 const errors=[];page.on('pageerror',e=>errors.push(e.message));
 await page.addInitScript(()=>{
  let f,t=1;requestAnimationFrame=cb=>(f=cb,1);
  window.step=n=>{for(let i=0;i<n;i++){const cb=f;f=null;cb?.(t+=1000/120);}};
  const frames=window.audioProbe=[];
  window.AudioWorkletNode=class extends AudioWorkletNode{
    constructor(...args){super(...args);const post=this.port.postMessage.bind(this.port);this.port.postMessage=m=>{if(m.frame)frames.push(m.frame);post(m);};}
  };
 });
 const q=s=>page.locator(s),url=process.env.DRAG_FINISH_URL??pathToFileURL(resolve(__dirname,'../dist/Drag-Engine-F-Offline.html')).href;
 async function run(seed,lateSteps=0){
  await page.goto(url);await q('#open-create:enabled').click();await q('#save-name').fill('Finish lane '+seed);
  await q('#create-save summary').click();await q('#create-seed').fill(String(seed));await q('#create-start').click();
  await q('[data-race-id="1"]').click();await q('#stage-dialog').waitFor();await q('body.civic-art-ready').waitFor();
  await q('#shift').click();await page.keyboard.down('w');
  await page.evaluate(delay=>{
    const get=id=>document.getElementById(id);
    for(let i=0;i<550&&get('start-tree').dataset.signal!=='green';i++)step(1);
    step(delay);
    window.dispatchEvent(new KeyboardEvent('keydown',{key:'e',code:'KeyE'}));
    if(delay)step(1850); // Deliberately hold first gear long enough to lose cleanly.
    const section=document.querySelector('[data-screen=race]');
    for(let i=0;i<6800&&section.dataset.active==='true';i++){
      const g=Number(get('gear').textContent);
      if(g>0&&g<5&&Number(get('rpm').textContent.replace(/[^0-9]/g,''))>=5500)
        window.dispatchEvent(new KeyboardEvent('keydown',{key:'e',code:'KeyE'}));
      step(1);
    }
  },lateSteps);
  await page.keyboard.up('w');
 }
 const item=()=>page.evaluate(()=>{
   const el=id=>document.getElementById(id),section=document.querySelector('[data-screen=race]');
   const center=id=>{const r=el(id).getBoundingClientRect();return (r.left+r.right)/2;};
   return {phase:section.dataset.finish,rivalRunoff:section.dataset.rivalRunoff,speed:Number(el('speed').textContent),rpm:Number(el('rpm').textContent),
     elapsed:el('elapsed').textContent,open:el('race-result').open,board:!el('finish-board').hidden,
     align:Math.abs(center('player')-center('finish-board')),car:el('player').getBoundingClientRect().toJSON(),
     boardRect:el('finish-board').getBoundingClientRect().toJSON(),paper:el('result-paper').getBoundingClientRect().toJSON(),
     ppm:el('lanes').style.getPropertyValue('--strip-ppm'),
     width:document.documentElement.scrollWidth,title:el('result-title').textContent,
     boardDigits:[el('finish-player-et').dataset.digits,el('finish-rival-et').dataset.digits]};
 });
 await run(6);
 const checker=await q('#track-finish').evaluate(e=>({width:e.getBoundingClientRect().width,tile:parseFloat(getComputedStyle(e).backgroundSize)}));
 assert(checker.width>=35&&Math.abs(checker.tile-checker.width)<1,'finish stripe uses two large checkers across');
 const cross=await item();assert.equal(cross.phase,'braking');assert(cross.speed>90&&!cross.open,JSON.stringify(cross));
 assert(!cross.board,'board is offscreen at the finish line');
 assert.match(cross.boardDigits[0],/^\d+\.\d{3}$/,'offscreen board already has the player E.T.');
 assert.equal(cross.boardDigits[1],'--.---','rival numbers wait for its own beam');
 await page.evaluate(()=>step(250));
 const slowing=await item();assert(slowing.speed<cross.speed&&slowing.speed>0&&!slowing.open);assert.equal(slowing.elapsed,cross.elapsed);
 await page.evaluate(()=>{for(let i=0;i<3300&&document.querySelector('[data-screen=race]').dataset.finish!=='stopped';i++)step(1);});
 await q('#race-result').waitFor();
 assert.equal(await q('.paper-curl').count(),0,'no separate stray bar overlays the receipt');
 assert.equal((await item()).rivalRunoff,'rolling','receipt is ready while the rival is still braking');
 await page.waitForTimeout(1100);
 const parked=await item();console.log(parked);
 assert.equal(cross.ppm,parked.ppm,'no finish-line zoom or parallax warp');
 assert.deepEqual(cross.car,parked.car,'same camera anchor and scale through the rollout');
 assert.equal(parked.phase,'stopped');assert.equal(parked.speed,0);assert.equal(parked.elapsed,cross.elapsed);
 assert(parked.rpm>=600&&parked.rpm<=1000);assert(parked.board);assert(parked.align<120);
 assert(parked.width<=1920&&parked.paper.left>parked.car.right&&parked.car.top>parked.boardRect.top);
 assert(parked.boardDigits.every(v=>/^\d+\.\d{3}$/.test(v)));assert.equal(await q('#finish-player-et svg').count(),6);
 assert(await q('#result-paper').evaluate(p=>Number.isInteger(Number(p.dataset.edge))));
 assert(await page.evaluate(()=>audioProbe.some(f=>f[4]===0&&f[3]===1&&f[1]===.10&&f[5]>10)));
 if(process.env.DRAG_FINISH_PNG){
  await page.screenshot({path:process.env.DRAG_FINISH_PNG});
  const png=fs.readFileSync(process.env.DRAG_FINISH_PNG);assert.deepEqual([png.readUInt32BE(16),png.readUInt32BE(20)],[1920,1080]);
 }
 const rivalBefore=await q('#rival').boundingBox();
 await page.evaluate(()=>step(75));
 const rivalAfter=await q('#rival').boundingBox();
 assert(rivalAfter.x>rivalBefore.x,'rival keeps moving under the open receipt');
 await q('#result-continue').click();assert(await q('#route-tree').isVisible());
 if(process.env.DRAG_RUNOFF_GARAGE_PNG){
  await q('#map-back').click();await q('#primary-nav [data-view=garage]').click();
  await q('[data-garage-tab=diagnostic]').click();
  const diagnostic=q('[data-brake-thermal]');
  assert.equal(await diagnostic.getAttribute('data-brake-thermal'),'1','successful finish stays warm on garage return');
  await page.screenshot({path:process.env.DRAG_RUNOFF_GARAGE_PNG});
  const bytes=Array.from(fs.readFileSync(resolve(__dirname,'../dist/drag_engine.wasm')));
  const snapshot=()=>page.evaluate(bytes=>{
    const s=window.dragSaves.list().find(s=>s.name==='Finish lane 6');
    const x=new WebAssembly.Instance(new WebAssembly.Module(new Uint8Array(bytes))).exports;
    if(!window.dragSaves.replay(x,s))throw Error('event log failed');
    const count=x.de_f_status(133,0);
    return {heat:x.de_f_status(130,0),count,x:x.de_f_runoff(count*4,0),v:x.de_f_runoff(count*4,1),
        slip:[x.de_f_frame(7),x.de_f_frame(8)],symptom:x.de_f_status(126,0),chassis:x.de_f_status(131,0)};
  },bytes);
  const hot=await snapshot();assert(hot.count>90&&hot.x>195&&hot.x<201&&hot.v===0&&hot.chassis===100);
  await page.reload();await q('#open-slots:enabled').click();await page.getByRole('button',{name:/Finish lane 6/}).click();
  assert.deepEqual(await snapshot(),hot,'reopening reconstructs identical runoff once');
  await q('#map-back').click();await q('#primary-nav [data-view=garage]').click();
  await q('#wait').click();await q('[data-garage-tab=diagnostic]').click();
  assert.equal(await diagnostic.getAttribute('data-brake-thermal'),'0','skip day cools brakes');
  const cooled=await snapshot();assert.deepEqual(cooled,{...hot,heat:0});
 }

 await page.emulateMedia({reducedMotion:'reduce'});await page.setViewportSize({width:390,height:844});
 await run(6,65);
 assert.equal((await item()).phase,'stopped','reduced motion skips camera travel');
 assert(await q('#race-result').isVisible());assert(!(await q('#loss-dialog').isVisible()));
 assert.match(await q('#result-title').textContent(),/perdue/i);
 await q('#result-continue').click();assert(await q('#loss-dialog').isVisible());
 assert.deepEqual(errors,[]);
 console.log('Finish rollout, speed/RPM, board and right-side receipt, victory and loss verified. Garage scenario also checks retained heat, replay and day-wait cooling when enabled.');
}finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1)});
