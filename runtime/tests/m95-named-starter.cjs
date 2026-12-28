// Current (not legacy) named starter through real compiled mobile UI.
// Seed 450's second offered car is the used 2016 Cruze L 6MT, ID 59.
const {chromium}=require('playwright'),{pathToFileURL}=require('node:url'),path=require('node:path'),fs=require('node:fs'),assert=require('node:assert/strict');
const [file,out,requested]=process.argv.slice(2);const mazda=requested==="mazda";const seed=mazda?400:450;const model=mazda?8:59;if(!file||!out)throw Error('Usage: m95-named-starter.cjs offline.html output');fs.mkdirSync(out,{recursive:true});
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined,args:['--no-sandbox','--enable-unsafe-swiftshader','--use-angle=swiftshader','--enable-webgl']});
try{
const W=780,H=360,s=H/1080,x0=(W-1920*s)/2;
const p=await b.newPage({viewport:{width:W,height:H},deviceScaleFactor:2,hasTouch:true,isMobile:true,offline:true});
const errors=[];p.on('pageerror',e=>errors.push(e.message));
await p.addInitScript(()=>Object.defineProperty(navigator,'getGamepads',{value:()=>[],configurable:true}));
const url=pathToFileURL(path.resolve(file)).href;
const waitBoot=async()=>{await p.waitForFunction(()=>!document.getElementById('boot'),null,{timeout:60000});await p.waitForFunction(()=>{const c=document.getElementById('game'),r=c.getBoundingClientRect();return c.width===Math.round(r.width*devicePixelRatio)&&c.height===Math.round(r.height*devicePixelRatio)},null,{timeout:15000});await p.waitForTimeout(1300);};
const tap=async(x,y,ms=800)=>{await p.touchscreen.tap(x0+x*s,y*s);await p.waitForTimeout(ms)};
const wide=async(x,y,ms=800)=>{await p.touchscreen.tap(x*W/1920,y*H/1080);await p.waitForTimeout(ms)};
const save=()=>p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0]);
const shot=n=>p.screenshot({path:path.join(out,n+'.png')});
await p.goto(url);await waitBoot();assert((await p.evaluate(()=>navigator.maxTouchPoints))>0);
await tap(350,690);await wide(290,810);await p.keyboard.press('Control+a');await p.keyboard.insertText(String(seed));await p.waitForTimeout(500);
await wide(210,884,900);await wide(250,205+(mazda?3:1)*121+57,900);await shot('named-offer-selected');await wide(1690,1010,900);await wide(1145,672,1300);
const initial=[{Action:[102,0]},{Action:[104,0]}];let v=await save();
assert.equal(v.seed,seed);assert.equal(v.rules_version,30);assert.equal(v.economy_version,1);assert.equal(v.starter_model,model);assert.deepEqual(v.events,initial);await shot('named-garage');
await p.reload();await waitBoot();assert.deepEqual(await save(),v,'Exact fresh named slot persists across browser reload');
await tap(350,750);await tap(350,310,1200);await shot('named-garage-loaded');
// All tabs must route to distinct workspaces, not just move the highlight.
const digest=async(page,w,h)=>require('node:crypto').createHash('sha256').update(await page.screenshot({clip:{x:Math.round(68*w/1920),y:Math.round(193*h/1080),width:Math.round(640*w/1920),height:Math.round(145*h/1080)}})).digest('hex');
const verifyTabs=async(page,w,h,touch)=>{
  const hashes=new Set(),sx=w/1920,sy=h/1080;
  const click=async(x,y)=>{if(touch)await page.touchscreen.tap(x*sx,y*sy);else await page.mouse.click(x*sx,y*sy);await page.waitForTimeout(850);};
  const choose=async(i)=>{if(touch&&i>=7){await click(1320,125);await click(1320,171+(i-7)*34);}else await click(68+(touch?157:103)*i+(touch?76.5:50),125);};
  for(const i of [0,1,2,4,5,6,7,8,9,10]){
    await choose(i);const hsh=await digest(page,w,h);assert(!hashes.has(hsh),`Tab ${i} did not open its own workspace (${touch?'touch':'mouse'})`);hashes.add(hsh);
    await page.screenshot({path:path.join(out,`garage-${touch?'touch':'mouse'}-tab-${i}.png`)});
  }
  await choose(3);assert(!hashes.has(await digest(page,w,h)),'Dyno should open a distinct workspace');
  await choose(0);assert.equal(await digest(page,w,h),[...hashes][0],'Returning to overview must restore the actual screen');
};
await verifyTabs(p,W,H,true);
assert.deepEqual(await save(),v,'Browsing garage tabs changes no journal or vehicle.');
if(mazda){
  // Factory swatch is an explicit click, persisted on this vehicle only, and
  // reset returns to the original approved art without a physics event.
  await wide(458,125);await wide(1570,346);let painted=await save();assert.equal(Object.keys(painted.platform_paint??{}).length,1);assert.deepEqual(painted.events,initial);
  await p.reload();await waitBoot();assert.deepEqual(await save(),painted);
  await tap(350,750);await tap(350,310,1200);await wide(458,125);
  const carDigest=async()=>require('node:crypto').createHash('sha256').update(await p.screenshot({clip:{x:95,y:130,width:322,height:108}})).digest('hex');
  const paintedDigest=await carDigest();await shot('named-painted-after-reload');
  await wide(1560,278);assert.deepEqual(await save(),v);
  // A saved reset is not sufficient: prove the renderer remains responsive and
  // actually presents changed body pixels; previously this frame froze.
  let resetDigest=await carDigest();for(let n=0;n<10&&resetDigest===paintedDigest;n++){await p.waitForTimeout(300);resetDigest=await carDigest();}
  await shot('named-reset-rendered');assert.notEqual(resetDigest,paintedDigest,'Paint reset must redraw the car, not just update storage');
  assert.deepEqual(errors,[],'No renderer exception after paint reset');
}
// Finish the mobile interaction in its own active browser page before opening desktop.
await shot('named-before-map');await wide(655,49);await shot('named-map');await wide(448,572,1100);await shot('named-after-race-tap');
await p.waitForFunction(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0].events.at(-1)?.Action?.[0]===1,null,{timeout:30000});
const garageSave=v;v=await save();assert.equal(v.starter_model,model);assert.equal(v.events.length,3);assert.deepEqual(v.events.slice(0,2),initial);assert.equal(v.events[2].Action[0],1);await shot('named-staging');
assert.deepEqual(errors,[]);await p.close();
if(mazda){
  // Keyboard/mouse desktop uses the same game core and actual saved starter.
  const q=await b.newPage({viewport:{width:1920,height:1080},offline:true});
  q.on('pageerror',e=>errors.push(e.message));
  await q.addInitScript(slot=>localStorage.setItem('drag-runtime-preview-v1',JSON.stringify([slot])),garageSave);
  await q.goto(url);await q.waitForFunction(()=>!document.getElementById('boot'),null,{timeout:60000});await q.waitForTimeout(1300);
  await q.mouse.click(350,750);await q.waitForTimeout(850);await q.mouse.click(350,310);await q.waitForTimeout(1300);await verifyTabs(q,1920,1080,false);
  assert.deepEqual(await q.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0]),garageSave);await q.close();
}
assert.deepEqual(errors,[]);console.log('Actual S24 named starter creation, exact current journal, reload and race entry passed.');
}finally{await b.close()}})().catch(e=>{console.error(e);process.exit(1)});
