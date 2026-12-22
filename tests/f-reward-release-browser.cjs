const {chromium}=require('playwright'),assert=require('node:assert/strict'),{pathToFileURL}=require('url'),{resolve}=require('path'),fs=require('fs');
(async()=>{
 const browser=await chromium.launch({executablePath:process.env.CHROMIUM_PATH});
 try{
  const page=await browser.newPage({viewport:{width:1920,height:1080},deviceScaleFactor:1,offline:true,reducedMotion:'reduce'});
  const errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.addInitScript(()=>{
   let callbacks=[],t=1;window.requestAnimationFrame=f=>{callbacks.push(f);return callbacks.length;};
   window.advance=n=>{for(let i=0;i<n;i++){const active=callbacks;callbacks=[];t+=1000/120;for(const f of active)f(t);}};
  });
  await page.goto(pathToFileURL(resolve(__dirname,'../dist/Drag-Engine-F-Offline.html')).href);
  const q=s=>page.locator(s);
  await q('#open-create:enabled').click();await q('#save-name').fill('Deuxième souffle');
  await q('#create-seed').fill('2');await q('#create-start').click();await q('#primary-nav [data-view=map]').click();
  async function drive(id){
   await q('[data-race-id="'+id+'"]').click();
   await q('#stage-dialog').waitFor();await q('#shift').click();await page.keyboard.down('w');
   await page.evaluate(()=>{
    const $=id=>document.getElementById(id),race=document.querySelector('[data-screen=race]');
    let launch=false;
    for(let i=0;i<6100&&race.dataset.active==='true';i++){
     if((!launch&&$('lights').dataset.phase==='go')||
       (launch&&Number($('rpm').textContent.replace(/\D/g,''))>=5500&&Number($('gear').textContent)<5)){
        launch=true;window.dispatchEvent(new KeyboardEvent('keydown',{key:'e',code:'KeyE'}));
     }
     window.advance(1);
    }
   });
   await page.keyboard.up('w');await q('#race-result').waitFor();
   assert.match(await q('#result-title').textContent(),/gagnée/);
   await q('#result-continue').click();
  }
  const snap=async path=>{
   if(!path)return;
   await page.screenshot({path,animations:'disabled'});
   const p=fs.readFileSync(path);assert.deepEqual([p.readUInt32BE(16),p.readUInt32BE(20)],[1920,1080]);
  };
  await drive(1);await drive(205);
  await q('#reward-area').waitFor();
  assert.deepEqual(await q('.reward-pick').evaluateAll(e=>e.map(b=>Number(b.dataset.rewardId))),[9,12,18]);
  assert.equal(await q('.reward-card-note,.reward-card-effect').count(),0);
  assert(await q('#preview-stats tbody th[scope=row]').evaluateAll(labels=>labels.every(e=>e.textContent.split(/\s+/).length<=2)));
  assert.doesNotMatch(await q('#preview-stats').textContent(),/¼|60 pi|estimé|secondes/i);
  assert(await q('#preview-stats .worse').count()>0,'negative deltas visible');
  assert(await q('#finish-board').evaluate(b=>Number(getComputedStyle(b).zIndex)<Number(getComputedStyle(document.querySelector('.lane-rival')).zIndex)));
  await q('[data-reward-id="9"]').focus();
  await snap(process.env.DRAG_REWARDS_PNG);
  await q('[data-reward-id="18"]').click();
  await q('#map-back').click();await q('.primary [data-view=garage]').click();
  await q('#garage-repair-kit').waitFor();
  assert.match(await q('#garage-repair-kit').innerText(),/Kits secours · 1/);
  assert.equal(await q('#garage-stats tbody th[scope=row]').count(),15);
  await snap(process.env.DRAG_GARAGE_PNG);
  const before=await q('#budget').textContent();
  await q('#garage-repair-kit button').click();
  assert.equal(await q('#budget').textContent(),before);
  await q('[data-garage-tab=maintenance]').click();
  assert.equal(await q('#parts tbody tr td:nth-child(2)').filter({hasText:'100 %'}).count(),6);
  assert(await q('#garage-repair-kit').isHidden());
  await page.reload();await q('#open-slots:enabled').click();await page.getByRole('button',{name:/Deuxième souffle/}).click();
  assert(await q('[data-screen=garage]').isVisible(),'new reward choices and repair replay successfully');
  assert.deepEqual(errors,[]);
  console.log('Compact cards, before/after, kit, replay, and garage 1080p verified.');
 }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exit(1)});
