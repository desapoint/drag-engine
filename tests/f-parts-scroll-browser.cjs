const {chromium}=require('playwright'),assert=require('node:assert/strict'),{resolve}=require('node:path'),{pathToFileURL}=require('node:url');
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH});
 try{
  const p=await b.newPage({viewport:{width:1280,height:720},offline:true,reducedMotion:'reduce'}),q=s=>p.locator(s),errors=[];
  p.on('pageerror',e=>errors.push(e.message));await p.goto(pathToFileURL(resolve(__dirname,'../dist/Drag-Engine-F-Offline.html')).href);
  await q('#open-create:enabled').click();await q('#save-name').fill('Parts scroll');await q('#create-start').click();
  await q('#map-back').click();await q('#primary-nav [data-view=garage]').click();await q('[data-garage-tab=parts]').click();
  function sizes(root){return q(root+' .parts-detail').evaluate(el=>{
   const b=selector=>{const r=el.querySelector(selector).getBoundingClientRect();return [r.x,r.y,r.width,r.height];},scroll=el.querySelector('.parts-detail-scroll');
   return {header:b('.garage-subhead'),art:b('.parts-art'),image:b('.parts-art img'),outer:el.scrollTop,inner:scroll.scrollTop,innerHeight:scroll.clientHeight,innerContent:scroll.scrollHeight};
  });}
  await q('#inventory-layout [data-part-key="fitted"]').click();const stock=await sizes('#inventory-layout');
  assert(stock.art[3]>=180);
  await q('#inventory-layout [data-part-key="installed-0"]').click();
  assert.equal((await sizes('#inventory-layout')).art[3],stock.art[3],'engine and clutch share illustration height');
  await q('#inventory-layout [data-part-key="fitted"]').click();
  await q('#primary-nav [data-view=market]').click();
  await q('#market-layout [data-part-key="order-current"]').click();
  const market=await sizes('#market-layout');
  assert.deepEqual(market.art.slice(2),stock.art.slice(2),'market and inventory same art size');
  assert.deepEqual(market.image.slice(2),stock.image.slice(2),'same image size');
  assert(market.innerContent>market.innerHeight);
  await q('#market-layout .parts-detail-scroll').hover();await p.mouse.wheel(0,5000);
  await p.waitForFunction(()=>document.querySelector('#market-layout .parts-detail-scroll').scrollTop>0);
  const end=await sizes('#market-layout');
  assert.deepEqual(end.header,market.header);assert.deepEqual(end.art,market.art);assert.equal(end.outer,0);
  await q('#market-layout .parts-detail-scroll').evaluate(el=>el.scrollTop=el.scrollHeight);
  const bottom=await sizes('#market-layout');assert(Math.abs(bottom.inner+bottom.innerHeight-bottom.innerContent)<=2);
  await p.setViewportSize({width:1912,height:943});
  if(process.env.PARTS_PNG)await p.screenshot({path:process.env.PARTS_PNG});
  await p.setViewportSize({width:390,height:844});assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth));
  assert.deepEqual(errors,[]);console.log('Same larger artwork in inventory/market, title and art stay fixed, bottom controls reachable.');
 }finally{await b.close();}
})().catch(e=>{console.error(e);process.exit(1)});
