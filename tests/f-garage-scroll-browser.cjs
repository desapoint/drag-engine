const {chromium}=require('playwright'),assert=require('node:assert/strict'),{resolve}=require('node:path'),{pathToFileURL}=require('node:url');
(async()=>{
 const browser=await chromium.launch({executablePath:process.env.CHROMIUM_PATH});
 try{
  const page=await browser.newPage({viewport:{width:1912,height:943},offline:true,reducedMotion:'reduce'}),q=s=>page.locator(s),errors=[];
  page.on('pageerror',e=>errors.push(e.message));
  await page.goto(pathToFileURL(resolve(__dirname,'../dist/Drag-Engine-F-Offline.html')).href);
  await q('#open-create:enabled').click();await q('#save-name').fill('Garage scroll');await q('#create-start').click();
  await q('#map-back').click();await q('#primary-nav [data-view=garage]').click();
  const side=q('#garage-overview .garage-side'),summary=q('.garage-full-stats summary');
  const measure=()=>page.evaluate(()=>{
   const $=s=>document.querySelector(s),bounds=s=>{const r=$(s).getBoundingClientRect();return [r.x,r.y,r.width,r.height];};
   const p=$('#garage-overview'),side=$('#garage-overview .garage-side');
   return {hero:bounds('#garage-overview .garage-hero'),car:bounds('#civic-preview'),footer:bounds('#garage-overview .garage-footer'),tabs:bounds('.garage-tabbar'),
    paneTop:p.scrollTop,paneHeight:p.clientHeight,paneContent:p.scrollHeight,sideTop:side.scrollTop,sideHeight:side.clientHeight,sideContent:side.scrollHeight,docTop:document.scrollingElement.scrollTop};
  });
  for(const viewport of [{width:1912,height:943},{width:1920,height:1080},{width:1280,height:720}]){
   await page.setViewportSize(viewport);
   await side.evaluate(el=>el.scrollTop=0);
   if(await q('.garage-full-stats').getAttribute('open')!==null)await summary.click();
   const closed=await measure();
   await summary.click();
   const opened=await measure();
   for(const prop of ['hero','car','footer','tabs'])assert.deepEqual(opened[prop],closed[prop],prop+' stays in place when expanding');
   assert(opened.sideContent>opened.sideHeight,'details exceed their viewport');
   await side.hover();await page.mouse.wheel(0,4000);
   await page.waitForFunction(()=>{const el=document.querySelector('#garage-overview .garage-side');return el.scrollTop>0;});
   const scrolled=await measure();
   for(const prop of ['hero','car','footer','tabs'])assert.deepEqual(scrolled[prop],closed[prop],prop+' stays in place when scrolling');
   assert.equal(scrolled.paneTop,0);assert.equal(scrolled.docTop,0);
   await side.evaluate(el=>el.scrollTop=el.scrollHeight);
   const bottom=await measure();
   assert(Math.abs(bottom.sideTop+bottom.sideHeight-bottom.sideContent)<=2,'last row reachable');
   assert(bottom.footer[1]+bottom.footer[3]<=viewport.height+1,'footer stays on screen');
   if(process.env.GARAGE_SCROLL_PNG&&viewport.width===1912)await page.screenshot({path:process.env.GARAGE_SCROLL_PNG});
  }
  await page.setViewportSize({width:390,height:844});
  assert.equal(await q('#garage-overview').evaluate(el=>getComputedStyle(el).overflowY),'auto');
  assert(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth));
  assert.deepEqual(errors,[]);
  console.log('Garage details scroll independently at 1912×943, 1920×1080 and 1280×720; narrow layout retains normal scrolling.');
 }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1)});
