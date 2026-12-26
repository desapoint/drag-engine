const {chromium}=require('playwright');const {pathToFileURL}=require('node:url');const path=require('node:path');const assert=require('node:assert/strict');
const [file]=process.argv.slice(2);if(!file)throw Error('Usage: node m5-slots.cjs offline.html');
(async()=>{
 const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined,args:['--no-sandbox','--enable-unsafe-swiftshader','--use-angle=swiftshader','--enable-webgl']});
 try{
  const p=await b.newPage({viewport:{width:1920,height:1080},deviceScaleFactor:1,offline:true});
  const errors=[];p.on('pageerror',e=>errors.push(e.message));
  const original=JSON.stringify([
      {rules_version:9,name:'Ancienne sauvegarde',seed:450,difficulty:1,assists:0,legacy_key:'drag-engine/f-e-save-v8/old-test',events:[]},
      {rules_version:28,name:'Banked',seed:450,difficulty:1,assists:3,meta:true,start_xp:[0,0,20,30],start_progression_points:4,start_progression_levels:1,events:[{Action:[20,0]}]},
      {rules_version:29,name:'Compatible',seed:450,difficulty:1,assists:0,events:[{Action:[20,0]}]}
  ],null,2);
  await p.addInitScript(original=>{
    Object.defineProperty(navigator,'getGamepads',{value:()=>[],configurable:true});
    if(localStorage.getItem('test-seeded'))return;
    localStorage.setItem('test-seeded','1');localStorage.setItem('drag-engine/f-e-save-v8/old-test',JSON.stringify({name:'Ancienne sauvegarde'}));
    localStorage.setItem('drag-runtime-preview-v1',original);localStorage.setItem('unrelated-test','leave me alone');
  },original);
  await p.goto(pathToFileURL(path.resolve(file)).href);await p.waitForFunction(()=>!document.getElementById('boot'));await p.waitForTimeout(1700);
  const click=async(x,y,ms=1800)=>{await p.mouse.click(x,y);await p.waitForTimeout(ms)};
  const backup=()=>p.evaluate(()=>localStorage.getItem('drag-runtime-preview-v1-archive-v29-0'));
  assert.equal(await backup(),original);
  await click(350,750); // active slots: only the v29 row
  await click(600,261); // archives
  await click(350,310); // obsolete archive cannot be played or deleted
  assert.equal(await backup(),original);
  await click(707,380); // Banked archive explicitly begins a fresh career
  await click(210,885);await require('./starter-flow.cjs').purchaseStarter(click);
  await p.waitForFunction(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1')).some(s=>s.name==='Banked'&&s.rules_version===29),null,{timeout:120000});
  const saves=await p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1')));
  const old=saves.find(s=>s.name==='Banked'&&s.rules_version===28),fresh=saves.find(s=>s.name==='Banked'&&s.rules_version===29);
  assert.equal(old.archive_only,true);assert.equal(old.migration_claimed,true);
  assert.deepEqual(old.events,[{Action:[20,0]}]);assert.deepEqual(old.incompatible_raw,JSON.parse(original)[1]);
  assert.deepEqual(fresh.start_xp,[0,0,20,30]);assert.equal(fresh.start_progression_points,4);assert.equal(fresh.start_progression_levels,1);assert.equal(fresh.meta,true);
  assert.deepEqual(fresh.events,require('./current-civic-journal.cjs'));
  assert.equal(await backup(),original);
  await p.reload();await p.waitForFunction(()=>!document.getElementById('boot'));await p.waitForTimeout(1600);
  await click(350,750);await click(600,261);await click(707,380); // no second carry
  assert.equal(await p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1')).filter(s=>s.name==='Banked'&&s.rules_version===29).length),1);
  assert.equal(await backup(),original);
  assert.notEqual(await p.evaluate(()=>localStorage.getItem("drag-engine/f-e-save-v8/old-test")),null);
  assert.equal(await p.evaluate(()=>localStorage.getItem('unrelated-test')),'leave me alone');
  assert.equal(errors.length,0,errors.join(';'));console.log('v28 and unsupported journals archived exactly; v29 bank transferred once and reload verified; legacy/unrelated storage untouched.');
 }finally{await b.close()}
})().catch(e=>{console.error(e);process.exit(1)});
