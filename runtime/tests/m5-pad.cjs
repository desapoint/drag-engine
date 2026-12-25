const {chromium}=require('playwright');const {pathToFileURL}=require('node:url');const path=require('node:path');const fs=require('node:fs');const assert=require('node:assert/strict');
const [file,destination]=process.argv.slice(2);if(!file||!destination)throw Error('Usage: node m5-pad.cjs offline.html screenshot-directory');fs.mkdirSync(destination,{recursive:true});
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined,args:['--no-sandbox','--enable-unsafe-swiftshader','--use-angle=swiftshader','--enable-webgl']});try{const p=await b.newPage({viewport:{width:1920,height:1080},deviceScaleFactor:1,offline:true});const errors=[];p.on('pageerror',e=>{errors.push(e.message);console.log('ERROR',e.message)});
await p.addInitScript(()=>{localStorage.setItem('drag-runtime-preview-v1',JSON.stringify([{rules_version:29,name:'Controller 450',seed:450,difficulty:1,assists:0,events:[]}]));window.fixturePad={connected:true,mapping:'standard',buttons:Array.from({length:17},()=>({pressed:false,value:0})),axes:[0,0,0,0]};window.fixturePadPolls=0;Object.defineProperty(navigator,'getGamepads',{value:()=>{window.fixturePadPolls++;return [window.fixturePad,null,null,null]},configurable:true});});
const wait=ms=>p.waitForTimeout(ms);
// Software-rendered CI can miss a fixed-duration press between frames.
// Require real gamepad polls during both the pressed and released phases.
const sampled=async(change,arg,ms=360)=>{const before=await p.evaluate(change,arg);await wait(ms);await p.waitForFunction(n=>window.fixturePadPolls>=n+2,before,{timeout:30000});};
const push=async(i,ms=360)=>{await sampled(i=>{fixturePad.buttons[i]={pressed:true,value:1};return fixturePadPolls},i,ms);await sampled(i=>{fixturePad.buttons[i]={pressed:false,value:0};return fixturePadPolls},i,ms)};
const pedal=async(v)=>sampled(v=>{fixturePad.buttons[7]={pressed:v>.06,value:v};return fixturePadPolls},v,150);
const shot=async n=>p.screenshot({path:path.join(destination,n+'.png')});
await p.goto(pathToFileURL(path.resolve(file)).href);await p.waitForFunction(()=>!document.getElementById('boot'));await wait(1800);
// Navigate to load, open seeded save, then move focus from the new
// Progression shortcut to Carte. Keep the entire path controller-only.
await push(13);await push(13);await shot('pad-title-focus');await push(0);await wait(500);await shot('pad-slots');
// First direction establishes focus on Actives; second moves to the actual save row.
await push(13);await push(13);await shot('pad-save-focus');await push(0);await wait(700);await shot('pad-garage');await push(15);await push(15);await shot('pad-garage-map-focus');await push(0);await wait(700);await shot('pad-map');
await push(13);await shot('pad-map-focus');await pedal(.85);await push(0);try{await p.waitForFunction(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))?.[0]?.events?.[0]?.Action?.[0]===1,null,{timeout:30000});}catch(e){await shot('pad-race-entry-timeout');throw e;}await shot('pad-stage');
// Active race ticks are persisted at checkpoints, not necessarily on the
// next frame. Keep the physical input sequence short and assert the journal
// after the actual B/pause action, rather than waiting on storage mid-pass.
await push(0);await wait(550);await pedal(0);await wait(500);await pedal(.734);await wait(1100);await push(5,300);await wait(600);await pedal(0);await push(1);await wait(1000);await shot('pad-after');
const events=await p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0].events);console.log(JSON.stringify(events));assert(events.some(e=>e.Action?.[0]===1),'Controller must choose a real race');let ticks=events.filter(e=>e.Ticks).map(e=>e.Ticks);assert(ticks.length>0);assert.equal(ticks[0][1],1,'A stages');assert.equal(ticks[0][2],0,'Held trigger cannot leak into stage');assert(ticks.some(t=>t[2]===73),'Analog trigger quantizes to 73%');assert(ticks.some(t=>t[1]===2),'RB issues shift command');assert.equal(errors.length,0);
console.log('Controller-only menu/map and race input verified through standard API fixture.');
}finally{await b.close()}})().catch(e=>{console.error(e);process.exit(1)});

