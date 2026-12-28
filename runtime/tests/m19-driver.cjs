const {seedOnce,reloadChecked}=require('./journal-fixture.cjs');
// Real UI round trip of a completed canonical seed-450 journal, in both
// locked meta modes. No XP is injected; the core must calculate it by replay.
const {chromium}=require('playwright'),{pathToFileURL}=require('node:url'),path=require('node:path'),fs=require('node:fs'),assert=require('node:assert/strict');
const [file,out]=process.argv.slice(2);if(!file||!out)throw Error('Usage: node m19-driver.cjs offline.html screenshot-directory');fs.mkdirSync(out,{recursive:true});const url=pathToFileURL(path.resolve(file)).href;
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined,args:['--enable-unsafe-swiftshader','--use-angle=swiftshader','--enable-webgl']});
try{
  const fresh=await b.newPage({viewport:{width:1920,height:1080},deviceScaleFactor:1,offline:true});
  await fresh.addInitScript(()=>Object.defineProperty(navigator,'getGamepads',{value:()=>[],configurable:true}));
  await fresh.goto(url);await fresh.waitForFunction(()=>!document.getElementById('boot'),null,{timeout:30000});await fresh.waitForTimeout(1800);
  await fresh.mouse.click(350,690,{delay:150});await fresh.waitForTimeout(900);
  await fresh.mouse.click(666,665,{delay:150});await fresh.waitForTimeout(600);
  await fresh.screenshot({path:path.join(out,'new-save-meta.png')});await fresh.mouse.click(210,884,{delay:150});await fresh.waitForTimeout(800);await require('./starter-flow.cjs').purchaseStarter(async(x,y,ms)=>{await fresh.mouse.click(x,y,{delay:150});await fresh.waitForTimeout(ms)});
  await fresh.waitForFunction(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1')||'[]')[0]?.meta===true,null,{timeout:15000});
  const created=await fresh.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0]);assert.equal(created.rules_version,30);assert.equal(created.economy_version,1);assert.deepEqual(created.start_xp,[0,0,0,0]);assert.deepEqual(created.events,require('./current-civic-journal.cjs'));await fresh.close();
 for(const meta of [false,true]){
  const p=await b.newPage({viewport:{width:1920,height:1080},deviceScaleFactor:1,offline:true});const errors=[];p.on('pageerror',e=>errors.push(e.message));
  await p.addInitScript(meta=>{Object.defineProperty(navigator,'getGamepads',{value:()=>[],configurable:true});if(!localStorage.getItem('drag-runtime-preview-v1'))localStorage.setItem('drag-runtime-preview-v1',JSON.stringify([{rules_version:29,name:'XP witness',seed:450,difficulty:0,assists:3,meta,events:[{Action:[1,1]},{Ticks:[1,1,100]},{Ticks:[2400,0,100]}]}]));},meta);
  const click=async(x,y,ms=800)=>{await p.mouse.click(x,y,{delay:150});await p.waitForTimeout(ms)};
  const save=()=>p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0]);
  await p.goto(url);await p.waitForFunction(()=>!document.getElementById('boot'),null,{timeout:30000});await p.waitForTimeout(1700);
  await click(350,750);await click(350,310,1000);await click(1830,51,800);await click(380,881,900);
  await p.screenshot({path:path.join(out,`reset-${meta}.png`)});
  assert.equal((await save()).events.length,3,'confirmation must not mutate run');
  await click(945,770,1000);await require("./starter-flow.cjs").purchaseStarter(click);
  await p.waitForFunction(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0].events.length===4,null,{timeout:15000});
  const s=await save();assert.deepEqual(s.events,require('./current-civic-journal.cjs'));assert.equal(s.meta,meta);assert.deepEqual(s.start_xp,meta?[0,0,5,5]:[0,0,0,0]);assert.equal(s.rules_version,29);
  await click(840,125,900);await p.screenshot({path:path.join(out,`driver-reset-${meta}.png`)});assert.equal(errors.length,0,errors.join(';'));await p.close();
 }
 // Real UI purchase, starting from a completed F championship + ordinary race.
 // Both mode wallets are earned by actual replay, not injected starting credits.
 for(const meta of [false,true]){
  const fixture=JSON.parse(fs.readFileSync(path.join(__dirname,'fixtures/full-fe.json'),'utf8'));
  fixture.events=fixture.events.slice(0,16);fixture.meta=meta;fixture.name='Progression witness';
  const p=await b.newPage({viewport:{width:1920,height:1080},deviceScaleFactor:1,offline:true});
  const errors=[];p.on('pageerror',e=>errors.push(e.message));
  await p.addInitScript(()=>Object.defineProperty(navigator,'getGamepads',{value:()=>[],configurable:true}));
  const click=async(x,y,ms=800)=>{await p.mouse.click(x,y,{delay:150});await p.waitForTimeout(ms)};
  const save=()=>p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0]);
  await seedOnce(p,url,{out:out,raw:JSON.stringify([fixture]),sessionMarker:'driver-perk-seeded'});await p.waitForFunction(()=>!document.getElementById('boot'),null,{timeout:30000});await p.waitForTimeout(1700);
  await click(350,750);await click(350,310,1000);await click(1100,51,900);
  await click(785,687,900);
  await p.waitForFunction(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1'))[0].events.at(-1)?.Action?.join(',')==='38,1',null,{timeout:15000});
  assert.deepEqual((await save()).events,[...fixture.events,{Action:[38,1]}]);
  await p.screenshot({path:path.join(out,`progression-bought-${meta}.png`)});
  const checkReload=await reloadChecked(p,out,'driver-perk-'+meta);await p.waitForFunction(()=>!document.getElementById('boot'),null,{timeout:30000});await p.waitForTimeout(1700);await checkReload();
  await click(350,750);await click(350,310,1000);await click(1100,51,900);
  // Next level is unaffordable in both modes. A duplicate click must be inert.
  await click(785,687,900);assert.deepEqual((await save()).events,[...fixture.events,{Action:[38,1]}]);
  assert.equal(errors.length,0,errors.join(';'));await p.close();
 }
 console.log('Both canonical replay resets and paid perk purchases persist correctly across reload.');
}finally{await b.close()}})().catch(e=>{console.error(e);process.exit(1)});
