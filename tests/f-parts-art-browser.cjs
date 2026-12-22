const {chromium}=require('playwright'),assert=require('node:assert/strict'),{resolve}=require('node:path'),{pathToFileURL}=require('node:url'),{readFileSync}=require('node:fs');
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH});try{
 const p=await b.newPage({viewport:{width:1920,height:1080},offline:true,reducedMotion:'reduce'});
 const errors=[];p.on('pageerror',e=>errors.push(e.message));const q=s=>p.locator(s);
 await p.goto(process.env.DRAG_TEST_URL||pathToFileURL(resolve(__dirname,'../dist/Drag-Engine-F-Offline.html')).href);
 await q('#open-create:enabled').click();await q('#save-name').fill('Artwork check');await q('#create-save summary').click();await q('#create-seed').fill('2');await q('#create-start').click();
 await q('#map-back').click();await q('#primary-nav [data-view=garage]').click();await q('[data-garage-tab=parts]').click();
 const before=await p.evaluate(()=>window.dragSaves.list()[0]);
 const selected=[['installed-0','engine-art'],['installed-1','gearbox-art'],['fitted','clutch-art'],['installed-3','tire-art'],['installed-4','fluid-art'],['installed-6','brake-art']];
 for(const [id,symbol] of selected){
  await q('#inventory-layout [data-part-key="'+id+'"]').click();
  const art=q('#inventory-layout [data-part-art="'+symbol+'"]');
  assert(await art.isVisible());
  const raster=art.locator('img');
  await raster.evaluate(image=>image.decode());
  assert(await raster.evaluate((e,isBrake)=>isBrake?(e.naturalWidth===262&&e.naturalHeight===167):(e.naturalWidth>=300&&e.naturalHeight>=230),symbol==='brake-art'));
  const exact='data:image/webp;base64,'+readFileSync(resolve(__dirname,'../web/parts-art',symbol.replace('-art','')+'.webp'),'base64');
  assert.equal(await raster.getAttribute('src'),exact,'built art matches the approved cutout byte-for-byte');
  assert.match(await q('#inventory-layout [data-part-key="'+id+'"] svg use').getAttribute('href'),/^#pi-/);
  assert(await raster.evaluate(e=>{const r=e.getBoundingClientRect(),p=e.parentElement.getBoundingClientRect();
    return r.width>150&&r.height>100&&r.left>=p.left&&r.right<=p.right&&r.top>=p.top&&r.bottom<=p.bottom;
  }));
  if(process.env.DRAG_ART_DIR)await art.screenshot({path:process.env.DRAG_ART_DIR+'/'+symbol+'.png'});
  if(symbol==='engine-art'&&process.env.DRAG_ART_DIR)await p.screenshot({path:process.env.DRAG_ART_DIR+'/engine-screen.png'});
 }
 assert.deepEqual((await p.evaluate(()=>window.dragSaves.list()[0])).events,before.events,'preview selection does not write game actions');
 await q('#primary-nav [data-view=market]').click();
 for(const row of await q('#market-layout .parts-row').all()){
  await row.click();const art=q('#market-layout .parts-detail .parts-art');assert(await art.isVisible());
  assert(await art.locator('svg use').count()||await art.locator('img').count());
 }
 for(const [w,h] of [[1920,1080],[1280,720],[390,844]]){
  await p.setViewportSize({width:w,height:h});
  assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth&&document.documentElement.scrollHeight<=innerHeight));
 }
 assert.deepEqual(errors,[]);console.log('Real inventory and shop: all six category illustrations, scalable layout and immutable save verified.');
}finally{await b.close()}})().catch(e=>{console.error(e);process.exit(1)})
