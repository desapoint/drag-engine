// Unit contract for the browser-test fixture mechanism. No simulated game
// result is treated as a substitute for the hosted real browser tests.
const test=require('node:test'),assert=require('node:assert/strict'),vm=require('node:vm');
const fs=require('node:fs'),os=require('node:os'),path=require('node:path');
const {seedOnce,reloadChecked,mustMatchExisting,makeConfig,writeFixture}=require('./journal-fixture.cjs');
const url='file:///fixture/Drag-Engine-Rust-Offline.html',key='drag-runtime-preview-v1';
const opts={raw:'[{"name":"Witness","events":[]}]',sessionMarker:'session-witness',localMarker:'local-witness',flag:'wasSeeded',alias:'initAlias'};
function mock({failGoto=false,seedFirst=false,failRemove=false,failAdd=false}={}){
 const local=new Map(),session=new Map(),calls=[],persistent=[],scripts=new Map();let doc;let timeOrigin=0;
 const storage=m=>({getItem:k=>m.has(k)?m.get(k):null,setItem:(k,v)=>m.set(k,String(v))});
 const page={
  addInitScript:async(fn,args)=>persistent.push([fn,args]),
  context:()=>({newCDPSession:async()=>({send:async(method,args)=>{
   calls.push(method);
   if(method==='Page.addScriptToEvaluateOnNewDocument'){if(failAdd)throw Error('add failed');scripts.set('id',args.source);return {identifier:'id'};}
   if(method==='Page.removeScriptToEvaluateOnNewDocument'){assert.equal(args.identifier,'id');if(failRemove)throw Error('remove failed');scripts.delete(args.identifier);return {};}
   throw Error(method);
  },detach:async()=>{calls.push('detach');}})}),
  goto:async(target)=>{if(failGoto)throw Error('navigation failed');navigate(target,'navigate');},
  reload:async()=>navigate(url,'reload'),
  evaluate:async(fn,arg)=>vm.runInNewContext('('+fn.toString()+')('+JSON.stringify(arg)+')',doc),
  screenshot:async()=>{},
 };
 function navigate(target,type){
  doc={location:{href:target,origin:'null'},performance:{timeOrigin:++timeOrigin,getEntriesByType:()=>[{type}]},localStorage:storage(local),sessionStorage:storage(session)};
  doc.window=doc;doc.top=doc;
  const runPersistent=()=>persistent.forEach(([f,a])=>vm.runInNewContext('('+f.toString()+')('+JSON.stringify(a)+')',doc));
  const runOnce=()=>scripts.forEach(src=>vm.runInNewContext(src,doc));
  if(seedFirst){runOnce();runPersistent();}else{runPersistent();runOnce();}
 }
 return {page,calls,scripts,local,session,navigate};
}
for(const seedFirst of [false,true])test('one use, exact reload and default normalization, script order '+seedFirst,async()=>{
 const m=mock({seedFirst}),out=fs.mkdtempSync(path.join(os.tmpdir(),'journal-fixture-'));
 try{
  const state=await seedOnce(m.page,url,opts);
  assert.equal(state.injected,true);assert.equal(m.scripts.size,0);assert.deepEqual(m.calls,['Page.addScriptToEvaluateOnNewDocument','Page.removeScriptToEvaluateOnNewDocument','detach']);
  const paid='[{"name":"Witness","events":[{"Action":[26,3]}]}]';m.local.set(key,paid);
  const after=await reloadChecked(m.page,out);
  assert.equal(m.local.get(key),paid);
  m.local.set(key,'[{"name":"Witness","events":[{"Action":[26,3]}],"started_ms":0}]');
  await after();const e=JSON.parse(fs.readFileSync(path.join(out,'fixture-reload-storage.json')));
  assert.equal(e.firstRead.preApp.raw,paid);assert.equal(e.firstRead.injected,false);assert.equal(e.afterBoot.marker,'1');
  await assert.rejects(seedOnce(m.page,url,opts),/only be seeded once/);
 }finally{fs.rmSync(out,{recursive:true,force:true});}
});
test('add failure detaches with no identifier and never navigates',async()=>{
 const m=mock({failAdd:true});await assert.rejects(seedOnce(m.page,url,opts),/add failed/);
 assert.equal(m.scripts.size,0);assert.deepEqual(m.calls,['Page.addScriptToEvaluateOnNewDocument','detach']);
});
test('goto failure always removes the writer',async()=>{
 const m=mock({failGoto:true});await assert.rejects(seedOnce(m.page,url,opts),/navigation failed/);
 assert.equal(m.scripts.size,0);assert.deepEqual(m.calls,['Page.addScriptToEvaluateOnNewDocument','Page.removeScriptToEvaluateOnNewDocument','detach']);
});
test('cleanup failure is fatal; no test may proceed with writer live',async()=>{
 const m=mock({failRemove:true});await assert.rejects(seedOnce(m.page,url,opts),/remove failed/);assert.equal(m.calls.at(-1),'detach');
});
test('reload that loses storage or markers fails and never reseeds',async()=>{
 for(const loss of ['journal','session','local']){
  const m=mock(),out=fs.mkdtempSync(path.join(os.tmpdir(),'journal-fixture-'));
  try{
   await seedOnce(m.page,url,opts);const original='[{"name":"Witness","events":[{"Action":[27,5]}]}]';m.local.set(key,original);
   const reload=m.page.reload;m.page.reload=async()=>{if(loss==='journal')m.local.delete(key);if(loss==='session')m.session.delete(opts.sessionMarker);if(loss==='local')m.local.delete(opts.localMarker);await reload()};
   await assert.rejects(reloadChecked(m.page,out),/before application startup/);
   assert.equal(m.scripts.size,0);assert.equal(m.local.get(key),loss==='journal'?undefined:original);
   const e=JSON.parse(fs.readFileSync(path.join(out,'fixture-reload-storage.json')));
   assert.equal(e.before.raw,original);assert.equal(e.firstRead.injected,false);
  }finally{fs.rmSync(out,{recursive:true,force:true});}
 }
});
test('guard rejects wrong url, reload, pre-existing journal and non-top document',()=>{
 const config=makeConfig(url,opts);
 for(const condition of ['wrong-url','reload','existing','child']){
  const local=new Map(),session=new Map();
  if(condition==='existing')local.set(key,'already persisted');
  const store=x=>({getItem:k=>x.has(k)?x.get(k):null,setItem:(k,v)=>x.set(k,v)});
  const d={location:{href:condition==='wrong-url'?'file:///wrong':url,origin:'null'},performance:{getEntriesByType:()=>[{type:condition==='reload'?'reload':'navigate'}]},localStorage:store(local),sessionStorage:store(session)};
  d.window=d;d.top=condition==='child'?{}:d;
  vm.runInNewContext('('+writeFixture.toString()+')('+JSON.stringify(config)+')',d);
  assert.equal(local.get(key),condition==='existing'?'already persisted':undefined);assert.equal(session.size,0);
 }
});
test('before-app probe detects transient overwrite even if later restored',async()=>{
 const m=mock(),out=fs.mkdtempSync(path.join(os.tmpdir(),'journal-fixture-'));
 try{
  await seedOnce(m.page,url,opts);const expected='[{"name":"Witness","events":[{"Action":[27,5]}]}]';m.local.set(key,expected);
  const reload=m.page.reload;m.page.reload=async()=>{m.local.set(key,opts.raw);await reload();m.local.set(key,expected);};
  await assert.rejects(reloadChecked(m.page,out),/before application startup/);
  assert.equal(m.local.get(key),expected);const e=JSON.parse(fs.readFileSync(path.join(out,'fixture-reload-storage.json')));
  assert.equal(e.firstRead.preApp.raw,opts.raw);assert.equal(e.firstRead.raw,expected);
 }finally{fs.rmSync(out,{recursive:true,force:true});}
});
test('stale probe is rejected even when raw journal is unchanged',async()=>{
 const m=mock(),out=fs.mkdtempSync(path.join(os.tmpdir(),'journal-fixture-'));
 try{
  await seedOnce(m.page,url,opts);
  const reload=m.page.reload;m.page.reload=async()=>{const old=await m.page.evaluate(()=>window.__dragJournalPreApp);await reload();await m.page.evaluate(old=>{window.__dragJournalPreApp={...old,navigation:'reload',injected:false};},old);};
  await assert.rejects(reloadChecked(m.page,out),/actual reloaded document/);
 }finally{fs.rmSync(out,{recursive:true,force:true});}
});
test('semantic comparison allows only explicit benign Save defaults, never data or array mutation',()=>{
 mustMatchExisting([{events:[],started_ms:0}],[{events:[]}],'valid');
 assert.throws(()=>mustMatchExisting([{events:[],started_ms:99}],[{events:[]}],'bad default'));
 assert.throws(()=>mustMatchExisting([{events:[],unknown:0}],[{events:[]}],'unknown'));
 assert.throws(()=>mustMatchExisting([{events:[]}],[{events:[1]}],'changed'));
 assert.throws(()=>mustMatchExisting([{events:[{Action:[1,2],extra:0}]}],[{events:[{Action:[1,2]}]}],'nested addition'));
 assert.throws(()=>mustMatchExisting([],[{events:[]}],'lost'));
});
