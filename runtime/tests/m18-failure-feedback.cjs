// Actual WASM UI: inject only platform failures, never game state.
const {chromium}=require('playwright');
const {pathToFileURL}=require('node:url');
const path=require('node:path');
const fs=require('node:fs');
const assert=require('node:assert/strict');
const [file,out]=process.argv.slice(2);
if(!file||!out)throw Error('Usage: node m18-failure-feedback.cjs offline.html screenshot-directory');
fs.mkdirSync(out,{recursive:true});
(async()=>{
 const b=await chromium.launch({args:['--no-sandbox','--enable-unsafe-swiftshader','--use-angle=swiftshader','--enable-webgl']});
 try{
  const p=await b.newPage({viewport:{width:1920,height:1080},deviceScaleFactor:1,offline:true});
  const errs=[];p.on('pageerror',e=>errs.push(e.message));
  await p.addInitScript(()=>{
   const key='drag-runtime-preview-v1',write=Storage.prototype.setItem;
   // Headless hosts may deny the physical gamepad udev socket. No pad is connected.
   Object.defineProperty(navigator,"getGamepads",{value:()=>[],configurable:true});
   window.diskFailed=true;window.audioFailed=true;window.audioNodes=0;
   Storage.prototype.setItem=function(k,v){if(k===key&&window.diskFailed)throw new DOMException('Simulated quota failure','QuotaExceededError');return write.call(this,k,v)};
   window.AudioWorkletNode=new Proxy(AudioWorkletNode,{construct(target,args){if(window.audioFailed)throw new Error('Simulated worklet failure');const node=new target(...args);window.audioNodes++;return node}});
  });
  await p.goto(pathToFileURL(path.resolve(file)).href);await p.waitForFunction(()=>!document.getElementById('boot'),null,{timeout:30000});await p.waitForTimeout(1800);
  const click=async(x,y,ms=800)=>{await p.mouse.click(x,y,{delay:150});await p.waitForTimeout(ms)};
  const shot=async name=>p.screenshot({path:path.join(out,name+'.png')});
  const save=()=>p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1')||'[]'));
  const count=async (image,rect,rgb)=>p.evaluate(async({data,rect,rgb})=>{
   const i=new Image();i.src='data:image/png;base64,'+data;await i.decode();const c=document.createElement('canvas');c.width=i.width;c.height=i.height;const g=c.getContext('2d');g.drawImage(i,0,0);const a=g.getImageData(...rect).data;let n=0;for(let j=0;j<a.length;j+=4){if(rgb.every((v,k)=>Math.abs(a[j+k]-v)<4))n++}return n;
  },{data:image.toString('base64'),rect,rgb});
  await click(350,690,900);
  await click(210,884,1000);await require("./starter-flow.cjs").purchaseStarter(click);assert.equal((await save()).length,0);
  const failed=await shot('save-failed');assert((await count(failed,[512,94,896,43],[63,36,29]))>10000,'visible save error panel');
  // Failed purchase rolled back: remain in dealer, retry deliberately.
  await p.evaluate(()=>{window.diskFailed=false});
  await click(1690,1010,900);await click(1145,672,1200);
  await p.waitForFunction(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1')||'[]')[0]?.name==='Sauvegarde 1',null,{timeout:15000});
  await click(1845,51,1000);const settings=await shot('audio-failed');
  assert((await count(settings,[125,560,625,35],[239,179,124]))>20,'visible audio error label');
  await p.evaluate(()=>{window.audioFailed=false});
  await click(1100,970,1000);
  await p.waitForFunction(()=>window.audioNodes===1,null,{timeout:15000});
  const recovered=await shot('recovered');assert((await count(recovered,[512,94,896,43],[63,36,29]))<1000,'save failure cleared');
  assert((await count(recovered,[125,560,625,35],[239,179,124]))<20,'audio failure cleared');
  assert(Number.isInteger((await save())[0].seed));assert.deepEqual((await save())[0].events,require('./current-civic-journal.cjs'));assert.equal(errs.length,0,errs.join(';'));
  console.log('Actual save quota failure + worklet initialization failure displayed and cleared by retry; journal unchanged.');
 }finally{await b.close()}
})().catch(e=>{console.error(e);process.exit(1)});
