// Paid catalogue clutch, install and exact reload through the actual UI.
const {chromium}=require('playwright'),fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict'),{pathToFileURL}=require('node:url');
const [file,out,mode='clutch']=process.argv.slice(2);const flywheel=mode==='flywheel';fs.mkdirSync(out,{recursive:true});
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined,args:['--no-sandbox','--enable-unsafe-swiftshader','--use-angle=swiftshader','--enable-webgl']});
try{
 const fixture=JSON.parse(fs.readFileSync(path.join(__dirname,'fixtures',flywheel?'flywheel-upgrade.json':'clutch-upgrade.json')));
 const start=fixture.events.findIndex(e=>e.Action?.[0]===(flywheel?28:24)&&e.Action?.[1]===(flywheel?29:2));assert(start>0);
 const expected=fixture.events.slice();const save={...fixture,events:expected.slice(0,start)};
 const p=await b.newPage({viewport:{width:1920,height:1080},deviceScaleFactor:1,offline:true});const errors=[];p.on('pageerror',e=>errors.push(e.message));
 // Preserve evidence before WASM can read or write storage. A reload with
 // missing storage is a real test failure, never an opportunity to reseed.
 await p.addInitScript(s=>{
  Object.defineProperty(navigator,'getGamepads',{value:()=>[],configurable:true});
  const key='drag-runtime-preview-v1';
  const initial={href:location.href,origin:location.origin,navigation:performance.getEntriesByType('navigation')[0]?.type,marker:sessionStorage.getItem('clutch-seeded'),raw:localStorage.getItem(key)};
  window.clutchInit={...initial,injected:false};window.clutchFixtureInjected=false;
  if(initial.navigation==='navigate'&&!initial.marker&&initial.raw===null){
   sessionStorage.setItem('clutch-seeded','1');window.clutchFixtureInjected=true;window.clutchInit.injected=true;localStorage.setItem(key,JSON.stringify([s]));
  }
 },save);
 await p.goto(pathToFileURL(path.resolve(file)).href);await p.waitForFunction(()=>!document.getElementById('boot'),null,{timeout:60000});await p.waitForTimeout(1500);
 const click=require('./frame-click.cjs').frameClick(p,1000);
 const journal=()=>p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0].events);
 const shot=n=>p.screenshot({path:path.join(out,n+'.png')});
 await click(350,750);await click(350,310,1600);assert.deepEqual(await journal(),save.events);
 await click(1630,51);await click(195,514);await click(650,flywheel?780:514);await shot(flywheel?'light-flywheel-catalogue':'reinforced-clutch-catalogue');
 await click(1510,905);await shot('order-confirm');await click(775,707);assert.deepEqual(await journal(),expected.slice(0,start+1));
 await click(1530,1008);await click(118,124);await click(400,1018);assert.deepEqual(await journal(),expected.slice(0,start+2));await click(400,1018);assert.deepEqual(await journal(),expected.slice(0,start+3));
 await click(737,124);await click(195,514);await click(650,514);await shot(flywheel?'light-flywheel-spare':'reinforced-clutch-spare');
 await click(1510,900);await shot('fit-confirm');await click(775,707);assert.deepEqual(await journal(),expected);
 const storage=()=>p.evaluate(()=>({href:location.href,origin:location.origin,marker:sessionStorage.getItem('clutch-seeded'),raw:localStorage.getItem('drag-runtime-preview-v1'),init:window.clutchInit}));
 const beforeReload=await storage();
 assert.equal(beforeReload.marker,'1');
 assert.notEqual(beforeReload.raw,null);assert.deepEqual(JSON.parse(beforeReload.raw)[0].events,expected);
 const evidence={beforeReload};
 try{
  await p.reload();await p.waitForFunction(()=>!document.getElementById('boot'),null,{timeout:60000});await p.waitForTimeout(1500);
  evidence.afterReload=await storage();
  const actual=evidence.afterReload,initial=actual.init;
  assert.equal(await p.evaluate(()=>window.clutchFixtureInjected),false);
  assert.equal(initial.injected,false,'Reload must never inject an initial fixture');
  assert.equal(initial.navigation,'reload');
  assert.equal(initial.href,beforeReload.href);assert.equal(initial.origin,beforeReload.origin);
  assert.equal(initial.marker,beforeReload.marker,'Browser session marker lost before WASM boot');
  assert.notEqual(initial.raw,null,'Browser journal missing before WASM boot');
  assert.deepEqual(JSON.parse(initial.raw),JSON.parse(beforeReload.raw),'Journal changed before WASM boot');
  assert.equal(actual.href,beforeReload.href);assert.equal(actual.origin,beforeReload.origin);
  assert.notEqual(actual.raw,null,'Browser journal missing after WASM boot');
  assert.deepEqual(await journal(),expected);
 }catch(e){await shot('reload-failure');throw e;}
 finally{fs.writeFileSync(path.join(out,'reload-storage.json'),JSON.stringify(evidence,null,2));}
 await click(350,750);await click(350,310,1600);await click(737,124);await click(195,514);await shot('clutch-fitted-reload');assert.deepEqual(await journal(),expected);assert.deepEqual(errors,[]);
 console.log('Paid catalogue '+mode+', delivery, fit and exact reload passed.');
}finally{await b.close()}})().catch(e=>{console.error(e);process.exit(1)});
