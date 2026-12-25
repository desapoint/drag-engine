// Real UI and canonical saved journals, no manipulation of simulation state.
const {chromium}=require('playwright');const {pathToFileURL}=require('node:url');const path=require('node:path');const fs=require('node:fs');const assert=require('node:assert/strict');
const [file,out]=process.argv.slice(2);if(!file||!out)throw Error('Usage: node m7-edges.cjs offline.html screenshot-directory');fs.mkdirSync(out,{recursive:true});
const url=pathToFileURL(path.resolve(file)).href;
const base=(name,seed,difficulty,assists,events)=>({rules_version:29,name,seed,difficulty,assists,events});
const A=(a,b)=>({Action:[a,b]}),T=(n,c,g)=>({Ticks:[n,c,g]});
const reward=base('Cartes 450',450,0,3,[A(1,1),T(1,1,100),T(2400,0,100),A(1,206),T(1,1,100),T(2396,0,100)]);
(async()=>{
 const browser=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined,args:['--no-sandbox','--enable-unsafe-swiftshader','--use-angle=swiftshader','--enable-webgl']});
 const errors=[];
 async function page(save,pad=false){
  const p=await browser.newPage({viewport:{width:1920,height:1080},deviceScaleFactor:1,offline:true});
  p.on('pageerror',e=>{errors.push(e.message);console.log('ERROR',e.message)});
  await p.addInitScript(({save,pad})=>{
   // Seed once per tab. Re-injecting the original journal on reload would hide
   // a real persistence failure and make the subsequent comparison misleading.
   window.edgeFixtureInjected=false;
   if(!sessionStorage.getItem('drag-edge-fixture-injected')){
    if(!localStorage.getItem('drag-runtime-preview-v1')){localStorage.setItem('drag-runtime-preview-v1',JSON.stringify([save]));window.edgeFixtureInjected=true;}
    sessionStorage.setItem('drag-edge-fixture-injected','1');
   }
   if(pad){window.testPad={connected:true,mapping:'standard',buttons:Array.from({length:17},()=>({pressed:false,value:0})),axes:[0,0,0,0]};window.testPadPolls=0;Object.defineProperty(navigator,'getGamepads',{value:()=>{window.testPadPolls++;return [window.testPad,null,null,null]},configurable:true});}
   else Object.defineProperty(navigator,'getGamepads',{value:()=>[],configurable:true});
  },{save,pad});
  await p.goto(url);await p.waitForFunction(()=>!document.getElementById('boot'),null,{timeout:30000});await p.waitForTimeout(1500);return p;
 }
 const wait=(p,ms=700)=>p.waitForTimeout(ms);
 const {frameClick}=require('./frame-click.cjs');
 const click=(p,x,y,ms=700)=>frameClick(p,700)(x,y,ms);
 const shot=async(p,name)=>{await p.screenshot({path:path.join(out,name+'.png')})};
 const journal=p=>p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0].events);
 const load=async p=>{await click(p,350,750);await click(p,350,310,1000)};
 const last=async(p,expected)=>{await p.waitForFunction(e=>JSON.stringify(JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0].events.at(-1)?.Action)===JSON.stringify(e),expected,{timeout:20000});assert.deepEqual((await journal(p)).at(-1).Action,expected);};
 // Wait for the real rendered continuation control: the receipt rolls out
 // asynchronously and a fixed delay can click before it exists in slow CI.
 const draft=async p=>{await load(p);
  let visible=false;
  for(let i=0;i<100;i++){
   const png=await p.screenshot({clip:{x:1740,y:615,width:4,height:4}});
   visible=await p.evaluate(async b64=>{const a=Uint8Array.from(atob(b64),c=>c.charCodeAt(0));const bm=await createImageBitmap(new Blob([a],{type:'image/png'}));const cn=document.createElement('canvas');cn.width=4;cn.height=4;const c=cn.getContext('2d');c.drawImage(bm,0,0);const v=c.getImageData(0,0,4,4).data;return v[0]>165&&v[1]>180&&v[2]>100&&v[2]<180},png.toString('base64'));
   if(visible)break;
   await wait(p,1000);
  }
  assert(visible,'Receipt continuation is visibly ready');await click(p,1777,610,1300);
 };
 const sampled=async(p,change,arg)=>{const before=await p.evaluate(change,arg);await wait(p,350);await p.waitForFunction(n=>window.testPadPolls>=n+2,before,{timeout:30000});};
 try{
  let p=await page(reward);await draft(p);await p.keyboard.press('3',{delay:200});await wait(p,900);await shot(p,'digit-preview');await p.keyboard.press('Enter',{delay:200});await last(p,[8,7]);await p.close();
  p=await page(reward);await draft(p);
  for(let i=0;i<3;i++){await p.keyboard.press('Tab',{delay:150});await wait(p,650);}
  await shot(p,'tab-reroll');await p.keyboard.press('Enter',{delay:200});await last(p,[10,0]);await p.close();
  p=await page(reward,true);await draft(p);
  await sampled(p,()=>{testPad.axes[0]=.85;return testPadPolls});await sampled(p,()=>{testPad.axes[0]=0;return testPadPolls});await shot(p,'stick-preview');
  await sampled(p,()=>{testPad.buttons[0]={pressed:true,value:1};return testPadPolls});await sampled(p,()=>{testPad.buttons[0]={pressed:false,value:0};return testPadPolls});await last(p,[8,4]);await p.close();

  p=await page(base('Défaite',6,0,0,[A(1,1),T(1,1,100),T(1,2,100)]));await load(p);await shot(p,'loss');await click(p,760,605,1200);assert.deepEqual(await journal(p),require('./current-civic-journal.cjs'));await shot(p,'fresh-run-after-loss');await p.close();

  p=await page(base('Mystère',450,0,3,[A(1,1),T(1,1,100),T(2400,0,100)]));await load(p);await click(p,1250,51);await shot(p,'reachable-mystery');const beforeMystery=await journal(p);await click(p,704,334,1900);await last(p,[34,204]);assert.equal((await journal(p)).length,beforeMystery.length+1,'mystery selected: exactly one canonical claim, no confirmation');await shot(p,'claim');await click(p,960,677,900);await last(p,[34,204]);assert.equal((await journal(p)).length,beforeMystery.length+1,'closing the reveal does not claim again');await p.close();

  p=await page(JSON.parse(fs.readFileSync(path.join(__dirname,'fixtures/pit-kit.json'))));await load(p);await click(p,1380,51);await shot(p,'pit-before');await click(p,250,883);await last(p,[19,0]);await click(p,600,883);await last(p,[15,4]);await shot(p,'pit-after');await p.close();

  p=await page(base('Interruption',450,1,0,[A(1,1)]));await load(p);await click(p,950,660,600);await p.keyboard.down('w');await p.evaluate(()=>new Promise(resolve=>{let n=5;const tick=()=>--n?requestAnimationFrame(tick):resolve();requestAnimationFrame(tick)}));await wait(p,550);await p.keyboard.up('w');await click(p,62,32,850);const checkpoint=await journal(p);assert(checkpoint.some(e=>e.Ticks),'active checkpoint saved on exit');await shot(p,'paused');
  // Verify the durable checkpoint at the reload boundary and again after
  // real UI resume. Keep the original exact prefix assertion; fail at the
  // first boundary that loses data rather than silently reseeding.
  const expand=events=>events.flatMap(e=>e.Ticks?Array.from({length:e.Ticks[0]},()=>[e.Ticks[1],e.Ticks[2]]):[e.Action]);
  const before=expand(checkpoint);
  await wait(p,600);assert.deepEqual(await journal(p),checkpoint,'Paused journal is stable before reload');
  await p.reload();await p.waitForFunction(()=>!document.getElementById('boot'));await wait(p,1500);
  const reloadState=await p.evaluate(()=>({injected:window.edgeFixtureInjected,raw:localStorage.getItem('drag-runtime-preview-v1')}));
  assert.equal(reloadState.injected,false,'Reload must not re-inject original fixture');assert(reloadState.raw,'Journal missing immediately after reload');
  const restored=JSON.parse(reloadState.raw)[0].events;
  assert.deepEqual(expand(restored),before,'Exact checkpoint persisted across reload before UI resume');
  await load(p);await click(p,62,32,850);const postResume=await journal(p);
  // Run-length encoding may extend the final tick record on resumption.
  assert.deepEqual(expand(postResume).slice(0,before.length),before,'Resumed journal preserved the checkpoint');assert(expand(postResume).length>=before.length);await shot(p,'resumed-then-paused');await p.close();
  assert.equal(errors.length,0,errors.join(';'));console.log('Actual UI: digit selection, keyboard tool focus, controller stick/confirm, terminal loss/reset, mystery, pit complete kit and fluid, interrupted pass/reload.');
 }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1)});
