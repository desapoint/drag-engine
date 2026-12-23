// Actual physical-wheel launch, real tire sound input and exact journal replay.
// A seed-450 active-race prefix is injected once; all race ticks come from UI.
const {chromium}=require('playwright'),fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict'),{pathToFileURL}=require('node:url');
const [file,out]=process.argv.slice(2);fs.mkdirSync(out,{recursive:true});
const fixture=JSON.parse(fs.readFileSync(path.join(__dirname,'fixtures/route-450.json'))),expected=fixture.events.slice(0,3);
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined,args:['--no-sandbox','--enable-unsafe-swiftshader','--use-angle=swiftshader','--enable-webgl']});try{
 const p=await b.newPage({viewport:{width:1920,height:1080},deviceScaleFactor:1,offline:true});const errors=[];p.on('pageerror',e=>errors.push(e.message));
 await p.addInitScript(s=>{
  Object.defineProperty(navigator,'getGamepads',{value:()=>[],configurable:true});window.wheelFrames=[];window.wheelSeeded=false;
  // Keep a separate durable sentinel: file:// reloads may reset sessionStorage.
  if(!localStorage.getItem('m38-seeded')){localStorage.setItem('m38-seeded','1');window.wheelSeeded=true;localStorage.setItem('drag-runtime-preview-v1',JSON.stringify([s]));}
  window.AudioWorkletNode=new Proxy(AudioWorkletNode,{construct(target,args){const n=new target(...args);const post=n.port.postMessage.bind(n.port);n.port.postMessage=d=>{if(d.frame)wheelFrames.push(Array.from(d.frame));return post(d)};return n}});
 },{...fixture,events:expected.slice(0,1)});
 const click=async(x,y,ms=900)=>{await p.mouse.click(x,y,{delay:150});await p.waitForTimeout(ms)};const shot=n=>p.screenshot({path:path.join(out,n+'.png')});
 const journal=()=>p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0].events);
 await p.goto(pathToFileURL(path.resolve(file)).href);await p.waitForFunction(()=>!document.getElementById('boot'),null,{timeout:60000});await p.waitForTimeout(1600);
 await click(350,750);await click(350,310,1600);assert.deepEqual(await journal(),expected.slice(0,1));await shot('staging');
 await p.keyboard.down('w');await p.keyboard.press('e');await p.waitForTimeout(1200);await p.keyboard.press('e');
 await p.waitForFunction(()=>wheelFrames.some(f=>f[2]>0.5&&f[5]>0.3),null,{timeout:120000});await shot('wheelspin');
 await p.waitForFunction(()=>wheelFrames.some(f=>f[2]<0.12&&f[5]>15),null,{timeout:120000});await shot('grip-recovered');
 await p.waitForFunction(e=>{let j=JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0].events;return j.length>e.length||j.length===e.length&&j.at(-1).Ticks?.[0]>=e.at(-1).Ticks[0]},expected,{timeout:240000});
 await p.keyboard.up('w');assert.deepEqual(await journal(),expected);const finishFrame=await p.evaluate(()=>wheelFrames.length);await shot('race-end');
 // Finish playback is the genuine coupled four-wheel shutdown. The audio
 // receives actual decreasing road speed and the decoupled engine's idle.
 await p.waitForFunction(n=>{const a=wheelFrames.slice(n);const moving=a.findIndex(f=>f[5]>5);return moving>=0&&a.slice(moving+1).some(f=>f[5]<0.1&&f[0]>=600&&f[0]<=900)},finishFrame,{timeout:240000});await shot('shutdown-stopped');
 const frames=await p.evaluate(()=>wheelFrames);fs.writeFileSync(path.join(out,'audio-frames.json'),JSON.stringify(frames));assert.deepEqual(await journal(),expected);
 await p.reload();await p.waitForFunction(()=>!document.getElementById('boot'),null,{timeout:60000});await p.waitForTimeout(1500);assert.equal(await p.evaluate(()=>window.wheelSeeded),false,'Reload must never inject the initial fixture');assert.equal(await p.evaluate(()=>localStorage.getItem('m38-seeded')),'1');assert.deepEqual(await journal(),expected);assert.deepEqual(errors,[]);
 console.log('Actual physical launch, tire spin/recovery and continuous braking to idle, exact journal and non-reseeded reload passed.');
}finally{await b.close()}})().catch(e=>{console.error(e);process.exit(1)})
