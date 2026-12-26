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
assert.equal(v.seed,seed);assert.equal(v.starter_model,model);assert.deepEqual(v.events,initial);await shot('named-garage');
await p.reload();await waitBoot();assert.deepEqual(await save(),v,'Exact fresh named slot persists across browser reload');
await tap(350,750);await tap(350,310,1200);await shot('named-garage-loaded');
await wide(655,49);await wide(448,572,1100);
await p.waitForFunction(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0].events.at(-1)?.Action?.[0]===1,null,{timeout:30000});
v=await save();assert.equal(v.starter_model,model);assert.equal(v.events.length,3);assert.deepEqual(v.events.slice(0,2),initial);assert.equal(v.events[2].Action[0],1);await shot('named-staging');
assert.deepEqual(errors,[]);console.log('Actual S24 named starter creation, exact current journal, reload and race entry passed.');
}finally{await b.close()}})().catch(e=>{console.error(e);process.exit(1)});
