const {seedOnce,reloadChecked}=require('./journal-fixture.cjs');
const {chromium}=require('playwright');const {pathToFileURL}=require('node:url');const path=require('node:path');const assert=require('node:assert/strict');const fs=require('node:fs');
const [file]=process.argv.slice(2);if(!file)throw Error('Usage: node m5-slots.cjs offline.html');
(async()=>{
 const evidence=path.resolve('m5-slots-evidence');fs.mkdirSync(evidence,{recursive:true});
 const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH||undefined,args:['--no-sandbox','--enable-unsafe-swiftshader','--use-angle=swiftshader','--enable-webgl']});
 let p;let stage='startup';
 try{
  p=await b.newPage({viewport:{width:1920,height:1080},deviceScaleFactor:1,offline:true});
  const errors=[];p.on('pageerror',e=>errors.push(e.message));
  const original=JSON.stringify([
      {rules_version:9,name:'Ancienne sauvegarde',seed:450,difficulty:1,assists:0,legacy_key:'drag-engine/f-e-save-v8/old-test',events:[]},
      {rules_version:28,name:'Banked',seed:450,difficulty:1,assists:3,meta:true,start_xp:[0,0,20,30],start_progression_points:4,start_progression_levels:1,events:[{Action:[20,0]}]},
      {rules_version:29,name:'Compatible',seed:450,difficulty:1,assists:0,events:[{Action:[20,0]}]}
  ],null,2);
  await p.addInitScript(()=>Object.defineProperty(navigator,'getGamepads',{value:()=>[],configurable:true}));
  const seeded=await seedOnce(p,pathToFileURL(path.resolve(file)).href,{out:evidence,raw:original,sessionMarker:'m5-fixture-seeded',flag:'m5FixtureSeeded',localMarker:'test-seeded',extraLocal:{'drag-engine/f-e-save-v8/old-test':JSON.stringify({name:'Ancienne sauvegarde'}),'unrelated-test':'leave me alone'}});await p.waitForFunction(()=>!document.getElementById('boot'));await p.waitForTimeout(1700);
  assert.equal(seeded.stageSeeded,true,'Exactly one explicit staging write');
  assert.equal(seeded.preApp.raw,original,'Original exact archive fixture before first app boot');
  const click=require('./frame-click.cjs').frameClick(p,1800);
  const backup=()=>p.evaluate(()=>localStorage.getItem('drag-runtime-preview-v1-archive-v29-0'));
  const snapshot=async(label)=>{
   stage=label;
   const state=await p.evaluate(()=>({
    navigation:performance.getEntriesByType('navigation')[0]?.type,timeOrigin:performance.timeOrigin,
    seeded:window.m5FixtureSeeded,localSentinel:localStorage.getItem('test-seeded'),
    sessionSentinel:sessionStorage.getItem('m5-fixture-seeded'),
    raw:localStorage.getItem('drag-runtime-preview-v1'),
    backup:localStorage.getItem('drag-runtime-preview-v1-archive-v29-0'),
    legacy:localStorage.getItem('drag-engine/f-e-save-v8/old-test'),
    unrelated:localStorage.getItem('unrelated-test')
   }));
   fs.writeFileSync(path.join(evidence,label+'.json'),JSON.stringify(state,null,2));
   console.log('M5 persistence stage:',label,'navigation',state.navigation,'fixture seeded',state.seeded,'sentinels',state.localSentinel,state.sessionSentinel);
   return state;
  };
  const requireBank=async(label,expected,reloaded)=>{
   const state=await snapshot(label);
   assert.equal(state.localSentinel,'1',label+': original local fixture sentinel retained');
   assert.equal(state.sessionSentinel,'1',label+': session fixture sentinel retained');
   assert.equal(state.seeded,false,label+': real app must never contain a fixture writer');
   assert.equal(state.navigation,'reload',label+': actual app loaded from exact staged file URL');
   if(reloaded){assert.notEqual(state.timeOrigin,seeded.timeOrigin,label+': new app document after persistence reload');}
   else{assert.equal(state.timeOrigin,seeded.timeOrigin,label+': initial app document from verified one-shot stage');}
   assert.equal(state.backup,original,label+': exact original archive retained');
   assert.notEqual(state.legacy,null,label+': legacy key retained');assert.equal(state.unrelated,'leave me alone',label+': unrelated storage retained');
   assert.notEqual(state.raw,null,label+': journal missing');
   const rows=JSON.parse(state.raw),oldRows=rows.filter(s=>s.name==='Banked'&&s.rules_version===28),freshRows=rows.filter(s=>s.name==='Banked'&&s.rules_version===30&&s.economy_version===1);
   assert.equal(oldRows.length,1,label+': exactly one original Banked archive');
   assert.equal(freshRows.length,1,label+': exactly one migrated Banked career');
   assert.deepEqual(oldRows[0],expected.old,label+': original archive/claimed status unchanged');
   assert.deepEqual(freshRows[0],expected.fresh,label+': complete fresh career, bank, seed and journal unchanged');
   if(label!=='after-reload-first-read')await p.screenshot({path:path.join(evidence,label+'.png')});
   return state;
  };
  assert.equal(await backup(),original);
  await click(350,750); // active slots: only the v29 row
  await click(600,261); // archives
  await click(350,310); // obsolete archive cannot be played or deleted
  assert.equal(await backup(),original);
  await click(707,380); // Banked archive explicitly begins a fresh career
  await click(210,885);await require('./starter-flow.cjs').purchaseStarter(click);
  await p.waitForFunction(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1')).some(s=>s.name==='Banked'&&s.rules_version===30&&s.economy_version===1),null,{timeout:120000});
  const saves=await p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1')));
  const old=saves.find(s=>s.name==='Banked'&&s.rules_version===28),fresh=saves.find(s=>s.name==='Banked'&&s.rules_version===30&&s.economy_version===1);
  assert.equal(old.archive_only,true);assert.equal(old.migration_claimed,true);
  assert.deepEqual(old.events,[{Action:[20,0]}]);assert.deepEqual(old.incompatible_raw,JSON.parse(original)[1]);
  assert.deepEqual(fresh.start_xp,[0,0,20,30]);assert.equal(fresh.start_progression_points,4);assert.equal(fresh.start_progression_levels,1);assert.equal(fresh.meta,true);
  assert.deepEqual(fresh.events,require('./current-civic-journal.cjs'));
  assert.equal(await backup(),original);
  const expected={old,fresh};
  await requireBank('before-reload',expected,false);
  const checkReload=await reloadChecked(p,evidence);
  await requireBank('after-reload-first-read',expected,true);
  await p.waitForFunction(()=>!document.getElementById('boot'));await p.waitForTimeout(1600);
  await checkReload();await requireBank('after-reload-ready',expected,true);
  await click(350,750);await requireBank('after-title-click',expected,true);
  await click(600,261);await requireBank('after-archives-tab',expected,true);
  await click(707,380); // no second carry
  await requireBank('after-second-carry-attempt',expected,true);
  assert.equal(await p.evaluate(()=>JSON.parse(localStorage.getItem('drag-runtime-preview-v1')).filter(s=>s.name==='Banked'&&s.rules_version===30&&s.economy_version===1).length),1);
  assert.equal(await backup(),original);
  assert.notEqual(await p.evaluate(()=>localStorage.getItem("drag-engine/f-e-save-v8/old-test")),null);
  assert.equal(await p.evaluate(()=>localStorage.getItem('unrelated-test')),'leave me alone');
  assert.equal(errors.length,0,errors.join(';'));console.log('v28 and unsupported journals archived exactly; v30 dollar bank transferred once and reload verified; legacy/unrelated storage untouched.');
 }catch(error){
  console.error('M5 failing stage:',stage);
  if(p){try{await p.screenshot({path:path.join(evidence,'failure.png')});}catch(_){} }
  throw error;
 }finally{await b.close()}
})().catch(e=>{console.error(e);process.exit(1)});
