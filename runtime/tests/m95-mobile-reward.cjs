// Actual compiled Rust/WASM touchscreen path at S24 DPR. A canonical
// completed legacy race supplies a deterministic draft, not mock UI state.
const { chromium } = require('playwright');
const { pathToFileURL } = require('node:url');
const path = require('node:path'), fs = require('node:fs'), assert = require('node:assert/strict');
const [file,out] = process.argv.slice(2);
if (!file || !out) throw Error('Usage: node m95-mobile-reward.cjs offline.html output');
fs.mkdirSync(out,{recursive:true});
const witness = JSON.parse(fs.readFileSync(path.join(__dirname,'fixtures/route-450.json')));
witness.events = witness.events.slice(0,6);
(async()=>{
 const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined,args:['--no-sandbox','--enable-unsafe-swiftshader','--use-angle=swiftshader','--enable-webgl']});
 try{
  const W=780,H=360,s=H/1080,x0=(W-1920*s)/2;
  const p=await b.newPage({viewport:{width:W,height:H},deviceScaleFactor:2,hasTouch:true,isMobile:true,offline:true});
  const errors=[];p.on('pageerror',e=>errors.push(e.message));
  await p.addInitScript(save=>{
   const navigation=performance.getEntriesByType('navigation')[0]?.type??(performance.navigation?.type===1?'reload':'unknown');
   const marker=sessionStorage.getItem('m95-reward-seeded');
   const before=localStorage.getItem('drag-runtime-preview-v1');
   window.m95RewardInit={navigation,marker,before,injected:false};
   // Never silently restore the synthetic starting witness during reload,
   // even when Chromium loses a file-origin marker or the journal.
   if(navigation!=='reload'&&!marker&&before===null){
    sessionStorage.setItem('m95-reward-seeded','1');
    localStorage.setItem('drag-runtime-preview-v1',JSON.stringify([save]));
    window.m95RewardInit.injected=true;
   }
   Object.defineProperty(navigator,'getGamepads',{value:()=>[],configurable:true});
  },witness);
  const boot=async()=>{
   await p.goto(pathToFileURL(path.resolve(file)).href);
   await p.waitForFunction(()=>!document.getElementById('boot'),null,{timeout:60000});
   await p.waitForFunction(()=>{const c=document.getElementById('game'),r=c.getBoundingClientRect();return c.width===Math.round(r.width*devicePixelRatio)&&c.height===Math.round(r.height*devicePixelRatio)},null,{timeout:15000});
   await p.waitForTimeout(1500);
  };
  const tap=async(x,y,ms=850)=>{await p.touchscreen.tap(x0+x*s,y*s);await p.waitForTimeout(ms)};
  const journal=()=>p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0].events);
  const shot=n=>p.screenshot({path:path.join(out,n+'.png')});
  const storageSnapshot=()=>p.evaluate(()=>({
   navigation:performance.getEntriesByType('navigation')[0]?.type,
   origin:location.origin,
   marker:sessionStorage.getItem('m95-reward-seeded'),
   journal:localStorage.getItem('drag-runtime-preview-v1'),
   init:window.m95RewardInit
  }));
  const evidence={};
  const record=async name=>{evidence[name]=await storageSnapshot();fs.writeFileSync(path.join(out,'reward-reload-storage.json'),JSON.stringify(evidence,null,2));return evidence[name];};
  await boot();const initial=await record('initialBoot');
  assert.equal(initial.init?.injected,true,'Fresh isolated reward fixture seeded exactly once');
  assert((await p.evaluate(()=>navigator.maxTouchPoints))>0);
  await tap(350,750);await tap(350,310,1200);
  assert.deepEqual(await journal(),witness.events);
  let ready=false;
  for(let i=0;i<100;i++){
   const png=await p.screenshot({clip:{x:Math.round(x0+1740*s),y:Math.round(615*s),width:2,height:2}});
   ready=await p.evaluate(async b64=>{const a=Uint8Array.from(atob(b64),c=>c.charCodeAt(0));const bm=await createImageBitmap(new Blob([a],{type:'image/png'}));const c=document.createElement('canvas');c.width=bm.width;c.height=bm.height;const d=c.getContext('2d');d.drawImage(bm,0,0);const v=d.getImageData(0,0,1,1).data;return v[0]>165&&v[1]>180&&v[2]>100&&v[2]<180},png.toString('base64'));
   if(ready)break;await p.waitForTimeout(800);
  }
  assert(ready,'Receipt continuation visibly ready');
  await tap(1777,610,1100);await shot('draft-before');
  assert.deepEqual(await journal(),witness.events);
  // The exact third offer in the seed-450 witness is card ID 7, also
  // established by the independent keyboard selection regression.
  await tap(845,575);await shot('draft-selected');
  assert.deepEqual(await journal(),witness.events,'Card tap only selects'); 
  await tap(633,908,1300);
  const expected=[...witness.events,{Action:[8,7]}];
  await p.waitForFunction(n=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0].events.length===n,expected.length,{timeout:20000});
  assert.deepEqual(await journal(),expected,'Exactly the chosen card is applied once');
  await shot('returned-map');
  const beforeReload=await record('beforeReload');
  assert.deepEqual(JSON.parse(beforeReload.journal)[0].events,expected,'Exact durable reward journal immediately before reload');
  await p.reload();await record('afterReloadNavigation');
  await p.waitForFunction(()=>!document.getElementById('boot'),null,{timeout:60000});await p.waitForTimeout(1500);
  const afterReload=await record('afterReloadBoot');
  assert.equal(afterReload.init?.injected,false,'Reload must never re-inject reward fixture');
  assert.notEqual(afterReload.init.before,null,'Durable reward journal absent before WASM startup on reload');
  assert.deepEqual(JSON.parse(afterReload.init.before)[0].events,expected,'Exact reward journal before WASM startup on reload');
  assert.deepEqual(await journal(),expected,'Reload cannot re-inject or lose reward journal');
  await tap(350,750);await tap(350,310,1000);
  assert.deepEqual(await journal(),expected);assert.deepEqual(errors,[]);
  console.log('Actual S24 touch select + explicit confirm + exact reward replay passed.');
 }finally{await b.close()}
})().catch(e=>{console.error(e);process.exit(1)});
