// Test-only journal staging. A unique offline file URL first serves an inert
// document for explicit one-time seeding, then the byte-identical app bundle.
// The only new-document script is a read-only storage probe.
const assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path'),os=require('node:os'),crypto=require('node:crypto'),{pathToFileURL,fileURLToPath}=require('node:url');
const dirs=new Set();function clean(dir){fs.rmSync(dir,{recursive:true,force:true});dirs.delete(dir)}
process.once('exit',()=>{for(const dir of dirs)clean(dir)});
const KEY='drag-runtime-preview-v1',active=new WeakMap();
function readProbe(config){
 if(window!==window.top||location.href!==config.url)return;
 const probe={href:location.href,origin:location.origin,timeOrigin:performance.timeOrigin,navigation:(performance.getEntriesByType('navigation')[0]?.type??(performance.navigation?.type===0?'navigate':performance.navigation?.type===1?'reload':'unknown')),
  marker:sessionStorage.getItem(config.sessionMarker),localMarker:localStorage.getItem(config.localMarker),
  raw:localStorage.getItem(config.key),injected:false};
 probe.before=probe.raw;
 window[config.flag]=false;window[config.probe]=probe;if(config.alias)window[config.alias]=probe;
}
function writeFixture(config){
 // Executed once, explicitly from Playwright on a script-free staging document.
 // Never registered as an init script or otherwise available across navigation.
 const need=(ok,msg)=>{if(!ok)throw Error(msg)};
 need(window===window.top&&location.href===config.url,'wrong fixture document');
 need(document.getElementById('journal-fixture-staging')?.dataset.token===config.stageToken,'not isolated staging document');
 need(localStorage.getItem(config.key)===null&&sessionStorage.getItem(config.sessionMarker)===null&&localStorage.getItem(config.localMarker)===null,'staging storage must be empty');
 need(!Object.keys(config.extraLocal).some(k=>localStorage.getItem(k)!==null),'staging extra storage must be empty');
 for(const [k,v] of Object.entries(config.extraLocal))localStorage.setItem(k,v);
 localStorage.setItem(config.localMarker,'1');sessionStorage.setItem(config.sessionMarker,'1');
 localStorage.setItem(config.key,config.raw);
 return {raw:localStorage.getItem(config.key),marker:sessionStorage.getItem(config.sessionMarker),localMarker:localStorage.getItem(config.localMarker),href:location.href,timeOrigin:performance.timeOrigin,seeded:true};
}
function makeConfig(url,opts){
 const u=new URL(url);assert.equal(u.protocol,'file:','isolated offline file expected');
 assert.equal(typeof opts.raw,'string');assert(Array.isArray(JSON.parse(opts.raw)));
 const config={url:u.href,key:KEY,raw:opts.raw,extraLocal:opts.extraLocal||{},
  sessionMarker:opts.sessionMarker||'drag-fixture-session',localMarker:opts.localMarker||'drag-fixture-local',
  flag:opts.flag||'journalFixtureInjected',probe:'__dragJournalPreApp',alias:opts.alias||null};
 assert(config.sessionMarker!==KEY&&config.localMarker!==KEY);
 assert(!Object.hasOwn(config.extraLocal,KEY)&&!Object.hasOwn(config.extraLocal,config.localMarker));
 assert(Object.values(config.extraLocal).every(v=>typeof v==='string'));
 return config;
}
async function snapshot(page,config){
 return page.evaluate(c=>({
  href:location.href,origin:location.origin,timeOrigin:performance.timeOrigin,navigation:(performance.getEntriesByType('navigation')[0]?.type??(performance.navigation?.type===0?'navigate':performance.navigation?.type===1?'reload':'unknown')),
  raw:localStorage.getItem(c.key),marker:sessionStorage.getItem(c.sessionMarker),localMarker:localStorage.getItem(c.localMarker),
  injected:window[c.flag],preApp:window[c.probe]??null
 }),config);
}
function saveEvidence(out,label,evidence){
 fs.mkdirSync(out,{recursive:true});
 fs.writeFileSync(path.join(out,label+'-storage.json'),JSON.stringify(evidence,null,2));
}
async function failureShot(page,out,label){
 try{await page.screenshot({path:path.join(out,label+'-failure.png'),timeout:10000});}catch(_){}
}
async function seedOnce(page,url,opts){
 assert(!active.has(page),'fixture may only be seeded once per page');
 const source=fileURLToPath(new URL(url)),original=fs.readFileSync(source);
 const hash=bytes=>crypto.createHash('sha256').update(bytes).digest('hex'),sha=hash(original);
 const dir=fs.mkdtempSync(path.join(os.tmpdir(),'drag-journal-fixture-'));dirs.add(dir);
 const staged=path.join(dir,path.basename(source)),stagedUrl=pathToFileURL(staged).href;
 const config=makeConfig(stagedUrl,opts);active.set(page,config);
 const token=crypto.randomBytes(16).toString('hex');
 const evidence={sourceSha256:sha,source:url,fixture:stagedUrl};
 const label='fixture-seed-'+hash(config.raw).slice(0,12);
 const save=()=>{if(opts.out)saveEvidence(opts.out,label,evidence)};
 try{
  page.once('close',()=>clean(dir));
  fs.writeFileSync(staged,'<!doctype html><meta charset="utf-8"><div id="journal-fixture-staging" data-token="'+token+'"></div>',{flag:'wx'});
  await page.goto(stagedUrl);
  evidence.stage=await page.evaluate(writeFixture,{...config,stageToken:token});save();
  assert.equal(evidence.stage.seeded,true,'initial fixture was not seeded exactly once');
  assert.equal(evidence.stage.raw,config.raw);assert.equal(evidence.stage.marker,'1');assert.equal(evidence.stage.localMarker,'1');assert.equal(evidence.stage.href,stagedUrl);
  // Restore exact bytes atomically at the SAME file path used for seeding;
  // original source is not edited and no test shares this temp directory.
  fs.writeFileSync(staged+'.app',original,{flag:'wx'});fs.renameSync(staged+'.app',staged);
  assert.equal(hash(fs.readFileSync(staged)),sha,'staged actual offline bundle changed');
  assert.equal(hash(fs.readFileSync(source)),sha,'original offline bundle changed');
  const {raw,extraLocal,...probeConfig}=config;
  await page.addInitScript(readProbe,probeConfig);
  await page.reload();
  evidence.initial=await snapshot(page,config);save();const initial=evidence.initial;
  assert.equal(initial.href,stagedUrl);assert.equal(initial.injected,false,'application document must never write fixture');
  assert(initial.preApp,'fresh pre-app probe missing');
  assert.equal(initial.marker,'1');assert.equal(initial.localMarker,'1');
  assert.equal(initial.preApp.raw,config.raw,'exact seeded fixture missing at first app startup');
  assert.equal(initial.preApp.marker,'1');assert.equal(initial.preApp.localMarker,'1');
  assert.equal(initial.timeOrigin,initial.preApp.timeOrigin,'first probe must be from actual application document');
  assert.notEqual(initial.timeOrigin,evidence.stage.timeOrigin,'app is not the staging document');
  assert.equal(await page.evaluate(()=>document.getElementById('journal-fixture-staging')===null),true,'inert seed page still loaded');
  return {...initial,stageSeeded:true};
 }catch(error){
  evidence.error=String(error);
  if(!evidence.initial){try{evidence.initial=await snapshot(page,config);}catch(_){}}
  save();if(opts.out)await failureShot(page,opts.out,label);
  clean(dir);throw error;
 }
}
// Save schema defaults in profile.rs. Only explicit defaults may be added
// by legitimate startup normalization; all existing values, including nested
// history/events/paint, must remain exactly equal.
const SAVE_DEFAULTS=Object.freeze({meta:false,start_xp:[0,0,0,0],start_progression_points:0,start_progression_levels:0,started_ms:0,paint:[[0,0,0,0,0,0,0,0],[2,2,0,0,1,1,1,2]],events:[],starter_model:1,archive_only:false,migration_claimed:false,archived_by_v29:false,history:[]});
function mustMatchExisting(actual,expected,label){
 assert(Array.isArray(actual)&&Array.isArray(expected),label+': journal must be a row array');
 assert.equal(actual.length,expected.length,label+': journal row count');
 for(let i=0;i<expected.length;i++){
  const old=expected[i],row=actual[i],at=label+'['+i+']';
  assert(old&&row&&typeof old==='object'&&typeof row==='object'&&!Array.isArray(old)&&!Array.isArray(row),at);
  for(const k of Object.keys(old)){assert(Object.hasOwn(row,k),at+'.'+k);assert.deepEqual(row[k],old[k],at+'.'+k);}
  for(const k of Object.keys(row).filter(k=>!Object.hasOwn(old,k))){assert(Object.hasOwn(SAVE_DEFAULTS,k),at+': unexpected new field '+k);assert.deepEqual(row[k],SAVE_DEFAULTS[k],at+': only known default may be added '+k);}
 }
}
async function reloadChecked(page,out,label='fixture-reload'){
 const config=active.get(page);assert(config,'reload must use an explicitly seeded isolated page');
 const evidence={};const write=()=>saveEvidence(out,label,evidence);
 try{
  evidence.before=await snapshot(page,config);write();
  const before=evidence.before;assert.notEqual(before.raw,null,'journal missing before reload');
  assert.equal(before.marker,'1');assert.equal(before.localMarker,'1');
  await page.reload();evidence.firstRead=await snapshot(page,config);write();
  const first=evidence.firstRead,pre=first.preApp;assert(pre,'read-only pre-app snapshot missing');
  assert.equal(first.injected,false,'reload must never inject original fixture');
  assert.equal(pre.injected,false);assert.equal(pre.navigation,'reload');
  assert.equal(pre.href,before.href);assert.equal(pre.origin,before.origin);
  assert.equal(pre.timeOrigin,first.timeOrigin,'pre-app probe belongs to actual reloaded document');
  assert.notEqual(pre.timeOrigin,before.timeOrigin,'reload must create a new document probe');
  assert.equal(pre.marker,before.marker,'session marker lost before application startup');
  assert.equal(pre.localMarker,before.localMarker,'local marker lost before application startup');
  assert.equal(pre.raw,before.raw,'exact persisted journal changed before application startup');
  const afterBoot=async()=>{
   try{
    evidence.afterBoot=await snapshot(page,config);write();
    const after=evidence.afterBoot;assert.equal(after.injected,false);
    assert.equal(after.marker,before.marker);assert.equal(after.localMarker,before.localMarker);
    assert.notEqual(after.raw,null,'journal missing after application startup');
    mustMatchExisting(JSON.parse(after.raw),JSON.parse(before.raw),'persisted journal after boot');
   }catch(e){await failureShot(page,out,label);throw e;}
  };
  // Caller retains its existing real boot wait and functional assertions.
  return afterBoot;
 }catch(e){await failureShot(page,out,label);throw e;}
}
module.exports={seedOnce,reloadChecked,makeConfig,mustMatchExisting,readProbe,writeFixture};
