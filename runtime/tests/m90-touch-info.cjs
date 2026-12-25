// Real Rust runtime with seeded, actual championship qualification witness.
// Modal opening/closing must be presentation-only; confirm commits once.
const {chromium}=require('playwright'),{pathToFileURL}=require('url'),path=require('path'),fs=require('fs'),assert=require('assert/strict');
const [file,out]=process.argv.slice(2);fs.mkdirSync(out,{recursive:true});
(async()=>{
 const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined,args:['--no-sandbox','--enable-unsafe-swiftshader','--use-angle=swiftshader','--enable-webgl']});
 const seed=JSON.parse(fs.readFileSync(path.join(__dirname,'fixtures/full-fe.json')));seed.events=seed.events.slice(0,12);
 try{
 const p=await b.newPage({viewport:{width:780,height:360},deviceScaleFactor:2,hasTouch:true,isMobile:true,offline:true});
 const errors=[];p.on('pageerror',e=>errors.push(e.message));
 await p.addInitScript(s=>{if(!localStorage.getItem('drag-runtime-preview-v1'))localStorage.setItem('drag-runtime-preview-v1',JSON.stringify([s]));window.dynoAudio=[];window.AudioWorkletNode=new Proxy(AudioWorkletNode,{construct(target,args){const node=new target(...args),post=node.port.postMessage.bind(node.port);node.port.postMessage=data=>{if(data.frame)window.dynoAudio.push(data.frame);return post(data)};return node}});},seed);
 await p.goto(pathToFileURL(path.resolve(file)).href);await p.waitForFunction(()=>!document.getElementById('boot'),null,{timeout:60000});await p.waitForTimeout(1400);
 const layout=()=>{let {width:w,height:h}=p.viewportSize(),s=Math.min(w/1920,h/1080),sx=w/h>=1.90?Math.min(w/1920,s*1.5):s;return{w,h,s,sx,dialogY:900-Math.min(176,Math.max(110,44/s))/2};};
 const tap=async(x,y,session=true,ms=500)=>{const {w,h,s,sx}=layout(),xs=session?sx:s;await p.touchscreen.tap((w-1920*xs)/2+x*xs,(h-1080*s)/2+y*s);await p.waitForTimeout(ms)};
 const journal=()=>p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0].events);
 const shot=n=>p.screenshot({path:path.join(out,n+'.png')});
 await tap(350,750,false);await tap(350,310,false,1000);await tap(655,49); 
 let expected=seed.events;
 for(const [i,[width,height]] of [[640,360],[780,360],[800,360],[840,360],[480,360]].entries()){
  await p.setViewportSize({width,height});await p.waitForTimeout(900);
  const {dialogY}=layout();
  // Locked S: info only. Close button occupies center, no action available.
  await tap(1740,148);await shot(`locked-rank-${width}x${height}`);
  assert.deepEqual(await journal(),expected);await tap(960,dialogY,true,1000);assert.deepEqual(await journal(),expected);
  const value=i%2===0?1:0,x=value===1?1164:1836;
  await tap(x,148,true,800);await shot(`rank-preview-${width}x${height}`);
  assert.deepEqual(await journal(),expected,'opening rank preview must not change preference');
  // Tap outside dialog on Garage header: modal must block underlying nav.
  await tap(973,49);assert.deepEqual(await journal(),expected);
  await tap(630,dialogY,true,1000);assert.deepEqual(await journal(),expected,'cancel preserves preference');
  await tap(x,148,true,800);await shot(`rank-preview-before-confirm-${width}x${height}`);await tap(1290,dialogY,true,800);await shot(`rank-after-confirm-${width}x${height}`);expected=[...expected,{Action:[33,value]}];
  assert.deepEqual(await journal(),expected,'confirm applies exactly one permitted rank change');
 }
 // A real measured dyno point is read-only: run the bench to completion
 // with its own physics and select a graph location by raw touch.
 await p.setViewportSize({width:780,height:360});await p.waitForTimeout(1000);
 await tap(973,49);await tap(625,124,1000);
 await tap(970,1019,1000);
 await p.waitForFunction(()=>dynoAudio.some(x=>x[0]>4000),null,{timeout:60000});
 await p.waitForFunction(()=>{const i=dynoAudio.findIndex(x=>x[0]>6800);return i>=0&&dynoAudio.slice(i+1).some(x=>x[0]>=827&&x[0]<=829&&x[5]===0)},null,{timeout:180000});
 await tap(1540,620);await shot('dyno-inspect-touch');
 assert.deepEqual(await journal(),expected,'inspection does not write the campaign');
 // The persistent dialog cannot accidentally start a second bench pull.
 const before=await p.evaluate(()=>dynoAudio.length);await tap(970,1019,900);
 assert(await p.evaluate(i=>dynoAudio.slice(i).every(x=>x[0]<1500),before));
 await tap(960,layout().dialogY);await shot('dyno-inspect-closed');
 assert.deepEqual(await journal(),expected);assert.deepEqual(errors,[]);
 console.log('Touch rank preview/close/confirm across five landscape ratios and real dyno point read-only dialog passed.');
 }finally{await b.close()}
})().catch(e=>{console.error(e);process.exit(1)});
